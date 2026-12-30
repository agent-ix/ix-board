// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stage a private runtime and retire it only after the worker and its children exit.

use std::{
    env, fs, io,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

use sha2::{Digest, Sha256};

use super::{LiveArgs, pinned_executable, require_fixture_proof, write_once};

const RUNTIME: &str = "runtime";
const READY_TO_RETIRE: &str = "providers-stopped";

pub(super) fn create_run(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("private run has no state parent")?;
    let parent = parent
        .canonicalize()
        .map_err(|error| format!("resolve run parent: {error}"))?;
    verify_state(&parent)?;
    let root = parent.join(root.file_name().ok_or("private run has no name")?);
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&root)
        .map_err(|error| format!("create unused private live run directory: {error}"))?;
    Ok(root)
}

fn verify_state(path: &Path) -> Result<(), String> {
    let state = match env::var_os("XDG_STATE_HOME") {
        Some(state) => PathBuf::from(state),
        None => super::home_path(".local/state")?,
    };
    if !state.is_absolute() {
        return Err("user state directory must be absolute".into());
    }
    let state = state
        .canonicalize()
        .map_err(|error| format!("resolve user state: {error}"))?;
    if !path.starts_with(&state)
        || ["/tmp", "/var/tmp", "/dev/shm", "/run"]
            .iter()
            .any(|directory| path.starts_with(directory))
    {
        return Err("private run must be under the user state directory, outside shared temporary directories".into());
    }
    Ok(())
}

pub(super) fn supervise(root: &Path, board: &Path) -> Result<(), String> {
    let runtime = root.join(RUNTIME);
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&runtime)
        .map_err(|error| format!("create fixture runtime: {error}"))?;
    let evaluator = match stage_intake(root, &runtime, board) {
        Ok(evaluator) => evaluator,
        Err(reason) => return require_fixture_proof([Err(reason), retire(&runtime)]),
    };
    let outcome = match run_worker(&evaluator, &runtime) {
        Worker::NeverStarted(reason) => require_fixture_proof([Err(reason), retire(&runtime)]),
        Worker::Started(exited) => retire_after(&runtime, exited),
    };
    let fixture = match fs::read_to_string(root.join("fixture-worker-error.txt")) {
        Ok(reason) => Err(reason),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("read fixture worker result: {error}")),
    };
    require_fixture_proof([fixture, outcome])
}

enum Worker {
    NeverStarted(String),
    Started(Result<(), String>),
}

fn stage_intake(root: &Path, runtime: &Path, board: &Path) -> Result<PathBuf, String> {
    fs::create_dir(runtime.join("scratch"))
        .map_err(|error| format!("create fixture scratch: {error}"))?;
    let selected = stage_executable(board, &runtime.join("ix-board"), None, "approved Board")?;
    let pin = digest(&selected)?;
    write_once(&runtime.join("board.sha256"), pin.as_bytes())?;
    write_once(
        &root.join("board-source.json"),
        serde_json::json!({"source": board, "sha256": pin})
            .to_string()
            .as_bytes(),
    )?;
    // /proc/self/exe opens the executing inode even if a concurrent build replaced its path.
    stage_executable(
        Path::new("/proc/self/exe"),
        &runtime.join("ix-board-lead-eval"),
        None,
        "running evaluator",
    )
}

pub(super) fn board(runtime: &Path) -> Result<PathBuf, String> {
    let pin = fs::read_to_string(runtime.join("board.sha256"))
        .map_err(|error| format!("read selected Board SHA-256: {error}"))?;
    pinned_executable(&runtime.join("ix-board"), &pin, "selected Board")
}

