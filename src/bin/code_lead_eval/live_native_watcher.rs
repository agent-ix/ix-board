// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Keep the native observer's Board watcher tied to the disposable evaluator.

use std::{
    fs::File,
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::{
        net::{UnixListener, UnixStream},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const START: u8 = 1;
const REAPED: u8 = 2;
const STARTED: u8 = 3;
const START_DECLARED: u8 = 4;
const SETUP_FAILED: u8 = 5;
const POLL: Duration = Duration::from_millis(50);
const CLEANUP_BOUND: Duration = Duration::from_secs(5);

pub(super) struct NativeWatcher {
    scratch: Option<tempfile::TempDir>,
    socket: PathBuf,
    listener: Option<UnixListener>,
    control: Option<UnixStream>,
    failed_stop: bool,
}

impl NativeWatcher {
    #[cfg(test)]
    pub(super) fn prepare() -> Result<Self, String> {
        let scratch = tempfile::Builder::new()
            .prefix("ix-board-wait-")
            .tempdir()
            .map_err(|error| format!("create private native wait scratch: {error}"))?;
        Self::bind(scratch)
    }

    pub(super) fn bind_socket(socket: PathBuf) -> Result<Self, String> {
        let listener = UnixListener::bind(&socket)
            .and_then(|listener| {
                listener.set_nonblocking(true)?;
                Ok(listener)
            })
            .map_err(|error| format!("bind private native watcher control: {error}"))?;
        Ok(Self {
            scratch: None,
            socket,
            listener: Some(listener),
            control: None,
            failed_stop: false,
        })
    }

    #[cfg(test)]
    fn bind(scratch: tempfile::TempDir) -> Result<Self, String> {
        match Self::bind_socket(scratch.path().join("watch.sock")) {
            Ok(mut watcher) => {
                watcher.scratch = Some(scratch);
                Ok(watcher)
            }
            Err(error) => Err(match close_scratch(scratch) {
                Ok(()) => error,
                Err(cleanup) => format!("{error}. {cleanup}"),
            }),
        }
    }

    #[cfg(test)]
    pub(super) fn scratch(&self) -> &Path {
        self.scratch
            .as_ref()
            .expect("watcher scratch is open")
            .path()
    }

    pub(super) fn socket(&self) -> &Path {
        &self.socket
    }

    pub(super) fn authorize(&mut self, timeout: Duration) -> Result<(), String> {
        self.authorize_start(timeout, START, CLEANUP_BOUND)
    }

    pub(super) fn authorize_declared(&mut self, timeout: Duration) -> Result<(), String> {
        self.authorize_start(timeout, START_DECLARED, Duration::from_secs(150))
    }

    fn authorize_start(
        &mut self,
        timeout: Duration,
        start: u8,
        ready: Duration,
    ) -> Result<(), String> {
        // Only an accepted connection receives permission to start. Dropping the
        // listener fences simultaneous and late starts before they can spawn Board.
        let listener = self
            .listener
            .take()
            .ok_or("native watcher launch was already used")?;
        let deadline = Instant::now() + timeout;
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    stream
                        .set_read_timeout(Some(ready))
                        .map_err(|error| error.to_string())?;
                    stream
                        .set_write_timeout(Some(CLEANUP_BOUND))
                        .map_err(|error| error.to_string())?;
                    self.control = Some(stream);
                    let control = self.control.as_mut().expect("assigned control");
                    control
                        .write_all(&[start])
                        .map_err(|error| format!("authorize private native watcher: {error}"))?;
                    let mut response = [0];
                    let read = control.read_exact(&mut response);
                    control
                        .set_read_timeout(Some(CLEANUP_BOUND))
                        .map_err(|error| error.to_string())?;
                    read.map_err(|error| {
                        format!("wait for private native watcher startup: {error}")
                    })?;
                    if response == [SETUP_FAILED] {
                        self.control.take();
                        return Err(
                            "private native watcher setup refused before starting steady providers"
                                .into(),
                        );
                    }
                    return (response == [STARTED]).then_some(()).ok_or_else(|| {
                        "private native watcher returned an invalid startup receipt".into()
                    });
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(POLL);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Err(
                        "the native observer did not connect to its private watcher control".into(),
                    );
                }
                Err(error) => return Err(format!("accept private native watcher: {error}")),
            }
        }
    }

    pub(super) fn stop(&mut self) -> Result<(), String> {
        let result = self.stop_once();
        self.failed_stop |= result.is_err();
        result
    }

    fn stop_once(&mut self) -> Result<(), String> {
        self.listener.take();
        let Some(mut control) = self.control.take() else {
            return Ok(());
        };
        control
            .shutdown(Shutdown::Write)
            .map_err(|error| format!("close private native watcher control: {error}"))?;
        let mut response = [0];
        control.read_exact(&mut response).map_err(|error| {
            format!("wait for the private native watcher to be reaped: {error}")
        })?;
        if response != [REAPED] {
            return Err("private native watcher returned an invalid cleanup receipt".into());
        }
        Ok(())
    }

    pub(super) fn close(mut self) -> Result<(), String> {
        let previously_unverified = self.failed_stop;
        let stopped = self.stop();
        let previous = if previously_unverified {
            Err("native watcher did not verify its prior stop".into())
        } else {
            Ok(())
        };
        let removed = self.scratch.take().map_or(Ok(()), close_scratch);
        super::require_fixture_proof([stopped, previous, removed])
    }
}

