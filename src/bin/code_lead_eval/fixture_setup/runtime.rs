// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    io::{self, Write},
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt},
        net::UnixStream,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{Result, evidence};

pub(crate) const RUN_MARKER: &str = "SWM1500_BD_RUN_ROOT";
const SUPERVISOR_MARKER: &str = "SWM1500_FIXTURE_SUPERVISOR_PID";

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct RunnerIdentity {
    pid: u32,
    start_ticks: u64,
    boot_id: String,
}

impl RunnerIdentity {
    fn active(pid: u32) -> Result<Self> {
        let start_ticks = start_ticks(pid)?.ok_or("exact fixture runner PID vanished")?;
        Ok(Self {
            pid,
            start_ticks,
            boot_id: boot_id()?,
        })
    }

    fn read(root: &Path) -> Result<Self> {
        let identity: Self =
            serde_json::from_value(read_run_receipt(&root.join("run-identity.json"))?)?;
        if identity.pid == 0
            || identity.start_ticks == 0
            || !evidence::looks_like_uuid(&identity.boot_id)
        {
            return Err("fixture retirement lacks a valid runner PID, generation or boot".into());
        }
        Ok(identity)
    }
}

fn read_run_receipt(path: &Path) -> Result<serde_json::Value> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err("fixture retirement receipt must be a regular file".into());
    }
    evidence::read_json(path)
}

fn boot_id() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let id = id.trim();
    if !evidence::looks_like_uuid(id) {
        return Err("fixture host boot identity is unreadable".into());
    }
    Ok(id.to_owned())
}

pub(super) fn canonical_run_root(path: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .ok_or("run root lacks parent")?
        .canonicalize()?;
    let name = path.file_name().ok_or("run root lacks name")?;
    if parent != mounted_runs()? {
        return Err("use a canonical owner-private SWM-1500 run root on /mnt/build".into());
    }
    Ok(parent.join(name))
}