#[cfg(target_os = "linux")]
fn run_worker(evaluator: &Path, runtime: &Path) -> Worker {
    use rustix::process::{Pid, child_subreaper, set_child_subreaper};

    let original = match child_subreaper() {
        Ok(original) => original,
        Err(error) => return Worker::NeverStarted(format!("inspect fixture subreaper: {error}")),
    };
    if let Err(error) = set_child_subreaper(Some(Pid::INIT)) {
        return Worker::NeverStarted(format!("own fixture descendants: {error}"));
    }
    // This CLI process has no other work or live children. Adoption covers native tools
    // that detached from Herdr or created a new process group during the run.
    let worker = Command::new(evaluator)
        .arg("fixture-live-worker")
        .args(env::args_os().skip(2))
        .env("TMPDIR", runtime.join("scratch"))
        .spawn();
    let combine_restore = |result| {
        let restored = set_child_subreaper(original)
            .map_err(|error| format!("restore fixture subreaper: {error}"));
        require_fixture_proof([result, restored])
    };
    let mut worker = match worker {
        Ok(worker) => worker,
        Err(error) => {
            return Worker::NeverStarted(
                combine_restore(Err(format!("start owned fixture worker: {error}"))).unwrap_err(),
            );
        }
    };
    let status = worker
        .wait()
        .map_err(|error| format!("wait for owned fixture worker: {error}"));
    let result = status.and_then(|status| {
        require_fixture_proof([
            if matches!(status.code(), Some(0 | 1)) {
                Ok(())
            } else {
                Err(format!("fixture worker exited with {status}"))
            },
            wait_for_descendants(Duration::from_secs(5)),
            if status.code() == Some(1)
                && !runtime.with_file_name("fixture-worker-error.txt").is_file()
            {
                Err("fixture worker exited unsuccessfully without a recorded fixture result".into())
            } else {
                Ok(())
            },
        ])
    });
    Worker::Started(combine_restore(result))
}

#[cfg(not(target_os = "linux"))]
fn run_worker(_: &Path, _: &Path) -> Worker {
    Worker::NeverStarted(
        "private fixture runtime retirement requires Linux process ownership verification".into(),
    )
}

#[cfg(target_os = "linux")]
fn wait_for_descendants(bound: Duration) -> Result<(), String> {
    use rustix::{
        io::Errno,
        process::{WaitOptions, wait},
    };
    let deadline = Instant::now() + bound;
    loop {
        match wait(WaitOptions::NOHANG) {
            Err(Errno::CHILD) => return Ok(()),
            Ok(_) | Err(Errno::INTR) if Instant::now() >= deadline => {
                return Err(
                    "owned fixture descendants did not exit before the retirement bound".into(),
                );
            }
            Ok(Some(_)) | Err(Errno::INTR) => {}
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(error) => return Err(format!("verify owned fixture descendant exit: {error}")),
        }
    }
}

fn receipt(runtime: &Path) -> Result<(), String> {
    let document = fs::read(runtime.join(READY_TO_RETIRE));
    if document
        .as_deref()
        .is_ok_and(|bytes| bytes == b"providers stopped\n")
    {
        Ok(())
    } else {
        Err("fixture worker did not verify provider teardown".into())
    }
}

fn retire(runtime: &Path) -> Result<(), String> {
    fs::remove_dir_all(runtime).map_err(|error| {
        format!(
            "remove private fixture runtime {}: {error}",
            runtime.display()
        )
    })
}

fn retire_after(runtime: &Path, exited: Result<(), String>) -> Result<(), String> {
    require_fixture_proof([exited, receipt(runtime)])
        .map_err(|error| format!("{error}. Retained runtime at {}", runtime.display()))?;
    retire(runtime)
}

pub(super) fn stop_child(child: &mut Child) -> Result<(), String> {
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_secs(5);
    let killed = child.kill();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            Ok(None) => {
                return Err(format!(
                    "private provider {pid} did not exit after stop ({killed:?})"
                ));
            }
            Err(error) => return Err(format!("verify private provider {pid} exit: {error}")),
        }
    }
}

