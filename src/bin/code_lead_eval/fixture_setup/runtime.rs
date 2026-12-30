// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs, io,
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt},
        net::UnixStream,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::json;

use super::{Result, evidence};

pub(crate) const RUN_MARKER: &str = "SWM1500_BD_RUN_ROOT";

pub(crate) fn stage(source: &Path, root: &Path) -> Result<PathBuf> {
    let target = root.join("native-driver");
    let mut executable = fs::File::open(source)?;
    io::copy(&mut executable, &mut evidence::output_file(&target)?)?;
    fs::set_permissions(&target, fs::Permissions::from_mode(0o500))?;
    Ok(target)
}

pub(crate) fn copy_verified(source: &Path, target: &Path, expected: &str, mode: u32) -> Result<()> {
    let mut input = fs::File::open(source)?;
    if !input.metadata()?.is_file() {
        return Err(format!("runtime input is not a regular file: {}", source.display()).into());
    }
    io::copy(&mut input, &mut evidence::output_file(target)?)?;
    fs::set_permissions(target, fs::Permissions::from_mode(mode))?;
    if evidence::file_digest(target)? != expected {
        return Err(format!("staged runtime SHA-256 mismatch at {}", target.display()).into());
    }
    Ok(())
}

pub(crate) fn stage_launcher_sources(
    upstream: &Path,
    private: &Path,
) -> Result<Vec<serde_json::Value>> {
    let mut pending = ["setup.md", "spec", "skills"].map(PathBuf::from).to_vec();
    let mut files = Vec::new();
    while let Some(relative) = pending.pop() {
        let source = upstream.join(&relative);
        let target = private.join(&relative);
        let metadata = fs::symlink_metadata(&source)?;
        if metadata.is_dir() {
            fs::DirBuilder::new().mode(0o700).create(&target)?;
            for entry in fs::read_dir(&source)? {
                pending.push(relative.join(entry?.file_name()));
            }
        } else if metadata.is_file() {
            let expected = evidence::file_digest(&source)?;
            let mode = if metadata.permissions().mode() & 0o111 != 0 {
                0o500
            } else {
                0o400
            };
            copy_verified(&source, &target, &expected, mode)?;
            files.push(json!({"path":relative,"sha256":expected}));
        } else {
            return Err(format!(
                "launcher dependency must be a regular file or directory: {}",
                source.display()
            )
            .into());
        }
    }
    files.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    Ok(files)
}

pub(crate) struct Process {
    child: Child,
    root: PathBuf,
    label: &'static str,
    finished: bool,
}

impl Process {
    pub(crate) fn spawn(root: &Path, label: &'static str, command: &mut Command) -> Result<Self> {
        let child = command.env(RUN_MARKER, root).process_group(0).spawn()?;
        let process = Self {
            child,
            root: root.into(),
            label,
            finished: false,
        };
        evidence::write_json(
            &root.join(format!("supervised-{label}.json")),
            &json!({"pid":process.child.id(),"scope_marker":root}),
        )?;
        Ok(process)
    }

    pub(crate) fn id(&self) -> u32 {
        self.child.id()
    }

    pub(crate) fn running(&mut self) -> Result<bool> {
        Ok(self.child.try_wait()?.is_none())
    }

    pub(crate) fn finish(&mut self) -> Result<()> {
        if self.finished {
            return Ok(());
        }
        let stopped = self.retire();
        let receipt = self.root.join(format!("cleanup-{}.json", self.label));
        evidence::write_json(
            &receipt,
            &json!({
                "pid":self.id(),"retired":stopped.is_ok(),"error":stopped.as_ref().err().map(ToString::to_string)
            }),
        )?;
        self.finished = true;
        stopped
    }

    fn retire(&mut self) -> Result<()> {
        let group = self.id();
        for (signal, timeout) in [
            ("-TERM", Duration::from_secs(1)),
            ("-KILL", Duration::from_secs(3)),
        ] {
            let members = group_members(group)?;
            if members.is_empty() {
                return self.confirm_reaped();
            }
            // A provider may rewrite or clear its process environment. The unreaped Child
            // still proves ownership of its group leader; descendants need inherited proof.
            let leader_is_owned = self.running()?;
            if members
                .iter()
                .any(|pid| !(*pid == group && leader_is_owned) && !has_marker(*pid, &self.root))
            {
                return self.confirm_disappeared_group();
            }
            let result = Command::new("/usr/bin/kill")
                .args([signal, "--", &format!("-{group}")])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()?;
            if !result.success() && !group_members(group)?.is_empty() {
                return Err(format!(
                    "could not signal private {} process group {group}",
                    self.label
                )
                .into());
            }
            let limit = Instant::now() + timeout;
            while Instant::now() < limit {
                if group_members(group)?.is_empty() {
                    return self.confirm_reaped();
                }
                thread::sleep(Duration::from_millis(50));
            }
        }
        Err(format!("private {} process group {group} is still live", self.label).into())
    }