pub(super) fn require_supervisor() -> Result<()> {
    let claimed = std::env::var(SUPERVISOR_MARKER)
        .ok()
        .and_then(|pid| pid.parse::<i32>().ok());
    let current = rustix::process::getppid().map(|pid| pid.as_raw_pid());
    if claimed.is_none() || claimed != current {
        return Err("fixture worker requires its exact outer supervisor".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn supervise_fixture(root: &Path, mode: &str, launch: &[u8]) -> Result<()> {
    use rustix::process::{Pid, child_subreaper, set_child_subreaper};

    let previous = child_subreaper()?;
    set_child_subreaper(Some(Pid::INIT))?;
    let mut command = Command::new("/proc/self/exe");
    command
        .args(["fixture", "worker", mode])
        .env(SUPERVISOR_MARKER, std::process::id().to_string());
    let result = supervise_child(root, &mut command, launch, wait_for_descendants);
    let restored = set_child_subreaper(previous).map_err(Into::into);
    combine(result, restored)
}

#[cfg(not(target_os = "linux"))]
pub(super) fn supervise_fixture(_: &Path, _: &str, _: &[u8]) -> Result<()> {
    Err("exact private fixture supervision requires Linux process proof".into())
}

fn supervise_child(
    root: &Path,
    command: &mut Command,
    launch: &[u8],
    reap_descendants: impl FnOnce() -> Result<()>,
) -> Result<()> {
    match fs::symlink_metadata(root) {
        Ok(_) => return Err("fixture supervisor requires an unused private run root".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    let expected = RunnerIdentity::active(child.id());
    // It cannot initialize a run until the supervisor has its exact generation.
    let submitted = match child.stdin.take() {
        Some(mut input) if expected.is_ok() => input.write_all(launch).map_err(Into::into),
        Some(_) => Ok(()),
        None => Err("fixture worker stdin was not piped".into()),
    };
    let status = child.wait()?;
    let reaped = reap_descendants();
    let expected = expected?;
    let result = combine(submitted, fixture_exit(status));
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => combine(
            combine(result, reaped),
            if status.success() {
                Err("fixture worker exited without its private run root".into())
            } else {
                Ok(())
            },
        ),
        Err(error) => combine(combine(result, reaped), Err(error.into())),
        Ok(_) => combine(
            result,
            reaped.and_then(|()| retire_owned_run(root, &expected, status)),
        ),
    }
}

fn fixture_exit(status: ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(format!("fixture worker exited with {status}").into())
    }
}

pub(super) fn combine(result: Result<()>, cleanup: Result<()>) -> Result<()> {
    match (result, cleanup) {
        (Err(cause), Err(cleanup)) => Err(format!("{cause}; {cleanup}").into()),
        (Err(cause), Ok(())) | (Ok(()), Err(cause)) => Err(cause),
        (Ok(()), Ok(())) => Ok(()),
    }
}

#[cfg(target_os = "linux")]
fn wait_for_descendants() -> Result<()> {
    use rustix::{
        io::Errno,
        process::{WaitOptions, wait},
    };

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match wait(WaitOptions::NOHANG) {
            Err(Errno::CHILD) => return Ok(()),
            Ok(_) | Err(Errno::INTR) if Instant::now() >= deadline => {
                return Err("owned fixture descendants have not exited; retaining assets".into());
            }
            Ok(Some(_)) | Err(Errno::INTR) => {}
            Ok(None) => thread::sleep(Duration::from_millis(25)),
            Err(error) => return Err(error.into()),
        }
    }
}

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
    let deadline = Instant::now() + Duration::from_secs(3);
    let (pending, live) = loop {
        let state = cleanup_state(root)?;
        if !state.0.is_empty() || state.1.is_empty() || Instant::now() >= deadline {
            break state;
        }
        thread::sleep(Duration::from_millis(50));
    };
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
    evidence::write_json(
        &root.join("run-identity.json"),
        &json!(RunnerIdentity::active(std::process::id())?),
    )
}

pub(super) fn verify_worker_root(root: &Path) -> Result<()> {
    private_run_dir(root, &mounted_runs()?)?;
    if RunnerIdentity::read(root)? != RunnerIdentity::active(std::process::id())? {
        return Err("fixture output root does not belong to the current worker generation".into());
    }
    Ok(())
}

pub(crate) fn retire_assets(path: &str) -> Result<()> {
    let root = private_run_dir(Path::new(path), &mounted_runs()?)?;
    retire_verified(&root)
}

fn private_run_dir(requested: &Path, parent: &Path) -> Result<PathBuf> {
    let metadata = fs::symlink_metadata(requested)?;
    let current = fs::metadata("/proc/self")?;
    let root = requested.canonicalize()?;
    if root.parent() != Some(parent)
        || !metadata.is_dir()
        || metadata.uid() != current.uid()
        || metadata.mode() & 0o077 != 0
    {
        return Err("retirement requires an owner-private standalone run root".into());
    }
    Ok(root)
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
    retire_recorded(root, RunnerIdentity::read(root)?, None)
}

fn retire_owned_run(root: &Path, expected: &RunnerIdentity, status: ExitStatus) -> Result<()> {
    let parent = root
        .parent()
        .ok_or("fixture retirement lacks an owned parent directory")?;
    if private_run_dir(root, parent)? != root {
        return Err("private fixture run root changed during supervision; retaining assets".into());
    }
    let actual = RunnerIdentity::read(root)?;
    if &actual != expected {
        return Err(
            "recorded fixture runner differs from the exact waited worker; retaining assets".into(),
        );
    }
    retire_recorded(root, actual, Some(status))
}

fn retire_recorded(
    root: &Path,
    identity: RunnerIdentity,
    status: Option<ExitStatus>,
) -> Result<()> {
    if identity.boot_id == boot_id()? && start_ticks(identity.pid)? == Some(identity.start_ticks) {
        return Err("the exact recorded runner generation is still live; retaining assets".into());
    }
    let summary = read_run_receipt(&root.join("cleanup-summary.json"))?;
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
    let retirement = root.join("assets-retirement.json");
    match fs::symlink_metadata(&retirement) {
        Ok(_) => {
            return if assets.is_empty() && matches_retirement(&retirement, &identity) {
                Ok(())
            } else {
                Err("prior retirement receipt disagrees with this runner or its assets".into())
            };
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    for (asset, directory) in &assets {
        let removed = if *directory {
            fs::remove_dir_all(asset)
        } else {
            fs::remove_file(asset)
        };
        if let Err(error) = removed
            && error.kind() != io::ErrorKind::NotFound
        {
            return Err(error.into());
        }
    }
    let retained = evidence::write_json(
        &retirement,
        &json!({
            "runner":&identity,"provider_retirement_verified":true,
            "waited_worker_status":status.map(|status| json!({"exit_code":status.code(),"status":status.to_string()})),
            "removed":assets.iter().filter_map(|(asset,_)|asset.file_name()?.to_str()).collect::<Vec<_>>(),
            "durable_state_retained":true
        }),
    );
    match retained {
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|io| io.kind() == io::ErrorKind::AlreadyExists)
                && matches_retirement(&retirement, &identity) =>
        {
            Ok(())
        }
        result => result,
    }
}

fn matches_retirement(receipt: &Path, identity: &RunnerIdentity) -> bool {
    read_run_receipt(receipt).is_ok_and(|prior| {
        prior["runner"] == json!(identity)
            && prior["provider_retirement_verified"] == true
            && prior["durable_state_retained"] == true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Read,
        time::{SystemTime, UNIX_EPOCH},
    };

    const PROBE: &str = "SWM1500_RETIREMENT_TEST_ROOT";
    const PROBE_OUTCOME: &str = "SWM1500_RETIREMENT_TEST_OUTCOME";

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
    fn supervisor_probe() {
        let Some(root) = std::env::var_os(PROBE).map(PathBuf::from) else {
            return;
        };
        let outcome = std::env::var(PROBE_OUTCOME).unwrap();
        let mut launch = String::new();
        io::stdin().read_to_string(&mut launch).unwrap();
        assert_eq!(launch, "exact fixture launch");
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        if outcome == "mismatch" {
            let mut identity = RunnerIdentity::active(std::process::id()).unwrap();
            identity.start_ticks += 1;
            evidence::write_json(&root.join("run-identity.json"), &json!(identity)).unwrap();
        } else {
            record_run_identity(&root).unwrap();
        }
        fs::create_dir(root.join("t")).unwrap();
        evidence::write_once(&root.join("retained.log"), b"fixture evidence").unwrap();
        let watcher =
            Process::spawn(&root, "watcher", Command::new("/usr/bin/sleep").arg("30")).unwrap();
        drop(watcher);
        if outcome == "unclean" {
            evidence::write_once(&root.join("supervised-wait-resources.json"), b"{}").unwrap();
            assert!(verify_cleanup(&root).is_err());
        } else {
            verify_cleanup(&root).unwrap();
        }
        if outcome == "fail" || outcome == "unclean" {
            std::process::exit(1);
        }
    }

    fn simulate_supervised(root: &Path, outcome: &str) -> Result<()> {
        let (_, module) = module_path!().split_once("::").unwrap();
        let mut probe = Command::new("/proc/self/exe");
        probe
            .args(["--exact", &format!("{module}::supervisor_probe")])
            .env(PROBE, root)
            .env(PROBE_OUTCOME, outcome)
            .stdout(Stdio::null());
        supervise_child(root, &mut probe, b"exact fixture launch", || Ok(()))
    }

    #[test]
    fn supervisor_retires_passed_and_failed_runs_after_owned_watcher_and_worker_exit() {
        let outer = test_root("supervised-retirement");
        for (outcome, exit) in [("pass", 0), ("fail", 1)] {
            let root = outer.join(outcome);
            let result = simulate_supervised(&root, outcome);
            assert_eq!(result.is_ok(), exit == 0);
            assert_eq!(
                fs::read(root.join("retained.log")).unwrap(),
                b"fixture evidence"
            );
            assert!(!root.join("t").exists());
            let receipt = evidence::read_json(&root.join("assets-retirement.json")).unwrap();
            assert_eq!(receipt["waited_worker_status"]["exit_code"], exit);
            assert_eq!(
                receipt["runner"],
                evidence::read_json(&root.join("run-identity.json")).unwrap()
            );
            assert_eq!(
                evidence::read_json(&root.join("cleanup-watcher.json")).unwrap()["retired"],
                true
            );
            retire_verified(&root).unwrap();
        }
        fs::remove_dir_all(outer).unwrap();
    }

    #[test]
    fn supervisor_retains_assets_for_mismatched_generation_or_unverified_wait_cleanup() {
        let outer = test_root("supervised-retirement-refusal");
        for (outcome, reason) in [
            ("mismatch", "differs from the exact waited worker"),
            ("unclean", "provider retirement is unverified"),
        ] {
            let root = outer.join(outcome);
            let error = simulate_supervised(&root, outcome).unwrap_err();
            assert!(error.to_string().contains(reason));
            assert!(root.join("t").is_dir());
            assert!(root.join("retained.log").is_file());
            assert!(!root.join("assets-retirement.json").exists());
        }
        fs::remove_dir_all(outer).unwrap();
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
