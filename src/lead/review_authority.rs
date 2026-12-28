// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read the protected native controller status for this Stop. Offline case status and
//! tracker comments unattested by the controller cannot supply reviewer authority.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{Event, evidence::Pull};
use crate::halt::{ReviewArtifact, ReviewProof};
use crate::review::record::{self, Outcome};
use crate::{MarkerComment, PullRequestFact};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    aidlc: PathBuf,
    directory: PathBuf,
    case: String,
    binding_id: String,
    harness: Harness,
    required_review_methods: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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
    observed_at: i64,
    controller_decision: Decision,
    result: ResultKind,
}

#[derive(Deserialize)]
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
}

#[cfg(unix)]
fn configuration(path: &Path) -> Option<Configuration> {
    use rustix::fs::{Mode, OFlags, open};
    use std::io::Read;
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
        || !config.directory.is_absolute()
        || config.required_review_methods.is_empty()
        || config.required_review_methods.len() > 32
        || config.required_review_methods.iter().any(|method| {
            method.is_empty() || method.len() > 128 || method.chars().any(char::is_whitespace)
        })
    {
        return None;
    }
    let executable = config.aidlc.metadata().ok()?;
    (executable.is_file()
        && (executable.uid() == 0 || executable.uid() == info.uid())
        && executable.mode() & 0o022 == 0)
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
) -> Option<Projection> {
    let config = configuration(path)?;
    let mut command = Command::new(&config.aidlc);
    command.arg("session").arg(&config.directory).args([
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
    let output = crate::agents::run_with_output_limit(
        &mut command,
        None,
        Duration::from_millis(1250),
        256 * 1024,
    )
    .ok()?;
    let mut projection = decode_readback(&output, &config.directory)?;
    if !projection.matches(&config, event, work, crate::work_scope::now_ms()) {
        return None;
    }
    projection.required_review_methods = config.required_review_methods;
    Some(projection)
}

#[implements("FR-057-AC-18")]
fn decode_readback(output: &str, directory: &Path) -> Option<Projection> {
    let mut frames = output.lines();
    let ready: Ready = serde_json::from_str(frames.next()?).ok()?;
    if ready.schema != 1 || ready.socket.parent() != Some(directory) {
        return None;
    }
    let projection = serde_json::from_str(frames.next()?).ok()?;
    frames.next().is_none().then_some(projection)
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
        let native_role = match role {
            "reviewer" => "reviewer",
            "code-lead" => "lead",
            _ => return None,
        };
        if !self.fresh(now)
            || self.hold.is_some()
            || target.role != native_role
            || !target.ticket.eq_ignore_ascii_case(ticket)
            || target.candidate != pull.head
        {
            return None;
        }
        let current = |receipt: &Receipt| {
            receipt.candidate == pull.head
                && receipt.session_generation == target.controller_generation
                && receipt.event_revision > 0
                && receipt.event_revision <= self.case_revision
                && receipt.observed_at.saturating_mul(1000) >= since
                && receipt.observed_at <= self.observed_at_ms.div_euclid(1000)
                && !receipt.seat.principal.is_empty()
                && !receipt.seat.session.is_empty()
                && !receipt.source.is_empty()
                && matches!(receipt.controller_decision, Decision::Accepted)
        };
        let test = if role == "code-lead" {
            let mut tests = self
                .verification_receipts
                .iter()
                .filter(|r| r.role == "runner");
            let test = tests.next()?;
            if tests.next().is_some()
                || !current(test)
                || !matches!(test.result, ResultKind::Test { passed: true })
                || test.artifact.is_empty()
                || test.seat.session == target.controller_session
            {
                return None;
            }
            Some(test)
        } else {
            None
        };
        let mut methods = BTreeSet::new();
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
            if !current(review)
                || !findings.is_empty()
                || !methods.insert(method.clone())
                || seat.is_some_and(|seat| seat != reviewer)
                || (review.seat.session == target.controller_session) != (role == "reviewer")
                || test.is_some_and(|test| {
                    test.event_revision >= review.event_revision
                        || test.seat.session == review.seat.session
                })
            {
                return None;
            }
            seat = Some(reviewer);
            let (review_comment, disposition_comments) = linear_review(
                review.linear_review_readback.as_ref()?,
                method,
                ticket,
                pr,
                &pull.head,
                since,
                review.observed_at,
            )?;
            artifacts.push(ReviewArtifact {
                event_revision: review.event_revision,
                method: method.clone(),
                review_comment,
                disposition_comments,
            });
        }
        (!artifacts.is_empty() && methods == self.required_review_methods).then(|| ReviewProof {
            case_revision: self.case_revision,
            head: pull.head.clone(),
            reviews: artifacts,
        })
    }
}

#[implements("FR-057-AC-18")]
fn linear_review(
    input: &LinearReadback,
    method: &str,
    ticket: &str,
    pr: &PullRequestFact,
    head: &str,
    since: i64,
    reviewed_at: i64,
) -> Option<(String, Vec<String>)> {
    let repo = pr
        .url
        .strip_prefix("https://github.com/")?
        .strip_suffix(&format!("/pull/{}", pr.number))?;
    let mut comment_ids = BTreeSet::new();
    if input.schema != 1
        || input.kind != "linear_exact_head_review"
        || input.pr != pr.url
        || !input.ticket.eq_ignore_ascii_case(ticket)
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
        || review.method != method
        || review.pr != format!("{}#{}", pr.repo, pr.number)
        || review.head != head
        || !(since..=reviewed_at.saturating_mul(1000).saturating_add(999))
            .contains(&review.stamp.at_ms)
        || record::check_review(&review.data).is_err()
    {
        return None;
    }
    let mut rounds = record::bound(&records, review);
    if rounds.len() != records.dispositions.len() || 1 + rounds.len() != input.comments.len() {
        return None;
    }
    rounds.sort_by_key(|round| round.round);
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
            || round.head != head
            || round.stamp.at_ms < previous
            || round.stamp.at_ms.div_euclid(1000) > reviewed_at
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
    if rounds.last().is_some_and(|round| !round.mergeable)
        || record::latest_outcomes(review, &rounds, None)
            .values()
            .any(|outcome| matches!(outcome, None | Some(Outcome::StillOpen)))
    {
        return None;
    }
    Some((input.review_comment.clone(), ids))
}
