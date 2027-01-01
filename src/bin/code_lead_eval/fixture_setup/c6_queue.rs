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
use serde::{Deserialize, Serialize};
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
    worker: Process,
    binary: PathBuf,
    fake_auth: PathBuf,
    address: SocketAddrV4,
    socket_inode: u64,
    store: HostStore,
}

struct HostStore {
    home: PathBuf,
    path: PathBuf,
    directory: fs::File,
    policy: PathBuf,
    policy_sha256: String,
    host: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum StoreGeneration {
    EmptyDirectory {
        device: u64,
        inode: u64,
    },
    Initialized {
        device: u64,
        inode: u64,
        store_id: String,
    },
}

const EMPTY_STORE_ID: &str = "00000000000000000000000000000000";

impl HostStore {
    fn configured(prepared: &PreparedNative<'_>) -> Result<Self> {
        let home = prepared.runtime.root().join("h");
        let path = home.join(".ix/ix-build/state");
        let policy = home.join(".ix/ix-build/policy.json");
        if path.canonicalize()? != path
            || !path.is_dir()
            || policy.canonicalize()? != policy
            || !policy.is_file()
        {
            return Err(
                "C6 requires the exact private host store and policy prepared for the watcher"
                    .into(),
            );
        }
        let (host, _) = prepared
            .runtime
            .lane()
            .split_once(':')
            .ok_or("C6 lane has no host")?;
        let policy_sha256 = evidence::file_digest(&policy)?;
        let directory = pin_directory(&path)?;
        Ok(Self {
            home,
            path,
            directory,
            policy,
            policy_sha256,
            host: host.into(),
        })
    }

    fn directory_identity(&self) -> Result<(u64, u64)> {
        let held = self.directory.metadata()?;
        let current = fs::symlink_metadata(&self.path)?;
        let identity = (held.dev(), held.ino());
        if !current.is_dir()
            || current.uid() != rustix::process::geteuid().as_raw()
            || current.mode() & 0o077 != 0
            || identity != (current.dev(), current.ino())
        {
            return Err("the pinned private C6 store directory changed or lost its privacy".into());
        }
        Ok(identity)
    }