pub(crate) fn worker(args: LiveArgs) -> Result<(), String> {
    super::validate_args(&args)?;
    let root = args
        .role_definition
        .parent()
        .ok_or("private run has no root")?
        .canonicalize()
        .map_err(|error| format!("resolve private run: {error}"))?;
    verify_state(&root)?;
    let runtime = root.join(RUNTIME);
    let expected = runtime.join("ix-board-lead-eval");
    if env::current_exe().ok().as_deref() != Some(&expected)
        || env::var_os("TMPDIR").as_deref() != Some(runtime.join("scratch").as_os_str())
    {
        return Err("live worker requires its staged evaluator and run-owned scratch".into());
    }
    let result = super::run_fixture(&args, &root, &runtime);
    if let Err(reason) = &result {
        if let Err(error) = write_once(&root.join("fixture-worker-error.txt"), reason.as_bytes()) {
            return Err(format!("{reason}. Record fixture worker failure: {error}"));
        }
    }
    result
}

pub(super) fn providers_stopped(runtime: &Path) -> Result<(), String> {
    write_once(&runtime.join(READY_TO_RETIRE), b"providers stopped\n")
}

pub(super) fn stage_executable(
    source: &Path,
    destination: &Path,
    expected: Option<&str>,
    label: &str,
) -> Result<PathBuf, String> {
    if !source.is_absolute() {
        return Err(format!("{label} must be an absolute executable"));
    }
    let mut opened = fs::File::open(source).map_err(|error| format!("open {label}: {error}"))?;
    let before = opened
        .metadata()
        .map_err(|error| format!("inspect {label}: {error}"))?;
    if !before.is_file() || before.permissions().mode() & 0o111 == 0 {
        return Err(format!("{label} must be an absolute executable"));
    }
    let mut staged = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(destination)
        .map_err(|error| format!("stage {label}: {error}"))?;
    io::copy(&mut opened, &mut staged).map_err(|error| format!("copy {label}: {error}"))?;
    let after = opened
        .metadata()
        .map_err(|error| format!("reinspect {label}: {error}"))?;
    if before.len() != after.len() || before.modified().ok() != after.modified().ok() {
        return Err(format!("{label} changed while staging"));
    }
    drop(staged);
    if let Some(expected) = expected {
        pinned_executable(destination, expected, label)?;
    }
    Ok(destination.to_owned())
}

pub(super) fn stage_launcher(source: &Path, pin: &str, runtime: &Path) -> Result<PathBuf, String> {
    let checkout = source
        .parent()
        .and_then(Path::parent)
        .ok_or("launcher source requires its dev-team checkout")?;
    let root = runtime.join("dev-team");
    let scripts = root.join("scripts");
    fs::create_dir_all(&scripts)
        .map_err(|error| format!("stage dev-team scripts directory: {error}"))?;
    for dependency in ["skills", "spec", "setup.md"] {
        copy_role_source(&checkout.join(dependency), &root.join(dependency))?;
    }
    stage_executable(
        source,
        &scripts.join("codex-role-lane"),
        Some(pin),
        "approved role launcher",
    )
}

fn copy_role_source(source: &Path, destination: &Path) -> Result<(), String> {
    let result = (|| -> io::Result<()> {
        let kind = fs::symlink_metadata(source)?.file_type();
        if kind.is_dir() {
            fs::create_dir(destination)?;
            for child in fs::read_dir(source)? {
                let child = child?;
                copy_role_source(&child.path(), &destination.join(child.file_name()))
                    .map_err(io::Error::other)?;
            }
        } else if kind.is_file() {
            fs::copy(source, destination)?;
        } else {
            return Err(io::Error::other("expected a regular file or directory"));
        }
        Ok(())
    })();
    result.map_err(|error| format!("stage approved role source {}: {error}", source.display()))
}

