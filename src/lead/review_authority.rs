// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read the protected native controller status for this Stop. Offline case status and
//! tracker comments unattested by the controller cannot supply reviewer authority.

use std::collections::{BTreeMap, BTreeSet};
#[cfg(any(target_os = "linux", test))]
use std::io::BufRead;
use std::io::Read;
#[cfg(target_os = "linux")]
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{Event, evidence::Pull};
use crate::halt::{ReviewArtifact, ReviewProof, ReviewerOutcome, ReviewerTurnProof};
use crate::review::record::{self, Outcome};
use crate::{MarkerComment, PullRequestFact};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    launcher: PathBuf,
    aidlc: PathBuf,
    directory: PathBuf,
    case: String,
    binding_id: String,
    harness: Harness,
    required_review_methods: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg(any(target_os = "linux", test))]
struct Ready {
    schema: u8,
    socket: PathBuf,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Harness {
    Claude,
    Codex,
}

impl Harness {
    fn arg(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Projection {
    schema: u8,
    authority_kind: String,
    binding_id: String,
    binding: NativeBinding,
    case_revision: usize,
    hold: Option<String>,
    verification_receipts: Vec<Receipt>,
    observed_at_ms: i64,
    expires_at_ms: i64,
    placement_event_id: String,
    #[serde(skip)]
    required_review_methods: BTreeSet<String>,
}

#[derive(Deserialize)]
struct NativeBinding {
    target: CaseBinding,
    harness: Harness,
    lane: String,
    parent: Option<String>,
    identity: Identity,
    start_case_revision: usize,
}

#[derive(Deserialize)]
struct CaseBinding {
    case: String,
    ticket: String,
    role: String,
    controller_session: String,
    controller_generation: u16,
    plan_revision: String,
    assignment_generation: u16,
    candidate: String,
}

#[derive(Deserialize)]
struct Identity {
    native_session_id: String,
    agent_id: Option<String>,
    herdr_pane: String,
    registration_epoch: String,
}

#[derive(Deserialize)]
struct Receipt {
    role: String,
    seat: Seat,
    session_generation: u16,
    candidate: String,
    event_revision: usize,
    source: String,
    artifact: String,
    linear_review_readback: Option<LinearReadback>,
    reviewer_turn: Option<ReviewerTurn>,
    observed_at: i64,
    controller_decision: Decision,
    result: ResultKind,
}

#[derive(Deserialize, PartialEq, Eq)]
struct Seat {
    principal: String,
    session: String,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Decision {
    Accepted,
    Held,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ResultKind {
    Test {
        passed: bool,
    },
    Review {
        method: String,
        adapter_approved: bool,
        findings: Vec<String>,
    },
}

/// Tracker readback the controller verified independently of the workload's artifact.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinearReadback {
    schema: u8,
    kind: String,
    pr: String,
    ticket: String,
    review_comment: String,
    comments: Vec<MarkerComment>,
    #[serde(default)]
    prior_assignments: Vec<PriorAssignment>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PriorAssignment {
    case: String,
    plan_revision: String,
    assignment_generation: u16,
    controller_generation: u16,
    seat: Seat,
    candidate: String,
    from_ms: i64,
    until_ms: i64,
    comment_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewerTurn {
    schema: u8,
    outcome: crate::halt::ReviewerOutcome,
    review_comment: String,
    findings: BTreeSet<String>,
}

#[cfg(unix)]
fn configuration(path: &Path) -> Option<Configuration> {
    use rustix::fs::{Mode, OFlags, open};
    use std::os::unix::fs::MetadataExt;

    if !path.is_absolute() {
        return None;
    }
    let file = std::fs::File::from(
        open(
            path,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?,
    );
    let info = file.metadata().ok()?;
    if !info.is_file()
        || info.uid() != rustix::process::geteuid().as_raw()
        || info.mode() & 0o077 != 0
        || info.len() > 8192
    {
        return None;
    }
    let config: Configuration = serde_json::from_reader(file.take(8193)).ok()?;
    if !config.aidlc.is_absolute()
        || !config.launcher.is_absolute()
        || !config.directory.is_absolute()
        || config.required_review_methods.is_empty()
        || config.required_review_methods.len() > 32
        || config.required_review_methods.iter().any(|method| {
            method.is_empty() || method.len() > 128 || method.chars().any(char::is_whitespace)
        })
    {
        return None;
    }
    [&config.aidlc, &config.launcher]
        .iter()
        .all(|path| {
            path.metadata().is_ok_and(|file| {
                file.is_file()
                    && (file.uid() == 0 || file.uid() == info.uid())
                    && file.mode() & 0o022 == 0
                    && file.mode() & 0o111 != 0
            })
        })
        .then_some(config)
}

#[cfg(test)]
mod tests;

#[cfg(not(unix))]
fn configuration(_: &Path) -> Option<Configuration> {
    None
}

#[implements("FR-057-AC-18")]
pub(super) fn read(
    path: &Path,
    event: &Event,
    work: &relay_work_wire::Snapshot,
    raw_event: &[u8],
    stop_deadline: Instant,
) -> Option<Projection> {
    crate::review::lifecycle::ports::require_current_owner().ok()?;
    let config = configuration(path)?;
    let mut command = Command::new(&config.launcher);
    command
        .arg(&config.aidlc)
        .arg("session")
        .arg(&config.directory)
        .args([
            "process",
            &config.case,
            "status",
            "--native",
            &config.binding_id,
            config.harness.arg(),
            &event.session_id,
        ]);
    if let Some(agent) = &event.agent_id {
        command.arg(agent);
    }
    let mut projection = framed_readback(
        &mut command,
        &config.directory,
        raw_event,
        stop_deadline
            .checked_duration_since(Instant::now())?
            .min(Duration::from_millis(1250)),
    )?;
    if !projection.matches(&config, event, work, crate::work_scope::now_ms()) {
        return None;
    }
    projection.required_review_methods = config.required_review_methods;
    Some(projection)
}

#[implements("FR-057-AC-18")]
#[cfg(any(target_os = "linux", test))]
fn read_ready(frame: &[u8], directory: &Path) -> Option<()> {
    let ready: Ready = serde_json::from_slice(frame).ok()?;
    (ready.schema == 1 && ready.socket.parent() == Some(directory)).then_some(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(Clone, Copy)]
struct LauncherDeadline(u64);

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl LauncherDeadline {
    fn monotonic_ns() -> Option<u64> {
        let now = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
        u64::try_from(now.tv_sec)
            .ok()?
            .checked_mul(1_000_000_000)?
            .checked_add(u64::try_from(now.tv_nsec).ok()?)
    }

    fn after(timeout: Duration) -> Option<Self> {
        Some(Self(
            Self::monotonic_ns()?.checked_add(u64::try_from(timeout.as_nanos()).ok()?)?,
        ))
    }

    fn remaining(self) -> Option<Duration> {
        let left = self.0.checked_sub(Self::monotonic_ns()?)?;
        (left > 0).then(|| Duration::from_nanos(left))
    }

    fn from_worker() -> Option<Self> {
        if rustix::process::getpid() != rustix::process::getpgrp() {
            return None;
        }
        Some(Self(
            std::env::var(LAUNCHER_DEADLINE_ENV).ok()?.parse().ok()?,
        ))
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
const LAUNCHER_DEADLINE_ENV: &str = "IX_BOARD_HALT_DEADLINE_MONOTONIC_NS";

#[cfg(any(target_os = "linux", target_os = "macos"))]
struct Invocation(Child, bool);

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl Invocation {
    #[implements("FR-057-AC-18")]
    #[cfg(all(test, target_os = "linux"))]
    fn spawn(command: &mut Command, deadline: LauncherDeadline) -> Option<Self> {
        Self::start(
            command.stdin(Stdio::piped()).stderr(Stdio::null()),
            deadline,
            true,
        )
    }

    fn start(command: &mut Command, deadline: LauncherDeadline, own_group: bool) -> Option<Self> {
        use std::os::unix::process::CommandExt;

        deadline.remaining()?;
        if own_group {
            command.process_group(0);
        }
        command
            .env(LAUNCHER_DEADLINE_ENV, deadline.0.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .ok()
            .map(|child| Self(child, own_group))
    }

    fn exited(&self) -> rustix::io::Result<Option<rustix::process::WaitIdStatus>> {
        use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
        waitid(
            WaitId::Pid(Pid::from_child(&self.0)),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        )
    }

    #[cfg(target_os = "linux")]
    fn send_input(
        &mut self,
        raw_event: &[u8],
    ) -> Option<std::sync::mpsc::Receiver<std::io::Result<()>>> {
        let mut stdin = self.0.stdin.take()?;
        let input = raw_event.to_vec();
        let (written, input_status) = std::sync::mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let result = stdin.write_all(&input);
            drop(stdin);
            let _ = written.send(result);
        });
        Some(input_status)
    }

    #[cfg(target_os = "linux")]
    fn require_success(&self, deadline: LauncherDeadline) -> Option<()> {
        loop {
            deadline.remaining()?;
            if let Some(status) = self.exited().ok()? {
                return (status.exit_status() == Some(0)).then_some(());
            }
            std::thread::sleep(deadline.remaining()?.min(Duration::from_millis(5)));
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl Drop for Invocation {
    fn drop(&mut self) {
        use rustix::process::{Pid, Signal, kill_process_group};

        // Keep an owned group's leader waitable until its group is signalled.
        // Inherited groups belong to the outer supervisor, never to a launcher.
        if !self.1 || kill_process_group(Pid::from_child(&self.0), Signal::KILL).is_err() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn worker_deadline() -> Option<Instant> {
    let deadline = LauncherDeadline::from_worker()?;
    Instant::now().checked_add(deadline.remaining()?)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(super) fn worker_deadline() -> Option<Instant> {
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WorkerFailure {
    Deadline,
    Unavailable,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[implements("FR-057-AC-18")]
pub(super) fn supervise_worker(
    command: &mut Command,
    timeout: Duration,
) -> Result<serde_json::Value, WorkerFailure> {
    use WorkerFailure::{Deadline, Unavailable};

    let deadline = LauncherDeadline::after(timeout).ok_or(Unavailable)?;
    deadline.remaining().ok_or(Deadline)?;
    let mut worker = Invocation::start(
        command.stdin(Stdio::inherit()).stderr(Stdio::inherit()),
        deadline,
        true,
    )
    .ok_or(Unavailable)?;
    let stdout = worker.0.stdout.take().ok_or(Unavailable)?;
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.take(8193).read_to_end(&mut bytes);
        let _ = send.send(result.ok().filter(|size| *size <= 8192).map(|_| bytes));
    });
    let status = loop {
        deadline.remaining().ok_or(Deadline)?;
        if let Some(status) = worker.exited().map_err(|_| Unavailable)? {
            break status;
        }
        std::thread::sleep(
            deadline
                .remaining()
                .ok_or(Deadline)?
                .min(Duration::from_millis(5)),
        );
    };
    drop(worker);
    if status.exit_status() != Some(0) {
        return Err(Unavailable);
    }
    let bytes = receive
        .recv_timeout(deadline.remaining().ok_or(Deadline)?)
        .map_err(|error| match error {
            std::sync::mpsc::RecvTimeoutError::Timeout => Deadline,
            std::sync::mpsc::RecvTimeoutError::Disconnected => Unavailable,
        })?
        .ok_or(Unavailable)?;
    let answer: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| Unavailable)?;
    answer.is_object().then_some(answer).ok_or(Unavailable)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(super) fn supervise_worker(
    _: &mut Command,
    _: Duration,
) -> Result<serde_json::Value, WorkerFailure> {
    Err(WorkerFailure::Unavailable)
}

#[cfg(target_os = "linux")]
#[implements("FR-057-AC-18")]
fn framed_readback(
    command: &mut Command,
    directory: &Path,
    raw_event: &[u8],
    timeout: Duration,
) -> Option<Projection> {
    let deadline = LauncherDeadline::after(timeout)?;
    let mut invocation = Invocation::start(
        command.stdin(Stdio::piped()).stderr(Stdio::null()),
        deadline,
        false,
    )?;
    let input_status = invocation.send_input(raw_event)?;
    let stdout = invocation.0.stdout.take()?;
    let (send, receive) = std::sync::mpsc::sync_channel(3);
    std::thread::spawn(move || {
        let mut stdout = BufReader::new(stdout).take(256 * 1024 + 1);
        for _ in 0..2 {
            let Some(frame) = read_frame(&mut stdout) else {
                return;
            };
            if send.send(frame).is_err() {
                return;
            }
        }
        let mut extra = [0_u8; 1];
        if stdout.limit() > 0 && matches!(stdout.read(&mut extra), Ok(0)) {
            let _ = send.send(Vec::new());
        }
    });
    let next = || receive.recv_timeout(deadline.remaining()?).ok();
    read_ready(&next()?, directory)?;
    let projection = serde_json::from_slice(&next()?).ok()?;
    if !next()?.is_empty() {
        return None;
    }
    input_status
        .recv_timeout(deadline.remaining()?)
        .ok()?
        .ok()?;
    invocation.require_success(deadline)?;
    Some(projection)
}

#[cfg(target_os = "linux")]
#[implements("FR-057-AC-32")]
pub(super) fn hosted_callback(
    command: &mut Command,
    raw_event: &[u8],
    verify: impl FnOnce(&[u8]) -> Option<()>,
) -> Option<()> {
    let original = LauncherDeadline::from_worker()?;
    let cap = LauncherDeadline::after(super::hosted_stop::CALLBACK_TIMEOUT)?;
    let deadline = LauncherDeadline(original.0.min(cap.0));
    let bytes = read_callback(command, raw_event, deadline)?;
    verify(&bytes)?;
    deadline.remaining().map(|_| ())
}

#[cfg(target_os = "linux")]
fn read_callback(
    command: &mut Command,
    raw_event: &[u8],
    deadline: LauncherDeadline,
) -> Option<Vec<u8>> {
    const MAX_READBACK_BYTES: u64 = 8192;
    let mut invocation = Invocation::start(
        command.stdin(Stdio::piped()).stderr(Stdio::null()),
        deadline,
        false,
    )?;
    let input_status = invocation.send_input(raw_event)?;
    let stdout = invocation.0.stdout.take()?;
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.take(MAX_READBACK_BYTES + 1).read_to_end(&mut bytes);
        let bounded = result
            .ok()
            .filter(|size| *size as u64 <= MAX_READBACK_BYTES);
        let _ = send.send(bounded.map(|_| bytes));
    });
    let bytes = receive.recv_timeout(deadline.remaining()?).ok()??;
    input_status
        .recv_timeout(deadline.remaining()?)
        .ok()?
        .ok()?;
    invocation.require_success(deadline)?;
    Some(bytes)
}

#[cfg(not(target_os = "linux"))]
fn framed_readback(_: &mut Command, _: &Path, _: &[u8], _: Duration) -> Option<Projection> {
    None
}

#[cfg(any(target_os = "linux", test))]
fn read_frame(stream: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut frame = Vec::new();
    stream.read_until(b'\n', &mut frame).ok()?;
    (frame.pop() == Some(b'\n')).then_some(frame)
}

impl Projection {
    fn fresh(&self, now: i64) -> bool {
        (0..=10_000).contains(&now.saturating_sub(self.observed_at_ms))
            && self.observed_at_ms > 0
            && self.expires_at_ms > now
    }

    #[implements("FR-057-AC-18")]
    fn matches(
        &self,
        config: &Configuration,
        event: &Event,
        work: &relay_work_wire::Snapshot,
        now: i64,
    ) -> bool {
        let binding = &self.binding;
        self.schema == 1
            && self.authority_kind == "native_session"
            && self.binding_id == config.binding_id
            && binding.target.case == config.case
            && binding.harness == config.harness
            && binding.harness.arg() == work.binding.kind
            && binding.lane.eq_ignore_ascii_case(&work.binding.address)
            && binding.identity.native_session_id == work.binding.session
            && binding.identity.native_session_id == event.session_id
            && binding.identity.agent_id == event.agent_id
            && binding.parent.is_some() == event.agent_id.is_some()
            && binding.identity.herdr_pane == work.binding.pane
            && !binding.identity.registration_epoch.is_empty()
            && !self.placement_event_id.is_empty()
            && !binding.target.plan_revision.is_empty()
            && binding.target.assignment_generation > 0
            && binding.target.controller_generation > 0
            && self.case_revision >= binding.start_case_revision
            && self.fresh(now)
    }

    #[implements("FR-057-AC-18")]
    pub(super) fn completion(
        &self,
        role: &str,
        ticket: &str,
        pr: &PullRequestFact,
        pull: &Pull,
        since: i64,
        now: i64,
    ) -> Option<ReviewProof> {
        let target = &self.binding.target;
        if role != "code-lead"
            || !self.fresh(now)
            || self.hold.is_some()
            || target.role != "lead"
            || !target.ticket.eq_ignore_ascii_case(ticket)
            || target.candidate != pull.head
        {
            return None;
        }
        let mut tests = self
            .verification_receipts
            .iter()
            .filter(|r| r.role == "runner");
        let test = tests.next()?;
        if tests.next().is_some()
            || !self.current(test, since)
            || !matches!(test.controller_decision, Decision::Accepted)
            || !matches!(test.result, ResultKind::Test { passed: true })
            || test.artifact.is_empty()
            || test.seat.session == target.controller_session
        {
            return None;
        }
        let mut methods = BTreeSet::new();
        let mut revisions = BTreeSet::new();
        let mut artifacts = Vec::new();
        let mut seat = None;
        for review in self
            .verification_receipts
            .iter()
            .filter(|receipt| receipt.role == "reviewer")
        {
            let ResultKind::Review {
                method,
                adapter_approved: true,
                findings,
            } = &review.result
            else {
                return None;
            };
            let reviewer = (&review.seat.session, &review.seat.principal);
            if !self.current(review, since)
                || !matches!(review.controller_decision, Decision::Accepted)
                || !findings.is_empty()
                || !methods.insert(method.clone())
                || !revisions.insert(review.event_revision)
                || seat.is_some_and(|seat| seat != reviewer)
                || review.seat.session == target.controller_session
                || test.event_revision >= review.event_revision
                || test.seat.session == review.seat.session
            {
                return None;
            }
            seat = Some(reviewer);
            let authority = linear_review(
                review.linear_review_readback.as_ref()?,
                ReviewContext {
                    receipt: review,
                    method,
                    target,
                    since,
                    delivery: true,
                },
                pr,
            )?;
            artifacts.push(ReviewArtifact {
                event_revision: review.event_revision,
                method: method.clone(),
                review_comment: authority.review_comment,
                disposition_comments: authority.disposition_comments,
            });
        }
        (!artifacts.is_empty() && methods == self.required_review_methods).then(|| ReviewProof {
            case_revision: self.case_revision,
            head: pull.head.clone(),
            reviews: artifacts,
        })
    }

    fn current(&self, receipt: &Receipt, since: i64) -> bool {
        let target = &self.binding.target;
        receipt.candidate == target.candidate
            && receipt.session_generation == target.controller_generation
            && receipt.event_revision > 0
            && receipt.event_revision <= self.case_revision
            && receipt.observed_at.saturating_mul(1000) >= since
            && receipt.observed_at <= self.observed_at_ms.div_euclid(1000)
            && !receipt.seat.principal.is_empty()
            && !receipt.seat.session.is_empty()
            && !receipt.source.is_empty()
    }

    #[implements("FR-057-AC-18")]
    pub(super) fn reviewer_turns(
        &self,
        ticket: &str,
        pr: &PullRequestFact,
        pull: &Pull,
        since: i64,
        now: i64,
    ) -> Option<Vec<ReviewerTurnProof>> {
        let target = &self.binding.target;
        if !self.fresh(now)
            || target.role != "reviewer"
            || !target.ticket.eq_ignore_ascii_case(ticket)
            || target.candidate != pull.head
        {
            return None;
        }
        let mut methods = BTreeSet::new();
        let mut revisions = BTreeSet::new();
        let mut turns = Vec::new();
        let mut seat = None;
        for receipt in self
            .verification_receipts
            .iter()
            .filter(|record| record.role == "reviewer")
        {
            let ResultKind::Review { method, .. } = &receipt.result else {
                return None;
            };
            if !self.current(receipt, since)
                || receipt.seat.session != target.controller_session
                || seat.is_some_and(|other| other != &receipt.seat)
                || !methods.insert(method.clone())
                || !revisions.insert(receipt.event_revision)
            {
                return None;
            }
            seat = Some(&receipt.seat);
            let turn = receipt.reviewer_turn.as_ref()?;
            let authority = linear_review(
                receipt.linear_review_readback.as_ref()?,
                ReviewContext {
                    receipt,
                    method,
                    target,
                    since,
                    delivery: false,
                },
                pr,
            )?;
            if turn.schema != 1
                || turn.review_comment != authority.review_comment
                || turn.findings != authority.findings
                || (turn.outcome == ReviewerOutcome::RecordClean) != turn.findings.is_empty()
            {
                return None;
            }
            turns.push(ReviewerTurnProof {
                event_revision: receipt.event_revision,
                method: method.clone(),
                outcome: turn.outcome,
                review_comment: turn.review_comment.clone(),
                findings: turn.findings.clone(),
            });
        }
        (!turns.is_empty() && methods == self.required_review_methods).then_some(turns)
    }
}

struct ReviewContext<'a> {
    receipt: &'a Receipt,
    method: &'a str,
    target: &'a CaseBinding,
    since: i64,
    delivery: bool,
}

struct ReadbackProof {
    review_comment: String,
    disposition_comments: Vec<String>,
    findings: BTreeSet<String>,
}

#[implements("FR-057-AC-18")]
fn linear_review(
    input: &LinearReadback,
    context: ReviewContext<'_>,
    pr: &PullRequestFact,
) -> Option<ReadbackProof> {
    let repo = pr
        .url
        .strip_prefix("https://github.com/")?
        .strip_suffix(&format!("/pull/{}", pr.number))?;
    let mut comment_ids = BTreeSet::new();
    if !matches!(input.schema, 1 | 2)
        || (input.schema == 1 && !input.prior_assignments.is_empty())
        || (input.schema == 2 && (!context.delivery || input.prior_assignments.is_empty()))
        || input.kind != "linear_exact_head_review"
        || input.pr != pr.url
        || !input.ticket.eq_ignore_ascii_case(&context.target.ticket)
        || input.comments.len() > 100
        || input.comments.iter().any(|comment| {
            !comment
                .id
                .as_deref()
                .is_some_and(|id| !id.is_empty() && id.len() <= 128 && comment_ids.insert(id))
        })
    {
        return None;
    }
    let records = record::read(&input.comments);
    let [review] = records.reviews.as_slice() else {
        return None;
    };
    if !records.invalid.is_empty()
        || !records.lost.is_empty()
        || !records.lead.is_empty()
        || review.stamp.comment_id != input.review_comment
        || review.repo != repo
        || review.method != context.method
        || review.pr != format!("{}#{}", pr.repo, pr.number)
        || record::check_review(&review.data).is_err()
    {
        return None;
    }
    let mut rounds = record::bound(&records, review);
    if rounds.len() != records.dispositions.len() || 1 + rounds.len() != input.comments.len() {
        return None;
    }
    rounds.sort_by_key(|round| round.round);
    let mut history = History::new(input, &context)?;
    if !history.observed(&review.head, &review.stamp) {
        return None;
    }
    let mut seen = review
        .data
        .findings
        .iter()
        .map(|finding| finding.fnd.as_str())
        .collect::<BTreeSet<_>>();
    let mut previous = review.stamp.at_ms;
    let mut ids = Vec::new();
    for (index, round) in rounds.iter().enumerate() {
        if round.round != u64::try_from(index).ok()?.checked_add(1)?
            || round.stamp.at_ms < previous
            || !history.observed(&round.head, &round.stamp)
            || record::check_dispositions(&round.data).is_err()
            || round
                .data
                .dispositions
                .iter()
                .any(|row| !seen.contains(row.fnd.as_str()))
            || round
                .data
                .new_findings
                .iter()
                .any(|finding| !seen.insert(finding.fnd.as_str()))
        {
            return None;
        }
        previous = round.stamp.at_ms;
        ids.push(round.stamp.comment_id.clone());
    }
    if !history.unused.is_empty()
        || (input.schema == 2
            && !rounds
                .last()
                .is_some_and(|round| round.head == context.target.candidate))
        || (context.delivery
            && (rounds.last().is_some_and(|round| !round.mergeable)
                || record::latest_outcomes(review, &rounds, None)
                    .values()
                    .any(|outcome| matches!(outcome, None | Some(Outcome::StillOpen)))))
    {
        return None;
    }
    Some(ReadbackProof {
        review_comment: input.review_comment.clone(),
        disposition_comments: ids,
        findings: review
            .data
            .findings
            .iter()
            .map(|finding| finding.fnd.clone())
            .collect(),
    })
}

struct History<'a> {
    unused: BTreeMap<&'a str, &'a PriorAssignment>,
    candidate: &'a str,
    since: i64,
    observed_at_ms: i64,
}

impl<'a> History<'a> {
    fn new(input: &'a LinearReadback, context: &ReviewContext<'a>) -> Option<Self> {
        let mut unused = BTreeMap::new();
        let mut generations = BTreeSet::new();
        for assignment in &input.prior_assignments {
            if assignment.case.is_empty()
                || assignment.plan_revision.is_empty()
                || !(1..context.target.assignment_generation)
                    .contains(&assignment.assignment_generation)
                || !generations.insert(assignment.assignment_generation)
                || assignment.controller_generation != context.receipt.session_generation
                || assignment.seat != context.receipt.seat
                || !record::is_full_hash(&assignment.candidate)
                || assignment.candidate == context.target.candidate
                || assignment.from_ms <= 0
                || assignment.from_ms >= assignment.until_ms
                || assignment.until_ms > context.since
                || assignment.comment_ids.is_empty()
            {
                return None;
            }
            for id in &assignment.comment_ids {
                if unused.insert(id.as_str(), assignment).is_some() {
                    return None;
                }
            }
        }
        Some(Self {
            unused,
            candidate: &context.target.candidate,
            since: context.since,
            observed_at_ms: context.receipt.observed_at.checked_mul(1000)?,
        })
    }

    fn observed(&mut self, head: &str, stamp: &record::Stamp) -> bool {
        if stamp.at_ms > self.observed_at_ms {
            return false;
        }
        if head == self.candidate {
            return stamp.at_ms >= self.since;
        }
        self.unused
            .remove(stamp.comment_id.as_str())
            .is_some_and(|old| {
                old.candidate == head && (old.from_ms..old.until_ms).contains(&stamp.at_ms)
            })
    }
}
