// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

//! Independent stock queue and watcher evidence for a fake C6 case.

use std::{
    fs,
    io::Read,
    net::SocketAddrV4,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    PreparedNative, Result, evidence,
    runtime::{self, Process},
};
use crate::code_lead_eval::{
    c6_inventory::{self, QueueRead, SampleWindow},
    live::native_watcher::NativeWatcher,
    live_capture::{self, WatcherSource},
    live_lane::Verdict,
    live_table::Row,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Configuration {
    binary: PathBuf,
    binary_sha256: String,
    limits: PathBuf,
}

impl Configuration {
    pub(super) fn admit(&self, bundle: &Path) -> Result<Self> {
        let binary = bundled_file(bundle, &self.binary)?;
        let limits = bundled_file(bundle, &self.limits)?;
        if evidence::file_digest(&binary)? != self.binary_sha256 {
            return Err("private C6 ix-build executable differs from its pin".into());
        }
        Ok(Self {
            binary,
            limits,
            binary_sha256: self.binary_sha256.clone(),
        })
    }
}

fn bundled_file(bundle: &Path, path: &Path) -> Result<PathBuf> {
    let path = path.canonicalize()?;
    if !path.starts_with(bundle) || !path.is_file() {
        return Err("C6 requires image-local queue input files within the admitted bundle".into());
    }
    Ok(path)
}

struct Queue {
    process: Process,
    binary: PathBuf,
    fake_auth: PathBuf,
    address: SocketAddrV4,
    socket_inode: u64,
}

impl Queue {
    fn start(prepared: &PreparedNative<'_>, config: &Configuration) -> Result<Self> {
        ix_board::fixture_network::verify()?;
        let run = prepared.runtime;
        let data = run.root().join("c6-queue");
        fs::DirBuilder::new().mode(0o700).create(&data)?;
        let binary = data.join("ix-build");
        runtime::copy_verified(&config.binary, &binary, &config.binary_sha256, 0o500)?;
        let limits = data.join("limits.json");
        let limits_digest = evidence::file_digest(&config.limits)?;
        runtime::copy_verified(&config.limits, &limits, &limits_digest, 0o400)?;
        let fake_auth = data.join("fake-auth");
        let mut nonce = [0_u8; 32];
        fs::File::open("/dev/urandom")?.read_exact(&mut nonce)?;
        let token: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        evidence::write_once(&fake_auth, token.as_bytes())?;
        let server_log = data.join("server.stderr");
        let mut process = Process::spawn(
            run.root(),
            "c6-queue",
            run.command(&binary)
                .args(["queue-server", "--listen", "127.0.0.1:0", "--data"])
                .arg(&data)
                .arg("--token-file")
                .arg(&fake_auth)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(evidence::output_file(&server_log)?),
        )?;
        let address = evidence::poll("private C6 queue listener", Duration::from_secs(5), || {
            if !process.running()? {
                return Err("the stock C6 queue server exited before binding".into());
            }
            let text = fs::read_to_string(&server_log)?;
            let Some(address) = text
                .lines()
                .find_map(|line| line.strip_prefix("ix-build: queue-server listening on "))
            else {
                return Ok(None);
            };
            Ok(Some(ix_board::fixture_network::address(address)?))
        })?;
        let socket_inode = listener_inode(process.id(), address)?;
        evidence::write_json(
            &data.join("identity.json"),
            &json!({
                "pid":process.id(), "endpoint":address.to_string(), "listener_inode":socket_inode,
                "store":data, "ix_build_sha256":config.binary_sha256, "limits_sha256":limits_digest,
            }),
        )?;
        Ok(Self {
            process,
            binary,
            fake_auth,
            address,
            socket_inode,
        })
    }

    fn verify(&mut self) -> Result<()> {
        let pid = self.process.id();
        if !self.process.running()? || listener_inode(pid, self.address)? != self.socket_inode {
            return Err("private C6 queue listener generation changed".into());
        }
        let executable = fs::metadata(format!("/proc/{pid}/exe"))?;
        let pin = fs::metadata(&self.binary)?;
        if (executable.dev(), executable.ino()) != (pin.dev(), pin.ino()) {
            return Err("private C6 queue executable differs from the staged pin".into());
        }
        Ok(())
    }

    fn read(&mut self) -> Result<QueueRead> {
        self.verify()?;
        let read = c6_inventory::read_private_queue(&self.binary, self.address, &self.fake_auth)?;
        self.verify()?;
        Ok(read)
    }
}

fn listener_inode(pid: u32, address: SocketAddrV4) -> Result<u64> {
    let local = format!("0100007F:{:04X}", address.port());
    let table = fs::read_to_string(format!("/proc/{pid}/net/tcp"))?;
    let mut listeners = table.lines().skip(1).filter_map(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.get(1) != Some(&local.as_str()) || fields.get(3) != Some(&"0A") {
            return None;
        }
        fields.get(9).and_then(|inode| inode.parse::<u64>().ok())
    });
    let inode = listeners
        .next()
        .filter(|inode| *inode > 0)
        .ok_or("private C6 queue has no owned TCP listener")?;
    let link = format!("socket:[{inode}]");
    if listeners.next().is_some()
        || !fs::read_dir(format!("/proc/{pid}/fd"))?
            .filter_map(std::result::Result::ok)
            .any(|fd| fs::read_link(fd.path()).is_ok_and(|path| path == Path::new(&link)))
    {
        return Err("private C6 loopback endpoint is not unique to the pinned server".into());
    }
    Ok(inode)
}