    fn confirm_disappeared_group(&mut self) -> Result<()> {
        let group = self.id();
        // The leader or descendant can exit between stat and environment reads.
        // Only a fresh empty group can resolve doubt without signaling any process.
        if group_members(group)?.is_empty() {
            return self.confirm_reaped();
        }
        Err(format!(
            "{} has an unverifiable member in process group {group}",
            self.label
        )
        .into())
    }

    fn confirm_reaped(&mut self) -> Result<()> {
        // A process can disappear from the live group scan before its status is waitable.
        // Wait only on the owned child. Do not signal any PID from the now-empty group.
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            if self.child.try_wait()?.is_some() {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "owned {} process {} left its supervised group",
                    self.label,
                    self.id()
                )
                .into());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Err(error) = self.finish() {
            eprintln!("{} cleanup failed: {error}", self.label);
        }
    }
}

fn group_members(group: u32) -> Result<Vec<u32>> {
    let mut members = Vec::new();
    for pid in proc_ids()? {
        let Ok(raw) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        let Some((_, fields)) = raw.rsplit_once(") ") else {
            continue;
        };
        let mut fields = fields.split_whitespace();
        if fields.next() != Some("Z")
            && fields.nth(1).and_then(|value| value.parse().ok()) == Some(group)
        {
            members.push(pid);
        }
    }
    Ok(members)
}

fn proc_ids() -> Result<Vec<u32>> {
    Ok(fs::read_dir("/proc")?
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .collect())
}

fn has_marker(pid: u32, root: &Path) -> bool {
    let Ok(environment) = fs::read(format!("/proc/{pid}/environ")) else {
        return false;
    };
    let marker = format!("{RUN_MARKER}=");
    environment.split(|byte| *byte == 0).any(|entry| {
        entry.strip_prefix(marker.as_bytes()) == Some(root.as_os_str().as_encoded_bytes())
    })
}

pub(crate) fn verify_cleanup(root: &Path) -> Result<()> {
    let (pending, live) = cleanup_state(root)?;
    evidence::write_json(
        &root.join("cleanup-summary.json"),
        &json!({
            "retired":pending.is_empty() && live.is_empty(),"unverified_providers":pending,"live_marked_pids":live
        }),
    )?;
    if pending.is_empty() && live.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "private cleanup unverified; providers {pending:?}, owned live processes {live:?}"
        )
        .into())
    }
}

fn cleanup_state(root: &Path) -> Result<(Vec<String>, Vec<u32>)> {
    let mut pending = Vec::new();
    for entry in fs::read_dir(root)? {
        let name = entry?.file_name();
        let Some(label) = name
            .to_str()
            .and_then(|name| name.strip_prefix("supervised-"))
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        let receipt = root.join(format!("cleanup-{label}.json"));
        if !evidence::read_json(&receipt).is_ok_and(|result| result["retired"] == true) {
            pending.push(label.to_owned());
        }
    }
    let mut sockets = vec![root.join("redis.sock")];
    if let Ok(socket) = fs::read_to_string(root.join("herdr-socket.txt")) {
        sockets.push(PathBuf::from(socket));
    }
    if root
        .join("supervised-fleet-queue-app-server.json")
        .is_file()
    {
        sockets.push(root.join("lead-home/app-server-control/app-server-control.sock"));
    }
    for socket in sockets {
        let retired = match fs::symlink_metadata(&socket) {
            Err(error) => error.kind() == io::ErrorKind::NotFound,
            Ok(metadata) => {
                metadata.file_type().is_socket()
                    && UnixStream::connect(&socket).is_err_and(|error| {
                        matches!(
                            error.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                        )
                    })
            }
        };
        if !socket.starts_with(root) || !retired {
            pending.push(socket.display().to_string());
        }
    }
    let live: Vec<_> = proc_ids()?
        .into_iter()
        .filter(|pid| has_marker(*pid, root))
        .collect();
    Ok((pending, live))
}

fn start_ticks(pid: u32) -> Result<Option<u64>> {
    let raw = match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(raw) => raw,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let ticks = raw
        .rsplit_once(") ")
        .and_then(|(_, fields)| fields.split_whitespace().nth(19))
        .and_then(|ticks| ticks.parse().ok())
        .ok_or("process generation is unreadable")?;
    Ok(Some(ticks))
}

pub(crate) fn record_run_identity(root: &Path) -> Result<()> {
    let pid = std::process::id();
    let ticks = start_ticks(pid)?.ok_or("runner PID vanished")?;
    evidence::write_json(
        &root.join("run-identity.json"),
        &json!({
            "pid":pid,"start_ticks":ticks,"boot_id":fs::read_to_string("/proc/sys/kernel/random/boot_id")?.trim()
        }),
    )
}