impl Drop for NativeWatcher {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn close_scratch(scratch: tempfile::TempDir) -> Result<(), String> {
    let path = scratch.path().display().to_string();
    scratch
        .close()
        .map_err(|error| format!("remove private native wait scratch {path}: {error}"))
}

pub(crate) fn run(
    socket: &Path,
    board: &Path,
    program: &str,
    lane: &str,
    log: &Path,
) -> Result<(), String> {
    if !board.is_absolute()
        || !program.starts_with("AIDLC_SW1500_")
        || !super::lane_parts(lane)?[1].starts_with("swm1500-")
    {
        return Err("native watcher requires its absolute Board and private fixture scope".into());
    }
    let (mut control, declared) = authorized_start(socket)?;
    let root = log
        .parent()
        .ok_or("native watcher has no exact run directory")?;
    let mut setup = if declared {
        let mut bootstrap_reaped = true;
        match super::declared_wait::capture_result(root, || {
            super::declared_wait::Enrollment::establish(
                root,
                board,
                program,
                lane,
                &mut control,
                &mut bootstrap_reaped,
            )
        }) {
            Ok(setup) => Some(setup),
            Err(error) => {
                if bootstrap_reaped {
                    let _ = control.write_all(&[SETUP_FAILED]);
                }
                return Err(error);
            }
        }
    } else {
        None
    };
    let mut command = board_recovery(board, program, lane, false);
    let stdout = File::create_new(log)
        .map_err(|error| format!("create private native Board watcher log: {error}"))?;
    let stderr = stdout.try_clone().map_err(|error| error.to_string())?;
    command.stdout(stdout).stderr(stderr);
    let run = || {
        let scoped = setup
            .as_ref()
            .map(|setup| setup.scoped_watcher())
            .transpose()?;
        run_owned_with(command, scoped, control, || match &mut setup {
            Some(setup) => setup.observe(),
            None => Ok(()),
        })
    };
    if declared {
        super::declared_wait::capture_result(root, run)
    } else {
        run()
    }
}

pub(super) fn board_recovery(board: &Path, program: &str, lane: &str, replenish: bool) -> Command {
    let mut command = Command::new(board);
    command
        .args([
            "lead",
            "recover",
            "--program",
            program,
            "--lane",
            lane,
            "--watch",
            "--enforce",
            "--codex-wake",
            "--json",
        ])
        .stdin(Stdio::null());
    if replenish {
        command.arg("--replenish");
    }
    command
}

#[cfg(target_os = "linux")]
pub(super) fn enroll_with_owned_watcher<T>(
    command: Command,
    control: &mut UnixStream,
    reaped: &mut bool,
    mut read_append: impl FnMut() -> Result<Option<T>, String>,
    record_reaped: impl FnOnce(u32) -> Result<(), String>,
) -> Result<T, String> {
    use rustix::process::{Pid, child_subreaper, set_child_subreaper};

    // At this point this helper has not started either steady watcher. Take
    // ownership of bootstrap grandchildren until the bootstrap tree is gone.
    let subreaper =
        child_subreaper().map_err(|error| format!("inspect enrollment subreaper: {error}"))?;
    set_child_subreaper(Some(Pid::INIT))
        .map_err(|error| format!("own enrollment descendants: {error}"))?;
    let outcome = (|| {
        let mut child = spawn_owned(command)?;
        *reaped = false;
        let pid = child.id();
        let append = await_append(&child, control, &mut read_append);
        let cleanup =
            super::require_fixture_proof([retire_owned(&mut child), reap_enrollment_descendants()]);
        *reaped = cleanup.is_ok();
        match (append, cleanup.and_then(|()| record_reaped(pid))) {
            (result, Ok(())) => result,
            (Ok(_), Err(error)) => Err(error),
            (Err(error), Err(cleanup)) => Err(format!("{error}. {cleanup}")),
        }
    })();
    let restored = set_child_subreaper(subreaper)
        .map_err(|error| format!("restore enrollment subreaper: {error}"));
    match (outcome, restored) {
        (result, Ok(())) => result,
        (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(restore)) => Err(format!("{error}. {restore}")),
    }
}

#[cfg(target_os = "linux")]
fn await_append<T>(
    child: &Child,
    control: &mut UnixStream,
    read_append: impl FnMut() -> Result<Option<T>, String>,
) -> Result<T, String> {
    let mut read_append = read_append;
    let deadline = Instant::now() + Duration::from_secs(80);
    loop {
        if let Some(exit) =
            exited(child).map_err(|error| format!("inspect enrollment watcher: {error}"))?
        {
            return Err(format!(
                "enrollment watcher exited before the exact append ({exit:?})"
            ));
        }
        if let Some(frame) = read_append()? {
            return Ok(frame);
        }
        if Instant::now() >= deadline {
            return Err("native enrollment watcher did not append the exact approved ticket within 80 seconds".into());
        }
        let mut signal = [0];
        match control.read(&mut signal) {
            Ok(_) => return Err("private evaluator ended enrollment authorization".into()),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(format!("private enrollment control lost: {error}")),
        }
    }
}

#[cfg(target_os = "linux")]
fn reap_enrollment_descendants() -> Result<(), String> {
    use rustix::{
        io::Errno,
        process::{WaitOptions, wait},
    };
    let deadline = Instant::now() + CLEANUP_BOUND;
    loop {
        match wait(WaitOptions::NOHANG) {
            Err(Errno::CHILD) => return Ok(()),
            Ok(_) | Err(Errno::INTR) if Instant::now() >= deadline => {
                return Err(
                    "private enrollment descendants did not exit within cleanup bound".into(),
                );
            }
            Ok(Some(_)) | Err(Errno::INTR) => {}
            Ok(None) => thread::sleep(POLL),
            Err(error) => {
                return Err(format!(
                    "verify private enrollment descendant exit: {error}"
                ));
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub(super) fn enroll_with_owned_watcher<T>(
    _: Command,
    _: &mut UnixStream,
    _: &mut bool,
    _: impl FnMut() -> Result<Option<T>, String>,
    _: impl FnOnce(u32) -> Result<(), String>,
) -> Result<T, String> {
    Err("native enrollment requires Linux process ownership verification".into())
}

#[cfg(test)]
fn await_authorization(socket: &Path) -> Result<UnixStream, String> {
    authorized_start(socket).map(|(control, _)| control)
}

fn authorized_start(socket: &Path) -> Result<(UnixStream, bool), String> {
    let mut control = UnixStream::connect(socket)
        .map_err(|error| format!("connect to private evaluator watcher control: {error}"))?;
    control
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|error| error.to_string())?;
    let mut start = [0];
    control
        .read_exact(&mut start)
        .map_err(|error| format!("read native watcher authorization: {error}"))?;
    if !matches!(start[0], START | START_DECLARED) {
        return Err("the private evaluator did not authorize this watcher".into());
    }
    control
        .set_read_timeout(Some(POLL))
        .map_err(|error| error.to_string())?;
    control
        .set_write_timeout(Some(CLEANUP_BOUND))
        .map_err(|error| error.to_string())?;
    Ok((control, start[0] == START_DECLARED))
}

#[cfg(test)]
fn run_owned(command: Command, control: UnixStream) -> Result<(), String> {
    run_owned_with(command, None, control, || Ok(()))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn spawn_owned(mut command: Command) -> Result<Child, String> {
    command.process_group(0);
    #[cfg(target_os = "linux")]
    {
        let supervisor = rustix::process::getpid();
        // SAFETY: both calls here are direct process syscalls, with no allocation.
        unsafe {
            command.pre_exec(move || {
                rustix::process::set_parent_process_death_signal(Some(
                    rustix::process::Signal::KILL,
                ))?;
                if rustix::process::getppid() != Some(supervisor) {
                    return Err(io::Error::from(rustix::io::Errno::SRCH));
                }
                Ok(())
            });
        }
    }
    command
        .spawn()
        .map_err(|error| format!("start owned native watcher: {error}"))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn run_owned_with(
    command: Command,
    scoped: Option<Command>,
    mut control: UnixStream,
    mut observe: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let mut child = spawn_owned(command)?;
    let mut scoped = match scoped.map(spawn_owned).transpose() {
        Ok(scoped) => scoped,
        Err(error) => {
            return super::require_fixture_proof([Err(error), retire_owned(&mut child)]);
        }
    };
    let mut signal = [0];
    let result = if let Err(error) = control.write_all(&[STARTED]) {
        Err(format!(
            "private evaluator did not receive watcher startup: {error}"
        ))
    } else {
        loop {
            match control.read(&mut signal) {
                Ok(0) => break Ok(()),
                Ok(_) => break Err("unexpected request on private watcher control".into()),
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => break Err(format!("private native watcher control lost: {error}")),
            }
            match exited(&child) {
                Ok(Some(exit)) => {
                    break Err(format!(
                        "native Board watcher exited before teardown ({exit:?})"
                    ));
                }
                Ok(None) | Err(rustix::io::Errno::INTR) => {}
                Err(error) => break Err(format!("inspect private Board watcher: {error}")),
            }
            if let Some(scoped) = &scoped {
                match exited(scoped) {
                    Ok(Some(exit)) => {
                        break Err(format!(
                            "native scoped Relay watcher exited before teardown ({exit:?})"
                        ));
                    }
                    Ok(None) | Err(rustix::io::Errno::INTR) => {}
                    Err(error) => {
                        break Err(format!("inspect private scoped Relay watcher: {error}"));
                    }
                }
            }
            if let Err(error) = observe() {
                break Err(error);
            }
        }
    };
    let cleanup = super::require_fixture_proof([
        retire_owned(&mut child),
        scoped.as_mut().map_or(Ok(()), retire_owned),
    ])
    .and_then(|()| {
        control
            .write_all(&[REAPED])
            .map_err(|error| error.to_string())
    });
    super::require_fixture_proof([result, cleanup])
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn retire_owned(child: &mut Child) -> Result<(), String> {
    // Confirm the leader is still ours even when it exited or inspection failed.
    // The non-reaping wait keeps its PID reserved until we signal the group.
    if let Err(error) = exited(child) {
        return Err(format!(
            "verify ownership of the private native watcher: {error}"
        ));
    }
    let group_cleanup = match rustix::process::kill_process_group(
        rustix::process::Pid::from_child(child),
        rustix::process::Signal::KILL,
    ) {
        Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
        Err(error) => Err(format!("stop the owned native watcher group: {error}")),
    };
    let _ = child.kill();
    let deadline = Instant::now() + CLEANUP_BOUND;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return group_cleanup,
            Ok(None) => {}
            Err(error) => {
                return Err(format!("reap the private native watcher: {error}"));
            }
        }
        if Instant::now() >= deadline {
            return Err("owned native watcher exceeded its cleanup bound".into());
        }
        thread::sleep(POLL);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn exited(child: &Child) -> rustix::io::Result<Option<rustix::process::WaitIdStatus>> {
    use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
    let deadline = Instant::now() + POLL;
    loop {
        match waitid(
            WaitId::Pid(Pid::from_child(child)),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Err(rustix::io::Errno::INTR) if Instant::now() < deadline => continue,
            result => return result,
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn run_owned_with(
    _: Command,
    _: Option<Command>,
    _: UnixStream,
    _: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    Err("native watcher supervision requires non-reaping process inspection".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrollment_uses_exact_codex_recovery_and_only_bootstrap_replenishes() {
        let program = "AIDLC_SW1500_TEST";
        let lane = "titan:swm1500-test:lead";
        let board = Path::new("/approved/ix-board");
        let steady = board_recovery(board, program, lane, false);
        let bootstrap = board_recovery(board, program, lane, true);
        let common = [
            "lead",
            "recover",
            "--program",
            program,
            "--lane",
            lane,
            "--watch",
            "--enforce",
            "--codex-wake",
            "--json",
        ];
        assert!(steady.get_args().eq(common));
        assert!(
            bootstrap
                .get_args()
                .eq(common.into_iter().chain(["--replenish"]))
        );
    }

    fn fixture(exit: Result<(), &'static str>, explicit: bool) {
        let evidence = tempfile::tempdir().unwrap();
        let durable = evidence.path().join("watcher.jsonl");
        std::fs::write(&durable, "retained watcher sample\n").unwrap();
        let mut watcher = NativeWatcher::prepare().unwrap();
        let scratch = watcher.scratch().to_owned();
        std::fs::create_dir(scratch.join("native-lead-inputs.fixture")).unwrap();
        let socket = watcher.socket().to_owned();
        let supervisor = thread::spawn(move || {
            let control = await_authorization(&socket).unwrap();
            let mut command = Command::new("/bin/sleep");
            command.arg("60");
            run_owned(command, control)
        });
        let start = Instant::now();
        let run = (move || {
            watcher.authorize(Duration::from_secs(5)).unwrap();
            assert!(scratch_exists(&watcher));
            if explicit {
                watcher.close().unwrap();
            }
            exit
        })();

        assert_eq!(run, exit);
        assert_eq!(supervisor.join().unwrap(), Ok(()));
        assert!(start.elapsed() < Duration::from_secs(12));
        assert!(!scratch.exists());
        assert_eq!(
            std::fs::read_to_string(durable).unwrap(),
            "retained watcher sample\n"
        );
    }

    fn scratch_exists(watcher: &NativeWatcher) -> bool {
        watcher
            .scratch()
            .join("native-lead-inputs.fixture")
            .is_dir()
    }

    #[test]
    fn successful_fixture_reaps_native_watcher_then_removes_scratch() {
        fixture(Ok(()), true);
    }

    #[test]
    fn failed_fixture_drop_reaps_native_watcher_then_removes_scratch() {
        fixture(Err("fixture failed"), false);
    }

    #[test]
    fn failed_watcher_bind_removes_private_scratch() {
        let scratch = tempfile::tempdir().unwrap();
        let path = scratch.path().to_owned();
        std::fs::write(path.join("watch.sock"), b"already occupied").unwrap();

        let result = NativeWatcher::bind(scratch);

        assert!(matches!(result, Err(error) if error.contains("bind private native watcher")));
        assert!(!path.exists());
    }

    #[test]
    fn explicit_scratch_close_reports_removal_failure_with_any_fixture_result() {
        let parent = tempfile::tempdir().unwrap();
        for primary in [Ok(()), Err("fixture failed".to_owned())] {
            let watcher =
                NativeWatcher::bind(tempfile::tempdir_in(parent.path()).unwrap()).unwrap();
            let path = watcher.scratch().to_owned();
            let backup = tempfile::tempdir_in(parent.path()).unwrap();
            std::fs::rename(&path, backup.path().join("owned-scratch")).unwrap();
            std::fs::write(&path, b"not a directory").unwrap();

            let cleanup = watcher.close();
            let error =
                super::super::require_fixture_proof([primary.clone(), cleanup]).unwrap_err();

            assert!(
                error.contains("remove private native wait scratch"),
                "{error}"
            );
            if let Err(primary) = primary {
                assert!(error.starts_with(&primary), "{error}");
            }
        }
    }

    #[cfg(target_os = "linux")]
    const DESCENDANT_RECORD: &str = "IX_BOARD_TEST_NATIVE_WATCHER_DESCENDANT_RECORD";

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "run as the leader subprocess by the early-exit regression"]
    #[allow(clippy::zombie_processes)] // The test supervisor must kill the inherited process group.
    fn early_watcher_leader_fixture() {
        let Some(record) = std::env::var_os(DESCENDANT_RECORD) else {
            return;
        };
        let descendant = Command::new("/bin/sleep").arg("10").spawn().unwrap();
        std::fs::write(record, descendant.id().to_string()).unwrap();
        // Return so the leader exits without waiting for its descendant.
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn early_watcher_leader_exit_stops_its_live_descendant() {
        let mut watcher = NativeWatcher::prepare().unwrap();
        let scratch = watcher.scratch().to_owned();
        let record = scratch.join("descendant");
        let socket = watcher.socket().to_owned();
        let observer = record.clone();
        let supervisor = thread::spawn(move || {
            let control = await_authorization(&socket).unwrap();
            let module = module_path!().split_once("::").unwrap().1;
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    &format!("{module}::early_watcher_leader_fixture"),
                    "--nocapture",
                    "--ignored",
                ])
                .env(DESCENDANT_RECORD, observer)
                .stdout(Stdio::null());
            run_owned(command, control)
        });
        watcher.authorize(Duration::from_secs(5)).unwrap();
        let error = supervisor.join().unwrap().unwrap_err();
        assert!(
            error.contains("native Board watcher exited before teardown"),
            "{error}"
        );
        let pid = std::fs::read_to_string(record)
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let process = PathBuf::from("/proc").join(pid.to_string()).join("stat");
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match std::fs::read_to_string(&process) {
                Ok(stat)
                    if stat
                        .rsplit_once(") ")
                        .is_some_and(|(_, fields)| fields.starts_with("Z ")) =>
                {
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) => panic!("inspect fixture descendant {pid}: {error}"),
                _ if Instant::now() < deadline => thread::sleep(POLL),
                _ => panic!("watcher left fixture descendant {pid} alive"),
            }
        }
        watcher.stop().unwrap();
        drop(watcher);
        assert!(!scratch.exists());
    }
}