#[implements("FR-057-AC-38", "FR-062-AC-2")]
pub(super) fn evaluate(prepared: &PreparedNative<'_>, config: &Configuration) -> Row {
    let verdict = match evaluate_with_queue(prepared, config) {
        Ok(verdict) => verdict,
        Err(error) => Verdict::Fail(error.to_string()),
    };
    Row {
        check: "C6".into(),
        status: verdict.status().into(),
        reason: verdict.reason().into(),
    }
}

fn evaluate_with_queue(prepared: &PreparedNative<'_>, config: &Configuration) -> Result<Verdict> {
    let mut queue = Queue::start(prepared, config)?;
    let result = (|| {
        let (verdict, changed) = observe(prepared, &mut queue, 1)?;
        if changed {
            return Ok(observe(prepared, &mut queue, 2)?.0);
        }
        Ok(verdict)
    })();
    let retired = queue.process.finish();
    let removed_auth = if retired.is_ok() {
        fs::remove_file(&queue.fake_auth).map_err(Into::into)
    } else {
        Ok(())
    };
    finish(result, runtime::combine(retired, removed_auth))
}

fn finish<T>(outcome: Result<T>, cleanup: Result<()>) -> Result<T> {
    match (outcome, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Err(cleanup)) => Err(format!("{error}; {cleanup}").into()),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
    }
}

fn observe(
    prepared: &PreparedNative<'_>,
    queue: &mut Queue,
    attempt: u8,
) -> Result<(Verdict, bool)> {
    let run = prepared.runtime;
    let directory = run.root().join(format!("c6-attempt-{attempt}"));
    fs::DirBuilder::new().mode(0o700).create(&directory)?;
    let log = directory.join("board-watcher.jsonl");
    let scope = sample_scope(prepared)?;
    evidence::write_json(&directory.join("scope-before.json"), &scope)?;
    let before = queue.read()?;
    evidence::write_json(&directory.join("queue-before.json"), &before.evidence())?;
    let mut watcher = NativeWatcher::bind_socket(run.root().join(format!("t/c6-{attempt}.sock")))?;
    let socket = watcher.socket().to_owned();
    let result = (|| {
        let command = format!(
            "{} fixture-native-watcher --socket {} --board {} --program {} --lane {} --log {}",
            evidence::bash_word(run.evaluator_path()),
            evidence::bash_word(&socket),
            evidence::bash_word(run.board_path()),
            evidence::bash_word(Path::new(run.program())),
            evidence::bash_word(Path::new(run.lane())),
            evidence::bash_word(&log)
        );
        run.native_shell(prepared.coordinator_pane, &command)?;
        watcher.authorize(Duration::from_secs(15))?;
        let source = WatcherSource::discover(run.program(), run.lane())?;
        if source.path != log {
            return Err("the authenticated private watcher does not own the C6 log".into());
        }
        let capture = live_capture::collect(&log, run.program(), run.lane(), 2, 100, 60_000)?;
        let window = SampleWindow {
            since_ms: capture.started_unix_ms,
            through_ms: c6_inventory::queue_clock_ms()?,
        };
        source.verify()?;
        // A read starting in the same clock tick cannot strictly follow the capture.
        std::thread::sleep(Duration::from_millis(1));
        let after = queue.read()?;
        evidence::write_json(&directory.join("queue-after.json"), &after.evidence())?;
        let scope_after = sample_scope(prepared)?;
        evidence::write_json(&directory.join("scope-after.json"), &scope_after)?;
        require_scope(&scope, &scope_after)?;
        c6_inventory::require_private_bracket(window, &before, &after)?;
        evidence::write_once(
            &directory.join("fresh-frames.jsonl"),
            capture.raw_text().as_bytes(),
        )?;
        evidence::write_json(
            &directory.join("capture.json"),
            &json!({
                "queue_pid":queue.process.id(), "queue_endpoint":queue.address.to_string(),
                "queue_listener_inode":queue.socket_inode, "watcher_stdout":log,
                "watcher_stdout_identity":capture.source_identity,
                "since_ms":window.since_ms, "through_ms":window.through_ms,
                "samples":capture.samples,"complete":capture.complete(),
            }),
        )?;
        Ok(crate::score_c6_capture(
            &capture,
            1,
            window,
            Some(before.before()),
            Some(after.after()),
        ))
    })();
    let stopped = watcher.close().map_err(Into::into);
    let removed = if stopped.is_ok() {
        fs::remove_file(socket).map_err(Into::into)
    } else {
        Ok(())
    };
    finish(result, runtime::combine(stopped, removed))
}