pub(crate) fn retire_assets(path: &str) -> Result<()> {
    let requested = Path::new(path);
    let metadata = fs::symlink_metadata(requested)?;
    let current = fs::metadata("/proc/self")?;
    let root = requested.canonicalize()?;
    let allowed = mounted_runs()?;
    if root.parent() != Some(allowed.as_path())
        || !metadata.is_dir()
        || metadata.uid() != current.uid()
        || metadata.mode() & 0o077 != 0
    {
        return Err("retirement requires an owner-private standalone run root".into());
    }
    retire_verified(&root)
}

pub(crate) fn mounted_runs() -> Result<PathBuf> {
    let owner = fs::metadata("/proc/self")?.uid();
    let runs = PathBuf::from("/mnt/build/s1500/runs");
    for directory in [Path::new("/mnt/build/s1500"), runs.as_path()] {
        let metadata = fs::symlink_metadata(directory)?;
        if !metadata.is_dir()
            || metadata.uid() != owner
            || metadata.mode() & 0o077 != 0
            || directory.canonicalize()? != directory
        {
            return Err(
                "expected canonical owner-private SWM-1500 directories on /mnt/build".into(),
            );
        }
    }
    Ok(runs)
}

fn retire_verified(root: &Path) -> Result<()> {
    let identity = evidence::read_json(&root.join("run-identity.json"))?;
    let pid = identity["pid"]
        .as_u64()
        .and_then(|id| u32::try_from(id).ok())
        .filter(|id| *id > 0)
        .ok_or("retirement lacks the recorded runner PID")?;
    let ticks = identity["start_ticks"]
        .as_u64()
        .ok_or("retirement lacks the recorded runner generation")?;
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let recorded_boot = evidence::exact_text(&identity, "boot_id")?;
    if recorded_boot == boot.trim() && start_ticks(pid)? == Some(ticks) {
        return Err("the exact recorded runner generation is still live; retaining assets".into());
    }
    let summary = evidence::read_json(&root.join("cleanup-summary.json"))?;
    let (pending, live) = cleanup_state(root)?;
    if summary["retired"] != true || !pending.is_empty() || !live.is_empty() {
        return Err("provider retirement is unverified; retaining all assets".into());
    }
    let artifacts = root.join("artifacts");
    let driver = root.join("native-driver");
    for other in proc_ids()? {
        if fs::read_link(format!("/proc/{other}/exe"))
            .is_ok_and(|exe| exe == driver || exe.starts_with(&artifacts))
        {
            return Err(
                format!("staged runtime still executing as PID {other}; retaining assets").into(),
            );
        }
    }
    let mut assets = Vec::new();
    for (name, directory) in [("t", true), ("artifacts", true), ("native-driver", false)] {
        let asset = root.join(name);
        match fs::symlink_metadata(&asset) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
            Ok(metadata)
                if (directory && metadata.is_dir()) || (!directory && metadata.is_file()) =>
            {
                assets.push((asset, directory))
            }
            Ok(_) => {
                return Err(format!("unexpected staged asset type at {}", asset.display()).into());
            }
        }
    }
    for (asset, directory) in &assets {
        if *directory {
            fs::remove_dir_all(asset)?;
        } else {
            fs::remove_file(asset)?;
        }
    }
    evidence::write_json(
        &root.join("assets-retirement.json"),
        &json!({
            "runner":identity,"provider_retirement_verified":true,
            "removed":assets.iter().filter_map(|(asset,_)|asset.file_name()?.to_str()).collect::<Vec<_>>(),
            "durable_state_retained":true
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_root(case: &str) -> PathBuf {
        let parent = std::env::temp_dir();
        let sequence = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = parent.join(format!("bd-test-{}-{sequence}-{case}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        root
    }

    #[test]
    fn staged_executable_survives_replacement_of_the_shared_cargo_path() {
        let root = test_root("staging");
        let cargo = root.join("shared-driver");
        fs::copy("/proc/self/exe", &cargo).unwrap();
        let private = stage(&cargo, &root).unwrap();
        let replacement = root.join("replacement");
        fs::copy("/usr/bin/false", &replacement).unwrap();
        fs::rename(replacement, &cargo).unwrap();
        let old = Command::new(&private).arg("--list").output().unwrap();
        assert!(old.status.success());
        assert!(
            String::from_utf8(old.stdout)
                .unwrap()
                .contains("staged_executable_survives_replacement")
        );
        assert_ne!(
            evidence::file_digest(&private).unwrap(),
            evidence::file_digest(&cargo).unwrap()
        );
        assert_eq!(
            fs::metadata(&private).unwrap().permissions().mode() & 0o777,
            0o500
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn verifies_copied_runtime_bytes_against_the_approved_hash() {
        let root = test_root("runtime-hash");
        let upstream = root.join("upstream");
        evidence::write_once(&upstream, b"approved runtime").unwrap();
        let approved = evidence::file_digest(&upstream).unwrap();
        let staged = root.join("stage");
        copy_verified(&upstream, &staged, &approved, 0o500).unwrap();
        fs::write(&upstream, b"changed upstream").unwrap();
        assert_eq!(evidence::file_digest(&staged).unwrap(), approved);
        assert!(copy_verified(&upstream, &root.join("bad-stage"), &approved, 0o500).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refusal_reaps_the_supervised_process_and_preserves_the_log() {
        let root = test_root("refusal");
        evidence::write_once(&root.join("native-refusal.json"), br#"{"refused":true}"#).unwrap();
        let result = (|| -> Result<()> {
            let _provider = Process::spawn(
                &root,
                "fixture",
                &mut Command::new("/usr/bin/sleep").arg("30"),
            )?;
            Err("recorded refusal".into())
        })();
        assert_eq!(result.unwrap_err().to_string(), "recorded refusal");
        verify_cleanup(&root).unwrap();
        assert_eq!(
            evidence::read_json(&root.join("cleanup-fixture.json")).unwrap()["retired"],
            true
        );
        assert_eq!(
            evidence::read_json(&root.join("native-refusal.json")).unwrap()["refused"],
            true
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unverifiable_cleanup_reports_the_provider_without_removing_logs() {
        let root = test_root("cleanup-error");
        evidence::write_json(&root.join("supervised-orphan.json"), &json!({"pid":4})).unwrap();
        let error = verify_cleanup(&root).unwrap_err();
        assert!(error.to_string().contains("orphan"));
        assert!(root.join("supervised-orphan.json").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn owned_group_leader_is_reaped_even_when_it_clears_its_environment() {
        let root = test_root("exec-clears-env");
        let mut provider = Process::spawn(
            &root,
            "fixture",
            &mut Command::new("/usr/bin/env").args(["-i", "/usr/bin/sleep", "30"]),
        )
        .unwrap();
        evidence::poll("controlled leader exec", Duration::from_secs(2), || {
            let executable = fs::read_link(format!("/proc/{}/exe", provider.id()))?;
            Ok((executable.ends_with("sleep") && !has_marker(provider.id(), &root)).then_some(()))
        })
        .unwrap();
        provider.finish().unwrap();
        verify_cleanup(&root).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn empty_group_confirmation_waits_for_the_owned_child_exit_status() {
        let root = test_root("retire-child-status-race");
        let mut provider = Process::spawn(
            &root,
            "fixture",
            &mut Command::new("/usr/bin/sleep").arg("0.05"),
        )
        .unwrap();
        provider.confirm_reaped().unwrap();
        assert!(!provider.running().unwrap());
        provider.finish().unwrap();
        verify_cleanup(&root).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn transient_member_disappearance_allows_exact_reap_but_live_unknown_stops_retirement() {
        let root = test_root("retire-member-race");
        let mut exited =
            Process::spawn(&root, "exited", &mut Command::new("/usr/bin/true")).unwrap();
        evidence::poll("fixture owned leader exit", Duration::from_secs(2), || {
            Ok((!exited.running()?).then_some(()))
        })
        .unwrap();
        exited.confirm_disappeared_group().unwrap();
        exited.finish().unwrap();

        let mut live =
            Process::spawn(&root, "live", &mut Command::new("/usr/bin/sleep").arg("30")).unwrap();
        let mut unknown = Command::new("/usr/bin/sleep")
            .arg("30")
            .env_remove(RUN_MARKER)
            .process_group(i32::try_from(live.id()).unwrap())
            .spawn()
            .unwrap();
        assert!(group_members(live.id()).unwrap().contains(&unknown.id()));
        assert!(!has_marker(unknown.id(), &root));
        let refusal = live.finish();
        assert!(unknown.try_wait().unwrap().is_none());
        unknown.kill().unwrap();
        unknown.wait().unwrap();
        live.child.kill().unwrap();
        live.child.wait().unwrap();
        assert!(
            refusal
                .unwrap_err()
                .to_string()
                .contains("unverifiable member")
        );
        assert_eq!(
            evidence::read_json(&root.join("cleanup-live.json")).unwrap()["retired"],
            false
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn retirement_preserves_assets_if_the_exact_runner_is_still_live() {
        let root = test_root("retire-live");
        record_run_identity(&root).unwrap();
        verify_cleanup(&root).unwrap();
        fs::create_dir(root.join("t")).unwrap();
        assert!(
            retire_verified(&root)
                .unwrap_err()
                .to_string()
                .contains("still live")
        );
        assert!(root.join("t").is_dir());
        assert!(!root.join("assets-retirement.json").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