pub(super) fn digest(path: &Path) -> Result<String, String> {
    let mut digest = Sha256::new();
    let mut source =
        fs::File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
    io::copy(&mut source, &mut digest)
        .map_err(|error| format!("hash {}: {error}", path.display()))?;
    Ok(format!("{:x}", digest.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_executable_survives_replacement_at_its_source() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("candidate");
        let replacement = directory.path().join("replacement");
        let staged = directory.path().join("staged");
        use std::os::unix::fs::PermissionsExt;
        fs::write(&source, b"candidate A").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o700)).unwrap();
        let pin = digest(&source).unwrap();

        stage_executable(&source, &staged, Some(&pin), "candidate").unwrap();
        fs::write(&replacement, b"candidate B").unwrap();
        fs::rename(&replacement, &source).unwrap();

        assert_eq!(fs::read(&staged).unwrap(), b"candidate A");
        assert!(super::super::is_executable(&staged));
        assert_ne!(digest(&source).unwrap(), pin);
    }

    #[test]
    fn retirement_requires_exit_and_receipt_and_preserves_evidence() {
        let root = tempfile::tempdir().unwrap();
        let runtime = root.path().join(RUNTIME);
        fs::create_dir(&runtime).unwrap();
        fs::write(runtime.join("volatile"), b"scratch").unwrap();
        let evidence = root.path().join("native-rollout.jsonl");
        fs::write(&evidence, b"durable evidence").unwrap();

        assert!(
            retire_after(&runtime, Ok(()))
                .unwrap_err()
                .contains("did not verify provider teardown")
        );
        assert!(runtime.join("volatile").exists());
        providers_stopped(&runtime).unwrap();
        assert!(
            retire_after(&runtime, Err("child still present".into()))
                .unwrap_err()
                .contains("child still present")
        );
        assert!(runtime.join("volatile").exists());
        retire_after(&runtime, Ok(())).unwrap();

        assert!(!runtime.exists());
        assert_eq!(fs::read(&evidence).unwrap(), b"durable evidence");
    }

    #[cfg(target_os = "linux")]
    const RELEASE_SOCKET: &str = "IX_BOARD_TEST_RUNTIME_RELEASE_SOCKET";

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "run in an isolated process by the subreaper regression"]
    fn child_reaper_fixture() {
        use rustix::process::{Pid, set_child_subreaper};
        use std::os::unix::net::UnixListener;
        set_child_subreaper(Some(Pid::INIT)).unwrap();
        let test = std::env::current_exe().unwrap();
        let module = module_path!().split_once("::").unwrap().1;
        let rendezvous = tempfile::tempdir().unwrap();
        let socket = rendezvous.path().join("ready.sock");
        let release = UnixListener::bind(&socket).unwrap();
        release.set_nonblocking(true).unwrap();
        let status = Command::new(test)
            .args([
                "--exact",
                &format!("{module}::exit_before_child"),
                "--ignored",
            ])
            .env(RELEASE_SOCKET, socket)
            .status()
            .unwrap();
        assert!(status.success());
        let root = tempfile::tempdir().unwrap();
        providers_stopped(root.path()).unwrap();
        assert!(
            retire_after(root.path(), wait_for_descendants(Duration::from_millis(30))).is_err()
        );
        assert!(root.path().exists());
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match release.accept() {
                Ok((connection, _)) => {
                    drop(connection);
                    break;
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(error) => panic!("detached descendant did not reach its exit barrier: {error}"),
            }
        }
        retire_after(root.path(), wait_for_descendants(Duration::from_secs(5))).unwrap();
        assert!(!root.path().exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "run as the isolated fixture leader subprocess"]
    #[allow(clippy::zombie_processes)] // The owning subreaper verifies and reaps the descendant.
    fn exit_before_child() {
        use std::os::unix::process::CommandExt;
        let module = module_path!().split_once("::").unwrap().1;
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::wait_for_owner"), "--ignored"])
            .process_group(0)
            .spawn()
            .unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "run as the isolated fixture descendant subprocess"]
    fn wait_for_owner() {
        use std::{io::Read, os::unix::net::UnixStream};
        let socket = std::env::var_os(RELEASE_SOCKET).unwrap();
        let mut connection = UnixStream::connect(socket).unwrap();
        connection
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        assert_eq!(connection.read(&mut [0]).unwrap(), 0);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn detached_descendant_prevents_runtime_retirement_until_it_exits() {
        let module = module_path!().split_once("::").unwrap().1;
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("{module}::child_reaper_fixture"),
                "--ignored",
                "--nocapture",
            ])
            .status()
            .unwrap();
        assert!(status.success());
    }
}