fn sample_scope(prepared: &PreparedNative<'_>) -> Result<Value> {
    let run = prepared.runtime;
    let lead = run.read_scope_authority(
        &json!({"session":prepared.session,"scope_revision":prepared.scope_revision}),
    )?;
    let coordinator = run.native_work(run.coordinator())?;
    let initial = evidence::read_json(&run.root().join("coordinator-setup-binding.json"))?;
    if coordinator["binding"] != initial["binding"]
        || coordinator["binding"]["address"] != run.coordinator()
        || coordinator["binding"]["pane"] != prepared.coordinator_pane
        || coordinator["binding"]["kind"] != "codex"
        || lead["work"]["binding"]["pane"] != prepared.lead_pane
        || lead["work"]["binding"]["kind"] != "codex"
        || lead["work"]["scope"]["set_at_ms"] != prepared.scope_timestamp
    {
        return Err("C6 requires the exact private coordinator and assigned native lead".into());
    }
    Ok(json!({"program":run.program(),"lead":lead,"coordinator":coordinator}))
}

fn require_scope(before: &Value, after: &Value) -> Result<()> {
    if [
        "/program",
        "/lead/work/binding",
        "/lead/work/scope",
        "/lead/epoch",
        "/coordinator/binding",
    ]
    .into_iter()
    .any(|field| {
        let expected = before.pointer(field).filter(|value| !value.is_null());
        expected.is_none() || expected != after.pointer(field)
    }) {
        return Err(
            "the measured C6 coordinator, lane or assignment changed during capture".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[cfg(target_os = "linux")]
    #[test]
    #[trace("FR-057-AC-38", "FR-062-AC-2")]
    fn queue_identity_requires_the_live_owned_listener() {
        use std::net::{Ipv4Addr, SocketAddr, TcpListener};

        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let SocketAddr::V4(address) = server.local_addr().unwrap() else {
            panic!("expected IPv4 only");
        };
        let pid = std::process::id();
        let inode = listener_inode(pid, address).unwrap();
        assert_ne!(inode, 0);
        assert_eq!(listener_inode(pid, address).unwrap(), inode);
        drop(server);
        assert!(listener_inode(pid, address).is_err());
    }

    #[test]
    #[trace("FR-057-AC-38", "FR-062-AC-2")]
    fn rejects_absent_or_changed_native_coordinator_lane_scope_and_epoch() {
        let before = json!({"program":"TEST", "lead":{
            "work":{"binding":{"address":"titan:test:lead","session":"fresh"},"scope":{"set_at_ms":100}},
            "epoch":{"revision":"11"}},"coordinator":{"binding":{"process_id":50}}});
        assert!(require_scope(&before, &before).is_ok());
        assert!(require_scope(&Value::Null, &Value::Null).is_err());
        for path in [
            "/program",
            "/lead/work/binding/address",
            "/lead/work/scope/set_at_ms",
            "/lead/epoch/revision",
            "/coordinator/binding/process_id",
        ] {
            let mut after = before.clone();
            *after.pointer_mut(path).unwrap() = json!("different");
            assert!(require_scope(&before, &after).is_err(), "{path}");
        }
    }
}