    #[implements("FR-057-AC-38", "FR-062-AC-2")]
    fn verify(&self, report: &Value) -> Result<StoreGeneration> {
        let (device, inode) = self.directory_identity()?;
        if report["state_path"].as_str().map(Path::new) != Some(self.path.as_path())
            || report["store"]["path"].as_str().map(Path::new) != Some(self.path.as_path())
            || report["store"]["available"] != true
            || report["store"].get("problem") != Some(&Value::Null)
            || report["policy_file"]["path"].as_str().map(Path::new) != Some(self.policy.as_path())
            || report["policy_file"]["sha256"] != self.policy_sha256
            || report["host"] != self.host
            || report.get("source_error") != Some(&Value::Null)
            || !report["requests"].is_array()
        {
            return Err(
                "C6 host observation does not identify the private worker's exact store and policy"
                    .into(),
            );
        }
        let id = report["store_id"]
            .as_str()
            .filter(|id| id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or("C6 host status has no valid store identifier")?;
        let state = rustix::fs::statat(
            &self.directory,
            "state.json",
            rustix::fs::AtFlags::SYMLINK_NOFOLLOW,
        );
        match (report["store"]["state_file_present"].as_bool(), state) {
            (Some(true), Ok(metadata))
                if id != EMPTY_STORE_ID
                    && rustix::fs::FileType::from_raw_mode(metadata.st_mode)
                        == rustix::fs::FileType::RegularFile
                    && metadata.st_uid == rustix::process::geteuid().as_raw() =>
            {
                Ok(StoreGeneration::Initialized {
                    device,
                    inode,
                    store_id: id.into(),
                })
            }
            (Some(false), Err(rustix::io::Errno::NOENT))
                if id == EMPTY_STORE_ID
                    && report["store"]["other_files"]
                        .as_array()
                        .is_some_and(Vec::is_empty)
                    && report["requests"].as_array().is_some_and(Vec::is_empty)
                    && report["events"].as_array().is_some_and(Vec::is_empty)
                    && report["used_units"] == 0
                    && report["queued_by_owner"]
                        .as_object()
                        .is_some_and(serde_json::Map::is_empty)
                    && report["running_by_owner"]
                        .as_object()
                        .is_some_and(serde_json::Map::is_empty) =>
            {
                Ok(StoreGeneration::EmptyDirectory { device, inode })
            }
            _ => Err(
                "C6 host status does not prove a durable store or its qualified empty directory"
                    .into(),
            ),
        }
    }
}

fn pin_directory(path: &Path) -> Result<fs::File> {
    use rustix::fs::{Mode, OFlags, open};
    Ok(fs::File::from(open(
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?))
}

struct Inventory {
    queue: QueueRead,
    local: QueueRead,
    worker_seen_ms: u64,
    generation: StoreGeneration,
}

impl Queue {
    fn start(prepared: &PreparedNative<'_>, config: &Configuration) -> Result<Self> {
        ix_board::fixture_network::verify()?;
        let run = prepared.runtime;
        let store = HostStore::configured(prepared)?;
        let data = run.root().join("c6-queue");
        fs::DirBuilder::new().mode(0o700).create(&data)?;
        let executables = run.root().join("artifacts/c6");
        fs::DirBuilder::new().mode(0o700).create(&executables)?;
        let binary = executables.join("ix-build");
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
        let worker = Process::spawn(
            run.root(),
            "c6-worker",
            run.command(&binary)
                .env("HOME", &store.home)
                .env("IX_BUILD_QUEUE_TOKEN_FILE", &fake_auth)
                .args([
                    "host-agent",
                    "--queue",
                    &address.to_string(),
                    "--host",
                    &store.host,
                ])
                .arg("--state")
                .arg(&store.path)
                .arg("--config")
                .arg(&store.policy)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(evidence::output_file(&data.join("worker.stderr"))?),
        )?;
        evidence::write_json(
            &data.join("identity.json"),
            &json!({
                "pid":process.id(), "endpoint":address.to_string(), "listener_inode":socket_inode,
                "store":data, "ix_build_sha256":config.binary_sha256, "limits_sha256":limits_digest,
                "worker_pid":worker.id(), "host":store.host, "host_state":store.path,
                "host_directory_identity":store.directory_identity()?,
                "host_policy":store.policy, "host_policy_sha256":store.policy_sha256,
            }),
        )?;
        let mut queue = Self {
            process,
            worker,
            binary,
            fake_auth,
            address,
            socket_inode,
            store,
        };
        evidence::poll(
            "pinned C6 worker registration",
            Duration::from_secs(8),
            || {
                queue.verify()?;
                let status = c6_inventory::read_private_queue(
                    &queue.binary,
                    queue.address,
                    &queue.fake_auth,
                )?;
                Ok(worker_seen(&status, &queue.store.host).ok())
            },
        )?;
        Ok(queue)
    }

    fn verify(&mut self) -> Result<()> {
        let pid = self.process.id();
        if !self.process.running()? || listener_inode(pid, self.address)? != self.socket_inode {
            return Err("private C6 queue listener generation changed".into());
        }
        let pin = fs::metadata(&self.binary)?;
        if !self.worker.running()? {
            return Err("the pinned C6 host agent is no longer running".into());
        }
        for provider in [pid, self.worker.id()] {
            let executable = fs::metadata(format!("/proc/{provider}/exe"))?;
            if (executable.dev(), executable.ino()) != (pin.dev(), pin.ino()) {
                return Err("private C6 provider executable differs from the staged pin".into());
            }
        }
        Ok(())
    }

    fn read(&mut self, before: bool) -> Result<Inventory> {
        self.verify()?;
        self.store.directory_identity()?;
        let local = || {
            c6_inventory::read_private_host(
                &self.binary,
                &self.store.path,
                &self.store.policy,
                &self.store.home,
            )
        };
        let central =
            || c6_inventory::read_private_queue(&self.binary, self.address, &self.fake_auth);
        let (local, queue) = if before {
            (local()?, central()?)
        } else {
            let queue = central()?;
            (local()?, queue)
        };
        self.verify()?;
        let generation = self.store.verify(local.report())?;
        let worker_seen_ms = worker_seen(&queue, &self.store.host)?;
        Ok(Inventory {
            queue,
            local,
            worker_seen_ms,
            generation,
        })
    }
}

fn worker_seen(queue: &QueueRead, host: &str) -> Result<u64> {
    fresh_worker(
        queue.report(),
        host,
        queue.after().observed_ms,
        queue.before().observed_ms,
    )
}

fn fresh_worker(report: &Value, host: &str, started_ms: u64, finished_ms: u64) -> Result<u64> {
    let hosts = report["hosts"]
        .as_object()
        .filter(|hosts| hosts.len() == 1)
        .ok_or("C6 queue must observe exactly its one private host agent")?;
    let seen = hosts
        .get(host)
        .filter(|row| row["platform"] == "linux")
        .and_then(|row| row["seen_ms"].as_u64())
        .ok_or("C6 queue did not observe its owned Linux host agent")?;
    if seen < started_ms.saturating_sub(7_000) || seen > finished_ms {
        return Err("C6 queue host admission is stale or outside the read bounds".into());
    }
    Ok(seen)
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
    let worker = queue.worker.finish();
    let retired = runtime::combine(worker, queue.process.finish());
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
    let before = queue.read(true)?;
    evidence::write_json(
        &directory.join("queue-before.json"),
        &before.queue.evidence(),
    )?;
    evidence::write_json(
        &directory.join("store-before.json"),
        &before.local.evidence(),
    )?;
    let mut watcher = NativeWatcher::bind_socket(run.root().join(format!("t/c6-{attempt}.sock")))?;
    let socket = watcher.socket().to_owned();
    let result = (|| {
        let command = format!(
            "/usr/bin/env IX_BUILD_STATE={} IX_BUILD_CONFIG={} PATH={}:\"$PATH\" {} fixture-native-watcher --socket {} --board {} --program {} --lane {} --log {}",
            evidence::bash_word(&queue.store.path),
            evidence::bash_word(&queue.store.policy),
            evidence::bash_word(
                queue
                    .binary
                    .parent()
                    .ok_or("private ix-build directory is unavailable")?
            ),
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
        let watcher_pid = source.verify_fixture_build_store(
            &queue.binary,
            &queue.store.path,
            &queue.store.policy,
        )?;
        let capture = live_capture::collect(&log, run.program(), run.lane(), 2, 100, 60_000)?;
        let window = SampleWindow {
            since_ms: capture.started_unix_ms,
            through_ms: c6_inventory::queue_clock_ms()?,
        };
        if source.verify_fixture_build_store(
            &queue.binary,
            &queue.store.path,
            &queue.store.policy,
        )? != watcher_pid
        {
            return Err("the private C6 watcher changed during capture".into());
        }
        // A read starting in the same clock tick cannot strictly follow the capture.
        std::thread::sleep(Duration::from_millis(1));
        let after = queue.read(false)?;
        evidence::write_json(&directory.join("queue-after.json"), &after.queue.evidence())?;
        evidence::write_json(&directory.join("store-after.json"), &after.local.evidence())?;
        let scope_after = sample_scope(prepared)?;
        evidence::write_json(&directory.join("scope-after.json"), &scope_after)?;
        require_scope(&scope, &scope_after)?;
        if after.worker_seen_ms <= before.worker_seen_ms || before.generation != after.generation {
            return Err("C6 cannot confirm continuous use of the private worker store".into());
        }
        c6_inventory::require_private_bracket(window, &before.queue, &after.queue)?;
        evidence::write_once(
            &directory.join("fresh-frames.jsonl"),
            capture.raw_text().as_bytes(),
        )?;
        evidence::write_json(
            &directory.join("capture.json"),
            &json!({
                "queue_pid":queue.process.id(), "queue_endpoint":queue.address.to_string(),
                "queue_listener_inode":queue.socket_inode, "watcher_stdout":log,
                "watcher_pid":watcher_pid, "host_agent_pid":queue.worker.id(),
                "host_name":queue.store.host, "host_state":queue.store.path,
                "host_store_generation":before.generation, "host_policy":queue.store.policy,
                "worker_seen_before_ms":before.worker_seen_ms, "worker_seen_after_ms":after.worker_seen_ms,
                "watcher_stdout_identity":capture.source_identity,
                "since_ms":window.since_ms, "through_ms":window.through_ms,
                "samples":capture.samples,"complete":capture.complete(),
            }),
        )?;
        Ok(crate::score_c6_capture(
            &capture,
            1,
            window,
            Some(before.queue.before()),
            Some(after.queue.after()),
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

    #[test]
    #[trace("FR-057-AC-38", "FR-062-AC-2")]
    fn c6_requires_fresh_enrolled_worker() {
        let worker = json!({"hosts":{"titan":{"platform":"linux","seen_ms":9_800}}});
        assert_eq!(
            fresh_worker(&worker, "titan", 10_000, 10_100).unwrap(),
            9_800
        );
        assert!(fresh_worker(&worker, "other", 10_000, 10_100).is_err());
        assert!(fresh_worker(&worker, "titan", 20_000, 21_000).is_err());
        assert!(fresh_worker(&json!({"hosts":{}}), "titan", 10_000, 10_100).is_err());
    }

    #[test]
    #[trace("FR-057-AC-38", "FR-062-AC-2")]
    fn c6_binds_a_qualified_empty_store_to_its_held_directory() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state");
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        let store = HostStore {
            home: root.path().into(),
            directory: pin_directory(&path).unwrap(),
            path,
            policy: root.path().join("policy.json"),
            policy_sha256: "fixture-policy".into(),
            host: "titan".into(),
        };
        let empty = json!({"host":"titan", "store_id":EMPTY_STORE_ID,
            "source_error":null,"requests":[],"events":[],"used_units":0,
            "queued_by_owner":{},"running_by_owner":{},"state_path":store.path,
            "store":{"path":store.path,"available":true,"state_file_present":false,"other_files":[],"problem":null},
            "policy_file":{"path":store.policy,"sha256":"fixture-policy"}});
        let generation = store.verify(&empty).unwrap();
        assert!(matches!(generation, StoreGeneration::EmptyDirectory { .. }));
        assert_eq!(store.verify(&empty).unwrap(), generation);
        let mut stale = empty.clone();
        stale["state_path"] = json!("/other/state");
        assert!(store.verify(&stale).is_err());
        let mut history = empty.clone();
        history["store"]["other_files"] = json!(["initialized.json"]);
        assert!(store.verify(&history).is_err());
        let mut occupied = empty.clone();
        occupied["requests"] = json!([{"request_id":"unexpected"}]);
        assert!(store.verify(&occupied).is_err());

        evidence::write_once(&store.path.join("state.json"), b"{}").unwrap();
        assert!(store.verify(&empty).is_err());
        let mut initialized = empty.clone();
        initialized["store"]["state_file_present"] = json!(true);
        assert!(store.verify(&initialized).is_err());
        initialized["store_id"] = json!("428d548d2cba4b80b4df923425c9ada5");
        assert!(matches!(
            store.verify(&initialized).unwrap(),
            StoreGeneration::Initialized { .. }
        ));

        fs::rename(&store.path, root.path().join("replaced")).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&store.path)
            .unwrap();
        assert!(store.verify(&empty).is_err());
    }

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
