// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence input to the existing coordinator and delivery Stop decisions.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::lead::{
    attempt::{self, Phase},
    blocker_evidence,
    codex_wake::{self, LeaseEvidence, StopExpected, request::StopEvidence},
};

mod wait_journal;

type WakeLookup = Result<Option<LeaseEvidence>, &'static str>;
type HandoffLookup = (Option<bool>, HandoffSourceEvidence);

#[derive(Default, Deserialize)]
pub(crate) struct Input {
    #[serde(default)]
    last_assistant_message: Option<String>,
    #[serde(default)]
    session_crons: Option<Vec<Wake>>,
    #[serde(skip)]
    declared_wait_lease: Option<(String, LeaseEvidence)>,
    #[serde(skip)]
    declared_request_wait: Option<StopEvidence>,
}

#[derive(Deserialize)]
struct Wake {
    id: String,
    schedule: String,
    recurring: bool,
    prompt: String,
}

impl Wake {
    fn bounded_recurring(&self) -> bool {
        let mut fields = self.schedule.split_ascii_whitespace();
        let Some(minutes) = fields.next() else {
            return false;
        };
        if !self.recurring || fields.ne(["*", "*", "*", "*"]) {
            return false;
        }
        if minutes == "*" {
            return true;
        }
        if let Some(step) = minutes.strip_prefix("*/") {
            return step.parse::<u8>().is_ok_and(|n| (1..=30).contains(&n));
        }
        let Some(mut minutes) = minutes
            .split(',')
            .map(|field| field.parse::<u8>().ok().filter(|minute| *minute < 60))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        minutes.sort_unstable();
        minutes.windows(2).all(|pair| pair[1] - pair[0] <= 30)
            && minutes
                .first()
                .zip(minutes.last())
                .is_some_and(|(first, last)| 60 + first - last <= 30)
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Declaration {
    ticket: String,
    #[serde(flatten)]
    disposition: Disposition,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum Disposition {
    Done {
        evidence: String,
    },
    Blocked {
        blocker: String,
        evidence: String,
    },
    Waiting {
        job: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        wake: String,
    },
    HandedOff {
        recipient: String,
        receipt: String,
    },
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct TicketFacts {
    /// Operator-selected repository for an assignment with scope evidence only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sandbox_repository: Option<String>,
    pub(crate) done: BTreeSet<String>,
    pub(crate) completion_unavailable: bool,
    pub(crate) review: Option<ReviewProof>,
    pub(crate) reviewer_turns: Option<Vec<ReviewerTurnProof>>,
    pub(crate) blockers: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tracker_blockers: Option<BTreeMap<String, blocker_evidence::Evidence>>,
    pub(crate) builds: BTreeSet<String>,
    pub(crate) builds_available: bool,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) finished_builds: BTreeSet<String>,
    #[serde(skip)]
    pub(crate) codex_epoch_ms: Option<i64>,
    #[serde(skip)]
    pub(crate) running_attempts: Vec<crate::lead::sources::RunningAttempt>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ReviewProof {
    pub(crate) case_revision: usize,
    pub(crate) head: String,
    pub(crate) reviews: Vec<ReviewArtifact>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ReviewArtifact {
    pub(crate) event_revision: usize,
    pub(crate) method: String,
    pub(crate) review_comment: String,
    pub(crate) disposition_comments: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ReviewerOutcome {
    RecordClean,
    RecordWithFindings,
}

#[derive(Debug, Serialize)]
pub(crate) struct ReviewerTurnProof {
    pub(crate) event_revision: usize,
    pub(crate) method: String,
    pub(crate) outcome: ReviewerOutcome,
    pub(crate) review_comment: String,
    pub(crate) findings: BTreeSet<String>,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Facts {
    pub(crate) since_ms: i64,
    pub(crate) tickets: BTreeMap<String, TicketFacts>,
    #[serde(skip)]
    pub(crate) ordinary_wait: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) dependency_held_request: Option<String>,
    #[serde(skip)]
    pub(crate) codex: Option<CodexStop>,
}

#[derive(Debug)]
pub(crate) struct CodexStop {
    pub(crate) recipient: relay_work_wire::Binding,
    pub(crate) program_revision: u64,
    pub(crate) coordinator: Option<String>,
}

impl TicketFacts {
    pub(crate) fn record_dependencies(
        &mut self,
        issue: &crate::Issue,
        issues: &std::collections::HashMap<&crate::IssueId, &crate::Issue>,
    ) {
        self.blockers.extend(
            crate::unresolved_blockers(issue, issues)
                .into_iter()
                .flatten()
                .filter(|id| {
                    crate::work_scope::is_ticket_identifier(id)
                        && !id.eq_ignore_ascii_case(&issue.identifier)
                })
                .map(|id| {
                    let id = id.to_ascii_uppercase();
                    (id.clone(), format!("linear:{id}"))
                }),
        );
    }
}

pub(crate) struct Context<'a> {
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) session: &'a str,
    pub(crate) child: Option<&'a str>,
}

#[derive(Deserialize)]
struct ReceiptPage {
    events: Vec<ReceiptRow>,
    complete: bool,
    has_more: bool,
}

enum EvidenceFailure<'a> {
    Refused(&'a str),
    Unknown(&'a str),
}

impl<'a> EvidenceFailure<'a> {
    fn reason(&self) -> &'a str {
        match self {
            Self::Refused(reason) | Self::Unknown(reason) => reason,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum StopAnswer {
    Allow,
    Refuse,
    CannotDecide,
}

#[derive(Serialize)]
struct StopDecisionFacts {
    refusal_present: bool,
    evidence_unavailable: bool,
}

// This boundary only classifies verified evidence. Hook enforcement and journaling
// stay at the call site.
const STOP_DECIDER: fn(&StopDecisionFacts) -> StopAnswer = |facts| {
    if facts.evidence_unavailable {
        StopAnswer::CannotDecide
    } else if facts.refusal_present {
        StopAnswer::Refuse
    } else {
        StopAnswer::Allow
    }
};

#[derive(Deserialize)]
struct ReceiptRow {
    event: Receipt,
}

#[derive(Deserialize)]
struct Receipt {
    original_id: String,
    outcome: String,
    sender: String,
    target: String,
    expect_ticket: Option<String>,
    session: Option<String>,
    delivered_at_ms: Option<i64>,
    event_time_ms: Option<i64>,
    observed_at_ms: i64,
}

#[derive(Clone, Default, Serialize)]
struct HandoffSourceEvidence {
    recipient_valid: Option<bool>,
    recipient_is_current_lane: Option<bool>,
    recipient_in_scope: Option<bool>,
    recipient_session_verified: Option<bool>,
    receipt_page_complete: Option<bool>,
    receipt_page_has_more: Option<bool>,
    matching_receipt: Option<ReceiptEvidence>,
    verified: Option<bool>,
}

#[derive(Clone, Serialize)]
struct ReceiptEvidence {
    original_id: String,
    outcome: String,
    sender: String,
    target: String,
    expect_ticket: Option<String>,
    session: Option<String>,
    delivered_at_ms: Option<i64>,
    event_time_ms: Option<i64>,
    observed_at_ms: i64,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SourceEvidence {
    Declaration {
        parsed: bool,
    },
    Assignment {
        ticket_in_scope: bool,
        duplicate: bool,
    },
    Completion {
        reference: String,
        current: Option<bool>,
    },
    Blocker {
        ticket: String,
        reference: String,
        current: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        tracker: Option<blocker_evidence::Evidence>,
    },
    DependencyHold {
        requested_ticket: String,
    },
    Wake {
        job: JobEvidence,
        registry: WakeRegistryEvidence,
        verified: Option<bool>,
    },
    Handoff {
        recipient: String,
        receipt_id: String,
        relay: HandoffSourceEvidence,
    },
}

#[derive(Clone, Serialize)]
struct JobEvidence {
    id: String,
    live: Option<bool>,
}

#[derive(Clone, Serialize)]
struct WakeRegistryEvidence {
    available: bool,
    requested_id: String,
    matching_entries: Vec<WakeEntryEvidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    codex: Option<LeaseEvidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    codex_request: Option<StopEvidence>,
}

#[derive(Clone, Serialize)]
struct WakeEntryEvidence {
    id: String,
    schedule: String,
    recurring: bool,
    prompt_matches: bool,
    bounded_recurring: bool,
}

#[implements("FR-057-AC-18")]
fn verify_codex_wait(
    context: &Context<'_>,
    facts: &Facts,
    ticket: &str,
    item: &TicketFacts,
    (job, wake): (&str, &str),
    source_evidence: &mut Option<SourceEvidence>,
    read_lease: impl FnOnce(&str, &StopExpected<'_>) -> WakeLookup,
) -> Result<(), EvidenceFailure<'static>> {
    let mut attempts = item
        .running_attempts
        .iter()
        .filter(|attempt| attempt.attempt_sha256.get(..16) == Some(job));
    let running = attempts.next().filter(|_| attempts.next().is_none());
    let live = item
        .builds_available
        .then(|| context.child.is_none() && running.is_some());
    let mut registry = WakeRegistryEvidence {
        available: false,
        requested_id: bounded(wake, 128),
        matching_entries: Vec::new(),
        codex: None,
        codex_request: None,
    };
    let result = (|| {
        let id = codex_wake::lease_id(wake).ok_or(EvidenceFailure::Refused(
            "Codex waiting requires a registered build wake",
        ))?;
        if !live.ok_or(EvidenceFailure::Unknown("build inventory unavailable"))? {
            return Err(EvidenceFailure::Refused(
                "the exact build attempt is not running",
            ));
        }
        let codex = facts.codex.as_ref().ok_or(EvidenceFailure::Unknown(
            "native Codex identity unavailable",
        ))?;
        let epoch = item.codex_epoch_ms.ok_or(EvidenceFailure::Unknown(
            "ticket assignment epoch unavailable",
        ))?;
        let watcher = codex
            .coordinator
            .as_deref()
            .ok_or(EvidenceFailure::Unknown("program coordinator unavailable"))?;
        let attempt = running.ok_or(EvidenceFailure::Refused("missing running build attempt"))?;
        if codex.recipient.session != context.session
            || !codex.recipient.address.eq_ignore_ascii_case(context.lane)
        {
            return Err(EvidenceFailure::Refused(
                "Codex wait is outside the current session",
            ));
        }
        let expected = StopExpected {
            program: context.program,
            program_revision: codex.program_revision,
            watcher,
            recipient: &codex.recipient,
            scope_set_at_ms: facts.since_ms,
            ticket,
            ticket_epoch_ms: epoch,
            attempt,
        };
        let observation = read_lease(id, &expected).map_err(EvidenceFailure::Unknown)?;
        registry.available = true;
        let proof = observation.ok_or(EvidenceFailure::Refused(
            "no registered Codex wake matches the declared wake ID",
        ))?;
        let verified = proof.matches;
        registry.codex = Some(proof);
        verified.then_some(()).ok_or(EvidenceFailure::Refused(
            "the registered Codex wake does not match the running build and assignment",
        ))
    })();
    let verified = match result.as_ref() {
        Ok(()) => Some(true),
        Err(EvidenceFailure::Refused(_)) => Some(false),
        Err(EvidenceFailure::Unknown(_)) => None,
    };
    *source_evidence = Some(SourceEvidence::Wake {
        job: JobEvidence {
            id: bounded(job, 128),
            live,
        },
        registry,
        verified,
    });
    result
}

impl ReceiptEvidence {
    fn from_receipt(receipt: &Receipt) -> Self {
        Self {
            original_id: bounded(&receipt.original_id, 128),
            outcome: bounded(&receipt.outcome, 32),
            sender: bounded(&receipt.sender, 128),
            target: bounded(&receipt.target, 256),
            expect_ticket: receipt
                .expect_ticket
                .as_deref()
                .map(|text| bounded(text, 128)),
            session: receipt.session.as_deref().map(|text| bounded(text, 128)),
            delivered_at_ms: receipt.delivered_at_ms,
            event_time_ms: receipt.event_time_ms,
            observed_at_ms: receipt.observed_at_ms,
        }
    }
}

fn bounded(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

pub(crate) fn connect() -> Result<(String, redis::Connection), &'static str> {
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "relay settings unavailable")?;
    let limit = Duration::from_millis(350);
    let client =
        redis::Client::open(settings.url.value.as_str()).map_err(|_| "relay unavailable")?;
    let connection = client
        .get_connection_with_timeout(limit)
        .map_err(|_| "relay unavailable")?;
    connection
        .set_read_timeout(Some(limit))
        .map_err(|_| "relay unavailable")?;
    connection
        .set_write_timeout(Some(limit))
        .map_err(|_| "relay unavailable")?;
    Ok((settings.prefix.value, connection))
}

pub(crate) struct StopRecord {
    pub(crate) stream_id: String,
    pub(crate) observed_at_ms: i64,
    pub(crate) decision: Value,
}

#[cfg(test)]
pub(crate) fn record_wait_fixture(context: &Context<'_>, event: Value) {
    append(context, vec![event]).expect("test Stop must commit in the protected journal");
}

/// Read the latest main Stop even when the build outlives the audit history window.
#[implements("FR-057-AC-18", "FR-058-AC-2")]
pub(crate) fn saved_stop(context: &Context<'_>) -> Result<Option<StopRecord>, &'static str> {
    let (prefix, mut connection) = connect()?;
    wait_journal::read(&mut connection, &prefix, context)
}

/// Read the protected accepted declared build Stop for the exact scope.
#[implements("FR-058-AC-5")]
pub(crate) fn saved_declared_stop(
    context: &Context<'_>,
    scope_set_at_ms: i64,
) -> Result<Option<StopRecord>, &'static str> {
    let (prefix, mut connection) = connect()?;
    wait_journal::read_declared(&mut connection, &prefix, context, scope_set_at_ms)
}

pub(crate) fn retain_declared_stop(
    context: &Context<'_>,
    scope_set_at_ms: i64,
) -> Result<(), &'static str> {
    let (prefix, mut connection) = connect()?;
    wait_journal::retain_declared(&mut connection, &prefix, context, scope_set_at_ms)
}

#[implements("FR-057-AC-18", "FR-058-AC-2")]
fn latest_stop(
    newest_first: Vec<redis::streams::StreamId>,
    context: &Context<'_>,
) -> Result<Option<StopRecord>, &'static str> {
    for entry in newest_first {
        let raw = entry
            .get::<String>("data")
            .ok_or("invalid halt journal entry")?;
        let mut row: Value =
            serde_json::from_str(&raw).map_err(|_| "invalid halt journal entry")?;
        if row["v"] != 1
            || row["program"]
                .as_str()
                .is_none_or(|p| !p.eq_ignore_ascii_case(context.program))
            || row["lane"]
                .as_str()
                .is_none_or(|lane| !lane.eq_ignore_ascii_case(context.lane))
            || row["session"] != context.session
            || !row["child"].is_null()
            || row["event"]["decision_point"] != "stop_legitimacy"
        {
            continue;
        }
        return Ok(Some(StopRecord {
            stream_id: entry.id,
            observed_at_ms: row["observed_ms"]
                .as_i64()
                .ok_or("invalid halt journal clock")?,
            decision: row["event"].take(),
        }));
    }
    Ok(None)
}

#[implements("FR-054-AC-26", "FR-057-AC-18")]
fn acted(
    context: &Context<'_>,
    ticket: &str,
    recipient: &str,
    id: &str,
    since_ms: i64,
) -> (Option<bool>, HandoffSourceEvidence) {
    let mut evidence = HandoffSourceEvidence::default();
    let valid = recipient.parse::<relay_core::Address>().is_ok();
    evidence.recipient_valid = Some(valid);
    if !valid {
        evidence.verified = Some(false);
        return (Some(false), evidence);
    }
    let current_lane = recipient.eq_ignore_ascii_case(context.lane);
    evidence.recipient_is_current_lane = Some(current_lane);
    if current_lane {
        evidence.verified = Some(false);
        return (Some(false), evidence);
    }
    let Some(settings) = relay_core::config::load_core(Default::default()).ok() else {
        return (None, evidence);
    };
    let Ok(relay) = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(350))
    else {
        return (None, evidence);
    };
    let mut relay = relay.with_prefix(settings.prefix.value);
    let now = crate::coordinator::now_ms();
    let Ok(Some(scope)) = relay.lane_scope(recipient) else {
        return (None, evidence);
    };
    let in_scope = scope.refs.iter().any(|reference| {
        reference.kind == relay_core::scope::ScopeRefKind::Ticket
            && reference.id.eq_ignore_ascii_case(ticket)
    });
    evidence.recipient_in_scope = Some(in_scope);
    if !in_scope {
        evidence.verified = Some(false);
        return (Some(false), evidence);
    }
    let Ok(registrations) = relay.agents() else {
        return (None, evidence);
    };
    let Some(registration) =
        crate::relay_identity::verified_registration(&registrations.registrations, recipient, now)
    else {
        return (None, evidence);
    };
    let Some(session) = registration.session_id.as_ref() else {
        return (None, evidence);
    };
    evidence.recipient_session_verified = Some(true);
    let target = relay_core::AgentName::for_session(&registration.machine, session);
    let mut command = std::process::Command::new("agent-msg");
    command.args([
        "log",
        "--receipts",
        "--json",
        "--since",
        "1h",
        "--max",
        "200",
    ]);
    let Ok(output) = crate::agents::run_with_output_limit(
        &mut command,
        None,
        Duration::from_millis(700),
        512 * 1024,
    ) else {
        return (None, evidence);
    };
    let Ok(page) = serde_json::from_str::<ReceiptPage>(&output) else {
        return (None, evidence);
    };
    verify_handoff_receipts(
        evidence,
        &page,
        (context.lane, ticket, id),
        (target.as_str(), session.as_str()),
        since_ms.max(scope.set_at_ms)..=now,
    )
}

#[implements("FR-054-AC-26", "FR-057-AC-18")]
fn verify_handoff_receipts(
    mut evidence: HandoffSourceEvidence,
    page: &ReceiptPage,
    (sender, ticket, id): (&str, &str, &str),
    (target, session): (&str, &str),
    interval: std::ops::RangeInclusive<i64>,
) -> (Option<bool>, HandoffSourceEvidence) {
    evidence.receipt_page_complete = Some(page.complete);
    evidence.receipt_page_has_more = Some(page.has_more);
    let matching_event = page.events.iter().map(|row| &row.event).find(|event| {
        event.original_id == id
            && event.sender.eq_ignore_ascii_case(sender)
            && event.target == target
            && interval.contains(&event.observed_at_ms)
            && event.outcome == "acted"
            && event.session.as_deref() == Some(session)
            && event
                .expect_ticket
                .as_deref()
                .is_some_and(|expected| expected.eq_ignore_ascii_case(ticket))
            && event.delivered_at_ms.is_some_and(|delivered| {
                interval.contains(&delivered)
                    && event
                        .event_time_ms
                        .is_some_and(|acted| interval.contains(&acted) && acted >= delivered)
            })
    });
    let accepted = matching_event.is_some();
    evidence.matching_receipt = matching_event.map(ReceiptEvidence::from_receipt);
    evidence.verified = (accepted || (page.complete && !page.has_more)).then_some(accepted);
    (evidence.verified, evidence)
}

impl Input {
    pub(crate) fn last_assistant_message(&self) -> Option<&str> {
        self.last_assistant_message.as_deref()
    }

    pub(crate) fn codex_wait_credentials(&self) -> Option<(String, String, String)> {
        let mut tickets = BTreeSet::new();
        let mut waiting = None;
        for payload in self
            .last_assistant_message()?
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "))
            .take(65)
        {
            if payload.len() > 2048 || tickets.len() == 64 {
                return None;
            }
            let declaration: Declaration = serde_json::from_str(payload).ok()?;
            let ticket = declaration.ticket.to_ascii_uppercase();
            if !crate::work_scope::is_ticket_identifier(&ticket) || !tickets.insert(ticket.clone())
            {
                return None;
            }
            if let Disposition::Waiting { job, wake } = declaration.disposition {
                crate::lead::codex_wake::lease_id(&wake)?;
                if waiting.replace((ticket, job, wake)).is_some() {
                    return None;
                }
            }
        }
        waiting
    }

    pub(crate) fn install_declared_wait_lease(&mut self, wake: &str, lease: LeaseEvidence) -> bool {
        let Some(id) = crate::lead::codex_wake::lease_id(wake) else {
            return false;
        };
        if !lease.matches {
            return false;
        }
        self.declared_wait_lease = Some((id.to_owned(), lease));
        true
    }

    pub(crate) fn install_declared_request_wait(&mut self, proof: StopEvidence) {
        self.declared_request_wait = Some(proof);
    }

    fn declarations(&self) -> impl Iterator<Item = Declaration> + '_ {
        self.last_assistant_message
            .as_deref()
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "))
            .take(65)
            .filter(|line| line.len() <= 2048)
            .filter_map(|line| serde_json::from_str::<Declaration>(line).ok())
    }

    pub(crate) fn declared_tickets(&self) -> BTreeSet<String> {
        self.declarations()
            .filter(|declaration| crate::work_scope::is_ticket_identifier(&declaration.ticket))
            .map(|declaration| declaration.ticket.to_ascii_uppercase())
            .collect()
    }

    #[implements("FR-057-AC-26")]
    pub(crate) fn scoped_declaration_refusal_event(
        &self,
        assignment: Option<Value>,
        decision: Option<&crate::lead::declared_policy::Decision>,
        reason: &str,
    ) -> Value {
        let decision_inputs = StopDecisionFacts {
            refusal_present: true,
            evidence_unavailable: assignment.is_none(),
        };
        let source_evidence = self
            .declarations()
            .map(|declaration| {
                json!({"ticket":bounded(&declaration.ticket, 128),
                    "source_evidence":SourceEvidence::Declaration { parsed: true }})
            })
            .collect::<Vec<_>>();
        json!({
            "decision_point":"stop_legitimacy",
            "facts":{"decision_inputs":decision_inputs,"assignment":assignment,
                "source_evidence":source_evidence,"halt_verification":"skipped",
                "scoped_declaration_decision":decision,
                "declared_policy_sha256":decision.and_then(|_| crate::lead::declared_policy::embedded_sha256()),
                "tracker_read":"none"},
            "answer":STOP_DECIDER(&decision_inputs),"action":"refuse","stage":"computed",
            "reason":reason,"decider":{"id":"ix_board_stop","tier":"deterministic","version":env!("CARGO_PKG_VERSION")},
            "outcome":"blocked","later_outcome":null
        })
    }

    /// Verify the one current HALT declaration for a ticket without writing its journal row.
    /// Callers use this during declared-policy selection; accepted rows are written only after
    /// the lane policy has permitted the Stop.
    pub(crate) fn verify_ticket_without_journal(
        &self,
        context: &Context<'_>,
        ticket: &str,
        facts: &Facts,
        expected: &crate::lead::declared_policy::Effect,
        case_references: &[String],
    ) -> Result<(), &'static str> {
        use crate::lead::declared_policy::{Disposition as Expected, EffectResult};
        let mut selected = None;
        let mut matched = 0usize;
        let mut invalid = false;
        for payload in self
            .last_assistant_message()
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "))
            .take(65)
        {
            if payload.len() > 2048 {
                invalid = true;
                continue;
            }
            match serde_json::from_str::<Declaration>(payload) {
                Ok(declaration) if declaration.ticket.eq_ignore_ascii_case(ticket) => {
                    matched += 1;
                    selected = Some(declaration);
                }
                Ok(_) => {}
                Err(_) => invalid = true,
            }
        }
        if invalid {
            return Err("HALT declaration is malformed");
        }
        if matched != 1 {
            return Err("exactly one HALT declaration for the case is required");
        }
        let declaration = selected.ok_or("HALT declaration is unavailable")?;
        let disposition_matches = matches!(
            (
                expected.result,
                expected.disposition,
                &declaration.disposition
            ),
            (
                EffectResult::Settled,
                None | Some(Expected::Done),
                Disposition::Done { .. }
            ) | (EffectResult::Handoff, None, Disposition::HandedOff { .. })
                | (
                    EffectResult::Wait,
                    Some(Expected::Waiting),
                    Disposition::Waiting { .. }
                )
                | (
                    EffectResult::Wait,
                    Some(Expected::Blocked),
                    Disposition::Blocked { .. }
                )
        );
        if !disposition_matches {
            return Err("HALT disposition does not match the declared case disposition");
        }
        if let Disposition::Blocked { evidence, .. } = &declaration.disposition
            && !case_references.contains(evidence)
        {
            return Err("HALT blocker is absent from the verified case evidence");
        }
        self.verify(context, &declaration, facts, &mut None)
            .map_err(|failure| failure.reason())
    }

    #[implements("FR-057-AC-20")]
    pub(crate) fn requests_wait(&self) -> bool {
        self.waiting_tickets().next().is_some()
    }

    #[implements("FR-057-AC-18")]
    pub(crate) fn waiting_tickets(&self) -> impl Iterator<Item = String> + '_ {
        self.declarations().filter_map(|declaration| {
            matches!(declaration.disposition, Disposition::Waiting { .. })
                .then_some(declaration.ticket.to_ascii_uppercase())
        })
    }

    #[implements("FR-057-AC-20")]
    pub(crate) fn declares_blocker(&self) -> bool {
        self.declarations()
            .any(|d| matches!(d.disposition, Disposition::Blocked { .. }))
    }

    pub(crate) fn requests_codex_wake(&self) -> bool {
        self.declarations().any(|declaration| matches!(declaration.disposition,
                Disposition::Waiting { wake, .. } if crate::lead::codex_wake::lease_id(&wake).is_some()))
    }

    /// Name the one exact build lease among the current ticket dispositions.
    #[implements("FR-057-AC-18")]
    pub(crate) fn codex_waiting_ticket(&self) -> Option<String> {
        self.codex_wait_credentials().map(|(ticket, _, _)| ticket)
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    pub(crate) fn observe(&self, context: &Context<'_>) -> Result<(), &'static str> {
        let payloads = self
            .last_assistant_message
            .as_deref()
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "));
        let count = payloads.clone().count();
        let digests = payloads
            .take(65)
            .map(|line| format!("{:x}", Sha256::digest(line)))
            .collect::<Vec<_>>();
        append(
            context,
            vec![json!({"outcome":"observed","declarations":count,
                "omitted":count.saturating_sub(digests.len()),"digests":digests})],
        )
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18", "FR-057-AC-34", "FR-057-AC-35")]
    fn verify(
        &self,
        context: &Context<'_>,
        declaration: &Declaration,
        facts: &Facts,
        source_evidence: &mut Option<SourceEvidence>,
    ) -> Result<(), EvidenceFailure<'static>> {
        self.verify_with_handoff(context, declaration, facts, source_evidence, acted)
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    fn verify_with_handoff(
        &self,
        context: &Context<'_>,
        declaration: &Declaration,
        facts: &Facts,
        source_evidence: &mut Option<SourceEvidence>,
        read_handoff: impl FnOnce(&Context<'_>, &str, &str, &str, i64) -> HandoffLookup,
    ) -> Result<(), EvidenceFailure<'static>> {
        self.verify_with_sources(
            context,
            declaration,
            facts,
            source_evidence,
            |id, expected| {
                if let Some((declared_id, lease)) = &self.declared_wait_lease
                    && declared_id == id
                {
                    Ok(Some(lease.clone()))
                } else {
                    codex_wake::read_stop_lease(id, expected)
                }
            },
            read_handoff,
        )
    }

    #[cfg(test)]
    fn verify_with_wake_lookup(
        &self,
        context: &Context<'_>,
        declaration: &Declaration,
        facts: &Facts,
        source_evidence: &mut Option<SourceEvidence>,
        read_lease: impl FnOnce(&str, &StopExpected<'_>) -> WakeLookup,
    ) -> Result<(), EvidenceFailure<'static>> {
        self.verify_with_sources(
            context,
            declaration,
            facts,
            source_evidence,
            read_lease,
            acted,
        )
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    fn verify_with_sources(
        &self,
        context: &Context<'_>,
        declaration: &Declaration,
        facts: &Facts,
        source_evidence: &mut Option<SourceEvidence>,
        read_lease: impl FnOnce(&str, &StopExpected<'_>) -> WakeLookup,
        read_handoff: impl FnOnce(&Context<'_>, &str, &str, &str, i64) -> HandoffLookup,
    ) -> Result<(), EvidenceFailure<'static>> {
        let ticket = declaration.ticket.to_ascii_uppercase();
        let Some(facts_for_ticket) = facts.tickets.get(&ticket) else {
            *source_evidence = Some(SourceEvidence::Assignment {
                ticket_in_scope: false,
                duplicate: false,
            });
            return Err(EvidenceFailure::Refused(
                "ticket is outside the verified assignment",
            ));
        };
        if facts_for_ticket.sandbox_repository.is_some() {
            *source_evidence = Some(SourceEvidence::Assignment {
                ticket_in_scope: true,
                duplicate: false,
            });
            return Err(EvidenceFailure::Unknown(
                "disposition evidence is unavailable for the sandbox assignment",
            ));
        }
        if let Some(requested_ticket) = &facts.dependency_held_request
            && (requested_ticket != &ticket
                || !matches!(declaration.disposition, Disposition::Blocked { .. }))
        {
            *source_evidence = Some(SourceEvidence::DependencyHold {
                requested_ticket: requested_ticket.clone(),
            });
            return Err(EvidenceFailure::Refused(
                "the current bound request has a verified dependency and requires its matching HALT blocked",
            ));
        }
        let accepted = match &declaration.disposition {
            Disposition::Done { evidence } => {
                let current = (!facts_for_ticket.completion_unavailable)
                    .then(|| facts_for_ticket.done.contains(evidence));
                *source_evidence = Some(SourceEvidence::Completion {
                    reference: bounded(evidence, 128),
                    current,
                });
                current.ok_or(EvidenceFailure::Refused(
                    "assigned reviewer authority is unavailable; refused until verified",
                ))?
            }
            Disposition::Blocked { blocker, evidence } => {
                let key = blocker.to_ascii_uppercase();
                let tracker = facts_for_ticket
                    .tracker_blockers
                    .as_ref()
                    .filter(|_| evidence == &format!("linear:{key}"))
                    .map(|cached| {
                        cached
                            .get(&key)
                            .cloned()
                            .unwrap_or(blocker_evidence::Evidence::Unknown)
                    });
                let current = match &tracker {
                    Some(blocker_evidence::Evidence::Verified { .. }) => true,
                    Some(
                        blocker_evidence::Evidence::Unknown
                        | blocker_evidence::Evidence::SelfCreated,
                    ) => false,
                    None => facts_for_ticket.blockers.get(&key) == Some(evidence),
                };
                *source_evidence = Some(SourceEvidence::Blocker {
                    ticket: bounded(blocker, 128),
                    reference: bounded(evidence, 128),
                    current,
                    tracker: tracker.clone(),
                });
                return match tracker {
                    Some(blocker_evidence::Evidence::SelfCreated) => Err(EvidenceFailure::Refused(
                        "blocker created by the stopping lane",
                    )),
                    Some(blocker_evidence::Evidence::Unknown) => Err(EvidenceFailure::Unknown(
                        "blocker_creation_authority_unavailable",
                    )),
                    _ => current.then_some(()).ok_or(EvidenceFailure::Refused(
                        "no verified current blocker matches the declared blocker and evidence",
                    )),
                };
            }
            Disposition::Waiting { job, wake } => {
                if let Some(proof) = &self.declared_request_wait {
                    let request = &proof.lease.request;
                    let binding = facts
                        .codex
                        .as_ref()
                        .and_then(|codex| codex_wake::work_binding(&codex.recipient));
                    let current = request.request_id == *job
                        && codex_wake::lease_id(wake) == Some(proof.lease.id.as_str())
                        && request.ticket == ticket
                        && request.program == context.program
                        && request.lane.eq_ignore_ascii_case(context.lane)
                        && proof.lease.recipient.session.as_str() == context.session
                        && binding.as_ref() == Some(&proof.lease.recipient)
                        && context.child.is_none()
                        && request.scope_set_at_ms == facts.since_ms
                        && Some(request.ticket_epoch_ms) == facts_for_ticket.codex_epoch_ms
                        && facts_for_ticket.builds_available;
                    *source_evidence = Some(SourceEvidence::Wake {
                        job: JobEvidence {
                            id: request.request_id.clone(),
                            live: Some(current),
                        },
                        registry: WakeRegistryEvidence {
                            available: true,
                            requested_id: bounded(wake, 128),
                            matching_entries: Vec::new(),
                            codex: None,
                            codex_request: Some(proof.clone()),
                        },
                        verified: Some(current),
                    });
                    return current.then_some(()).ok_or(EvidenceFailure::Refused(
                        "the registered Codex request does not match the current waiting HALT",
                    ));
                }
                if facts.codex.is_some() {
                    return verify_codex_wait(
                        context,
                        facts,
                        &ticket,
                        facts_for_ticket,
                        (job, wake),
                        source_evidence,
                        read_lease,
                    );
                }
                return self.verify_native_wait(
                    context,
                    (ticket.as_str(), job, wake),
                    facts_for_ticket,
                    facts.ordinary_wait,
                    source_evidence,
                );
            }
            Disposition::HandedOff { recipient, receipt } => {
                let (accepted, evidence, unavailable) = if context.child.is_some() {
                    (
                        None,
                        HandoffSourceEvidence::default(),
                        "direct child handoff authority is unavailable",
                    )
                } else {
                    let (accepted, evidence) =
                        read_handoff(context, &ticket, recipient, receipt, facts.since_ms);
                    (
                        accepted,
                        evidence,
                        "recipient or relay receipt evidence unavailable",
                    )
                };
                *source_evidence = Some(SourceEvidence::Handoff {
                    recipient: bounded(recipient, 128),
                    receipt_id: bounded(receipt, 128),
                    relay: evidence,
                });
                accepted.ok_or(EvidenceFailure::Unknown(unavailable))?
            }
        };
        accepted.then_some(()).ok_or(EvidenceFailure::Refused(
            "the named evidence does not verify this disposition",
        ))
    }

    #[implements("FR-057-AC-18")]
    fn verify_native_wait(
        &self,
        context: &Context<'_>,
        (ticket, job, wake): (&str, &str, &str),
        facts: &TicketFacts,
        ordinary: bool,
        source_evidence: &mut Option<SourceEvidence>,
    ) -> Result<(), EvidenceFailure<'static>> {
        let top_level = context.child.is_none();
        let live = facts
            .builds_available
            .then(|| top_level && facts.builds.contains(job));
        let prefix = format!("RESUME {ticket} {job}");
        let matching: Vec<_> = self
            .session_crons
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter(|entry| entry.id == wake)
            .take(8)
            .map(|entry| WakeEntryEvidence {
                id: bounded(&entry.id, 128),
                schedule: bounded(&entry.schedule, 128),
                recurring: entry.recurring,
                prompt_matches: entry.prompt == prefix
                    || entry
                        .prompt
                        .strip_prefix(&prefix)
                        .is_some_and(|tail| tail.starts_with(char::is_whitespace)),
                bounded_recurring: entry.bounded_recurring(),
            })
            .collect();
        let registered = self.session_crons.as_ref().map(|_| {
            matching
                .iter()
                .any(|entry| entry.bounded_recurring && entry.prompt_matches)
        });
        let result = if ordinary {
            if !top_level || job.trim().is_empty() || job.len() > 128 || wake.len() > 128 {
                Err(EvidenceFailure::Refused(
                    "wait requires an exact job in the current main session",
                ))
            } else if facts.finished_builds.contains(job) {
                Err(EvidenceFailure::Refused("the exact build already ended"))
            } else if wake.is_empty() {
                live.ok_or(EvidenceFailure::Unknown("build inventory unavailable"))
            } else {
                registered.ok_or(EvidenceFailure::Unknown("native wake registry unavailable"))
            }
        } else {
            live.ok_or(EvidenceFailure::Unknown("build inventory unavailable"))
                .and_then(|live| {
                    registered
                        .map(|registered| live && registered)
                        .ok_or(EvidenceFailure::Unknown("native wake registry unavailable"))
                })
        };
        *source_evidence = Some(SourceEvidence::Wake {
            job: JobEvidence {
                id: bounded(job, 128),
                live,
            },
            registry: WakeRegistryEvidence {
                available: registered.is_some(),
                requested_id: bounded(wake, 128),
                matching_entries: matching,
                codex: None,
                codex_request: None,
            },
            verified: match result {
                Ok(accepted) => Some(accepted),
                Err(EvidenceFailure::Refused(_)) => Some(false),
                Err(EvidenceFailure::Unknown(_)) => None,
            },
        });
        result?.then_some(()).ok_or(EvidenceFailure::Refused(
            "the named evidence does not verify this disposition",
        ))
    }

    #[cfg(test)]
    pub(crate) fn verify_declaration(
        &self,
        context: &Context<'_>,
        payload: &str,
        facts: &Facts,
    ) -> bool {
        serde_json::from_str(payload)
            .is_ok_and(|declaration| self.verify(context, &declaration, facts, &mut None).is_ok())
    }

    /// Returns a blocking reason. Event storage failures also hold Stop.
    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    pub(crate) fn check(
        &self,
        context: &Context<'_>,
        facts: Option<&Facts>,
        open_obligation: Option<&str>,
    ) -> Option<String> {
        self.check_assignment(
            context,
            facts.ok_or("assignment evidence is unavailable"),
            open_obligation,
        )
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    pub(crate) fn check_assignment(
        &self,
        context: &Context<'_>,
        assignment: Result<&Facts, &str>,
        open_obligation: Option<&str>,
    ) -> Option<String> {
        self.check_with_journal(context, assignment, open_obligation, |events| {
            append(context, events)
        })
    }

    #[implements("FR-057-AC-32", "FR-057-AC-33")]
    pub(crate) fn check_stop_attempt(
        &self,
        context: &Context<'_>,
        assignment: Result<&Facts, &str>,
        open_obligation: Option<&str>,
        stop: Option<&attempt::Stop>,
        policy: Option<&Value>,
    ) -> Option<String> {
        self.check_with_journal(context, assignment, open_obligation, |mut events| {
            if let (Some(final_event), Some(policy)) = (events.last_mut(), policy) {
                final_event["declared_policy"] = json!({
                    "sha256": crate::lead::declared_policy::embedded_sha256(),
                    "decision": policy,
                });
            }
            append_to("board:halt:events:v1", context, events, stop)
        })
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    pub(crate) fn check_with_journal(
        &self,
        context: &Context<'_>,
        assignment: Result<&Facts, &str>,
        open_obligation: Option<&str>,
        record: impl FnOnce(Vec<Value>) -> Result<(), &'static str>,
    ) -> Option<String> {
        self.check_with_handoff(context, assignment, open_obligation, record, acted)
    }

    #[implements("FR-054-AC-26", "FR-057-AC-18")]
    fn check_with_handoff(
        &self,
        context: &Context<'_>,
        assignment: Result<&Facts, &str>,
        open_obligation: Option<&str>,
        record: impl FnOnce(Vec<Value>) -> Result<(), &'static str>,
        read_handoff: impl Fn(&Context<'_>, &str, &str, &str, i64) -> HandoffLookup,
    ) -> Option<String> {
        let mut seen = BTreeSet::new();
        let mut events = Vec::new();
        let mut source_summary = Vec::new();
        let message = self.last_assistant_message.as_deref().unwrap_or_default();
        let mut failures: Vec<_> = open_obligation.into_iter().collect();
        let facts = assignment.ok();
        let mut missing_fact = assignment.err();
        for payload in message
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "))
            .take(65)
        {
            let parsed = if payload.len() <= 2048 {
                serde_json::from_str::<Declaration>(payload).ok()
            } else {
                None
            };
            let ticket = parsed
                .as_ref()
                .map(|declaration| bounded(&declaration.ticket, 128));
            let mut source_evidence = Some(SourceEvidence::Declaration {
                parsed: parsed.is_some(),
            });
            let failure = match &parsed {
                Some(declaration) if !seen.insert(declaration.ticket.to_ascii_uppercase()) => {
                    source_evidence = Some(SourceEvidence::Assignment {
                        ticket_in_scope: facts.is_some_and(|facts| {
                            facts
                                .tickets
                                .contains_key(&declaration.ticket.to_ascii_uppercase())
                        }),
                        duplicate: true,
                    });
                    Some(EvidenceFailure::Refused("duplicate declaration for ticket"))
                }
                Some(declaration) => assignment
                    .map_err(EvidenceFailure::Unknown)
                    .and_then(|facts| {
                        self.verify_with_handoff(
                            context,
                            declaration,
                            facts,
                            &mut source_evidence,
                            &read_handoff,
                        )
                    })
                    .err(),
                None => Some(EvidenceFailure::Refused("invalid halt declaration")),
            };
            if let Some(EvidenceFailure::Unknown(reason)) = &failure {
                missing_fact.get_or_insert(*reason);
            }
            let reason = failure.as_ref().map(EvidenceFailure::reason);
            events.push(
                json!({"declaration":parsed,"digest":format!("{:x}", Sha256::digest(payload)),
                "source_evidence":source_evidence.clone(),
                "outcome":match failure {
                    None => "accepted",
                    Some(EvidenceFailure::Refused(_)) => "rejected",
                    Some(EvidenceFailure::Unknown(_)) => "cannot_decide",
                },"reason":reason}),
            );
            source_summary.push(json!({"ticket":ticket,"source_evidence":source_evidence}));
            if let Some(reason) = reason {
                failures.push(reason);
            }
        }
        let missing = facts
            .map(|f| {
                f.tickets
                    .keys()
                    .filter(|ticket| !seen.contains(*ticket))
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let unassigned = facts.is_some_and(|facts| facts.tickets.is_empty());
        if (events.is_empty() && !unassigned) || !missing.is_empty() {
            failures.push("one HALT declaration is required for every assigned ticket");
            events.push(json!({"outcome":"missing","tickets":missing}));
        }
        if events.len() >= 65 {
            failures.push("halt declaration count exceeds the supported limit");
        }
        let decision_facts = StopDecisionFacts {
            refusal_present: !failures.is_empty(),
            evidence_unavailable: missing_fact.is_some(),
        };
        let answer = STOP_DECIDER(&decision_facts);
        if answer != StopAnswer::Allow && failures.is_empty() {
            failures.push("Stop legitimacy could not be established");
        }
        let decision = if failures.is_empty() {
            "allow"
        } else {
            "refuse"
        };
        let mut reason = missing_fact
            .or(open_obligation)
            .or_else(|| failures.first().copied());
        events.push(json!({
            "decision_point":"stop_legitimacy",
            "facts":{"decision_inputs":decision_facts,"assignment":facts,
                "source_evidence":source_summary,"open_obligation":open_obligation},
            "answer":answer,
            "action":decision,
            "stage":"computed",
            "reason":reason,
            "decider":{"id":"ix_board_stop","tier":"deterministic","version":env!("CARGO_PKG_VERSION")},
            "outcome":if !failures.is_empty() {"blocked"} else if unassigned {"no_assignment"} else {"allowed"},
            "later_outcome":null
        }));
        if record(events).is_err() {
            reason.get_or_insert("halt event journal unavailable");
        }
        if let Some(obligation) = open_obligation {
            return Some(match reason.filter(|reason| *reason != obligation) {
                Some(unavailable) => format!("Halt refused. {obligation} {unavailable}."),
                None => format!("Halt refused. {obligation}"),
            });
        }
        reason.map(|reason| format!("Halt refused. {reason}. Declare done, blocked, waiting or handed_off with the assigned ticket and verifiable evidence."))
    }
}

/// Record the supervisor's rejection when its worker did not return an outcome.
#[implements("FR-057-AC-18")]
pub(crate) fn supervisor_refusal(context: &Context<'_>, reason: &'static str) {
    let _ = append(
        context,
        vec![json!({
            "decision_point":"stop_legitimacy","facts":null,
            "answer":StopAnswer::CannotDecide,"action":"refuse","reason":reason,
            "stage":"supervisor_refusal",
            "decider":{"id":"ix_board_stop","tier":"deterministic","version":env!("CARGO_PKG_VERSION")},
            "outcome":"blocked","later_outcome":null
        })],
    );
}

#[implements("FR-054-AC-26", "FR-057-AC-18")]
fn append(context: &Context<'_>, events: Vec<Value>) -> Result<(), &'static str> {
    append_to("board:halt:events:v1", context, events, None)
}

#[implements("FR-057-AC-31")]
pub(crate) fn append_declared_stop(
    context: &Context<'_>,
    events: Vec<Value>,
    declared: bool,
    fence: Option<(&crate::lead::declared_child::JournalFence, u64)>,
) -> Result<(), &'static str> {
    if !declared
        || !events
            .iter()
            .any(|event| event["decision_point"] == "stop_legitimacy" && event["action"] == "allow")
    {
        return append(context, events);
    }
    let (fence, revision) = fence.ok_or("protected child Stop journal proof is missing")?;
    let (prefix, mut connection) = connect()?;
    fence.watch(&mut connection, &prefix, revision)?;
    match append_connected(
        "board:halt:events:v1",
        context,
        events,
        &prefix,
        &mut connection,
        true,
        None,
    )? {
        RefusalAppend::Stored => Ok(()),
        RefusalAppend::ScopeChanged => Err("protected child Stop journal or assignment changed"),
    }
}

#[implements("FR-073-AC-5")]
pub(crate) fn append_snapshot(
    context: &Context<'_>,
    events: Vec<Value>,
) -> Result<(), &'static str> {
    append_to("board:snapshot:judgements:v1", context, events, None)
}

fn append_to(
    stream_family: &str,
    context: &Context<'_>,
    events: Vec<Value>,
    stop: Option<&attempt::Stop>,
) -> Result<(), &'static str> {
    let (prefix, mut connection) = connect()?;
    append_connected(
        stream_family,
        context,
        events,
        &prefix,
        &mut connection,
        false,
        stop,
    )
    .map(|_| ())
}

/// The scope fence can reject a refusal record even though the journal is available.
pub(crate) enum RefusalAppend {
    Stored,
    ScopeChanged,
}

/// Append a scoped refusal using the connection that watches its protected authority.
pub(crate) fn append_scoped_refusal(
    context: &Context<'_>,
    event: Value,
    fence: Option<(&str, &mut redis::Connection)>,
    stop: Option<&attempt::Stop>,
) -> Result<RefusalAppend, &'static str> {
    match fence {
        Some((prefix, connection)) => append_connected(
            "board:halt:events:v1",
            context,
            vec![event],
            prefix,
            connection,
            true,
            stop,
        ),
        None => append_to("board:halt:events:v1", context, vec![event], stop)
            .map(|()| RefusalAppend::Stored),
    }
}

fn append_connected(
    stream_family: &str,
    context: &Context<'_>,
    events: Vec<Value>,
    prefix: &str,
    connection: &mut redis::Connection,
    fenced_scope: bool,
    stop: Option<&attempt::Stop>,
) -> Result<RefusalAppend, &'static str> {
    static ATTEMPT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let legacy_attempt = ATTEMPT.get_or_init(|| {
        let host = relay_core::machine_name()
            .map_or_else(|_| "unverified".to_owned(), |host| host.to_string());
        format!(
            "{host}:{}:{}",
            std::process::id(),
            crate::coordinator::now_ms()
        )
    });
    let stream = format!(
        "{prefix}{stream_family}:{}",
        context.program.to_ascii_lowercase()
    );
    let mut pipe = redis::pipe();
    pipe.atomic();
    let mut fenced_request_stop = false;
    let id = stop.and_then(|stop| stop.id_for(context));
    let mut recorded_candidate = false;
    for event in events {
        let index = stream_family == "board:halt:events:v1"
            && context.child.is_none()
            && !context.session.is_empty()
            && event["decision_point"] == "stop_legitimacy";
        let observed_at_ms = crate::coordinator::now_ms();
        let payload = if let Some(id) = id.filter(|_| index) {
            let row = attempt::Record::new(context, id, Phase::Candidate, event.clone());
            if attempt::watch_phase(connection, prefix, &row)?.is_some() {
                return Err("Stop attempt ID already has a candidate");
            }
            attempt::index(&mut pipe, prefix, &row)?;
            recorded_candidate = true;
            row.encode()?
        } else {
            json!({"v":1,"attempt":id.map_or(legacy_attempt.as_str(), attempt::Id::as_str),
                "program":context.program,"lane":context.lane,
                "session":context.session,"child":context.child,
                "observed_ms":observed_at_ms,"event":event})
            .to_string()
        };
        if index {
            let request = codex_wake::request::fence_journal(
                connection,
                prefix,
                &event,
                context,
                observed_at_ms,
            )?;
            if let Some(request) = request {
                wait_journal::fence_request_index(connection, prefix, context, request)?;
            }
            fenced_request_stop |= request.is_some();
            let declared = request
                .or_else(|| codex_wake::declared_stop_index(&event, context, observed_at_ms));
            wait_journal::append(&mut pipe, &stream, prefix, context, &payload, declared);
            continue;
        }
        pipe.cmd("XADD")
            .arg(&stream)
            .arg("MAXLEN")
            .arg("~")
            .arg(10_000)
            .arg("*")
            .arg("data")
            .arg(payload)
            .ignore();
    }
    let result = if fenced_request_stop || fenced_scope || recorded_candidate {
        let result = pipe
            .query::<Option<()>>(connection)
            .map_err(|_| "halt event journal unavailable")?;
        match result {
            Some(()) => Ok(RefusalAppend::Stored),
            None if fenced_scope => Ok(RefusalAppend::ScopeChanged),
            None if !fenced_request_stop => Err("Stop attempt changed during commit"),
            None => Err("declared request Stop registration or scope changed during commit"),
        }
    } else {
        pipe.query::<()>(connection)
            .map(|()| RefusalAppend::Stored)
            .map_err(|_| "halt journal unavailable")
    };
    if recorded_candidate
        && matches!(result, Ok(RefusalAppend::Stored))
        && let Some(stop) = stop
    {
        stop.stored();
    }
    result
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    #[trace("FR-057-AC-34", "FR-057-AC-35")]
    fn tracker_blocker_guard_keeps_nontracker_evidence_separate() {
        let context = Context {
            program: "FACTORY",
            lane: "titan:factory:tools",
            session: "fixture",
            child: None,
        };
        let tracker = Declaration {
            ticket: "SWM-1".into(),
            disposition: Disposition::Blocked {
                blocker: "SWM-2".into(),
                evidence: "linear:SWM-2".into(),
            },
        };
        let independent = Declaration {
            ticket: "SWM-1".into(),
            disposition: Disposition::Blocked {
                blocker: "OPERATOR-PAUSE".into(),
                evidence: "pause:42".into(),
            },
        };
        let input = Input::default();
        let states = [
            blocker_evidence::Evidence::Unknown,
            blocker_evidence::Evidence::SelfCreated,
            blocker_evidence::Evidence::Verified {
                relations: vec!["exact relation".into()],
            },
        ];
        let failures = [
            Some("blocker_creation_authority_unavailable"),
            Some("blocker created by the stopping lane"),
            None,
        ];
        for (state, failure) in states.into_iter().zip(failures) {
            let item = TicketFacts {
                blockers: [("OPERATOR-PAUSE".into(), "pause:42".into())].into(),
                tracker_blockers: Some([("SWM-2".into(), state)].into()),
                ..Default::default()
            };
            let facts = Facts {
                tickets: [("SWM-1".into(), item)].into(),
                ..Default::default()
            };
            assert_eq!(
                input
                    .verify(&context, &tracker, &facts, &mut None)
                    .err()
                    .map(|err| err.reason()),
                failure
            );
            assert!(
                input
                    .verify(&context, &independent, &facts, &mut None)
                    .is_ok()
            );
        }
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-2")]
    fn latest_main_stop_refusal_supersedes_an_earlier_wait() {
        use redis::streams::StreamId;

        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "fixture",
            child: None,
        };
        let row = |time, session, child: Option<&str>, outcome| StreamId {
            id: format!("{time}-0"),
            map: [(
                "data".into(),
                redis::Value::BulkString(
                    json!({
                        "v":1,"program":context.program,"lane":context.lane,"session":session,
                        "child":child,"observed_ms":time,
                        "event":{"decision_point":"stop_legitimacy","outcome":outcome}
                    })
                    .to_string()
                    .into_bytes(),
                ),
            )]
            .into(),
            ..Default::default()
        };
        let records = vec![
            row(4, "replacement", None, "allowed"),
            row(3, "fixture", Some("worker"), "allowed"),
            row(2, "fixture", None, "blocked"),
            row(1, "fixture", None, "allowed"),
        ];
        let decision = latest_stop(records, &context).unwrap().unwrap();
        assert_eq!(decision.stream_id, "2-0");
        assert_eq!(decision.observed_at_ms, 2);
        assert_eq!(decision.decision["outcome"], "blocked");
    }

    fn codex_wait_facts(context: &Context<'_>) -> Facts {
        Facts {
            since_ms: 100,
            tickets: BTreeMap::from([(
                "SWM-1380".into(),
                TicketFacts {
                    builds: BTreeSet::from(["a".repeat(16)]),
                    builds_available: true,
                    running_attempts: vec![crate::lead::sources::RunningAttempt {
                        attempt_sha256: "a".repeat(64),
                        queued_at_ms: 200,
                        running_at_ms: 300,
                    }],
                    codex_epoch_ms: Some(100),
                    ..Default::default()
                },
            )]),
            codex: Some(CodexStop {
                recipient: relay_work_wire::Binding {
                    machine: "titan".into(),
                    pane: "w1:p1".into(),
                    session: context.session.into(),
                    process_id: 10,
                    kind: "codex".into(),
                    address: context.lane.into(),
                },
                program_revision: 1,
                coordinator: Some("titan:dev:coordinator".into()),
            }),
            ..Default::default()
        }
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn expired_cache_wait_path_requires_one_codex_lease_declaration() {
        let wait = format!(
            r#"HALT {{"ticket":"swm-1380","state":"waiting","job":"build","wake":"codex-wake-v2:{}"}}"#,
            "a".repeat(64)
        );
        for (message, expected) in [
            (wait.clone(), Some("SWM-1380")),
            (format!("{wait}\nHALT invalid"), None),
            (
                format!(
                    "{wait}\n{}",
                    r#"HALT {"ticket":"SWM-1389","state":"blocked","blocker":"SWM-1380","evidence":"linear:SWM-1380"}"#
                ),
                Some("SWM-1380"),
            ),
            (
                format!(
                    "{wait}\n{}",
                    r#"HALT {"ticket":"SWM-1389","state":"done","evidence":"linear:SWM-1389"}"#
                ),
                Some("SWM-1380"),
            ),
            (
                format!("{wait}\n{}", wait.replace("swm-1380", "SWM-1389")),
                None,
            ),
            (format!("{wait}\n{wait}"), None),
            (
                r#"HALT {"ticket":"SWM-1380","state":"waiting","job":"request-id","wake":"request-id"}"#.into(),
                None,
            ),
        ] {
            let input: Input = serde_json::from_value(json!({"last_assistant_message":message})).unwrap();
            assert_eq!(input.codex_waiting_ticket().as_deref(), expected);
        }
    }

    #[cfg(feature = "declared-lead-policy")]
    #[test]
    #[trace("FR-057-AC-16", "FR-057-AC-18")]
    fn declared_stop_adapter_checks_wait_and_blocked_against_distinct_evidence() {
        use crate::lead::declared_policy::{
            BuildIdentity, BuildPhase, Input as PolicyInput, embedded, embedded_legacy,
        };

        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "11111111-1111-4111-8111-111111111111",
            child: None,
        };
        let policy = embedded().unwrap();
        let identity = BuildIdentity {
            case_id: "case-id".into(),
            ticket: "SWM-1380".into(),
            parent_session: context.session.into(),
            assignment_generation: "revision-1".into(),
            job_id: "job".into(),
            attempt_id: "attempt".into(),
        };
        let build = embedded_legacy()
            .unwrap()
            .evaluate(&PolicyInput::Build {
                phase: BuildPhase::Stop,
                state: "Building".into(),
                facts: [
                    "wait_registration_current",
                    "running_build_verified",
                    "native_wait_halt_matches",
                    "lane_dispositions_permit_wait",
                ]
                .into_iter()
                .map(|fact| (fact.to_owned(), Some(true)))
                .collect(),
                expected: identity.clone(),
                observed: identity,
            })
            .unwrap();
        assert_eq!(build.rule_id.as_deref(), Some("BuildWaitStop"));
        let blocked = policy
            .evaluate(&PolicyInput::Case {
                state: "Blocked".into(),
                facts: [
                    "resume_state_matches",
                    "blocker_verified",
                    "named_owner_verified",
                    "resume_registered",
                ]
                .into_iter()
                .map(|fact| (fact.to_owned(), Some(true)))
                .collect(),
                triggers: [("unblock".into(), Some(false))].into(),
            })
            .unwrap();
        assert_eq!(blocked.rule_id.as_deref(), Some("CL-STOP-09"));
        let mut facts = codex_wait_facts(&context);
        let binding = facts.codex.as_ref().unwrap();
        let lease: LeaseEvidence = serde_json::from_value(json!({
            "watcher":binding.coordinator,"recipient":binding.recipient,
            "program_revision":1,"scope_revision":2,"scope_set_at_ms":100,
            "ticket_epoch_ms":100,"attempt_sha256":"a".repeat(64),"queued_at_ms":200,
            "running_at_ms":300,"expires_at_ms":65_300,"matches":true
        }))
        .unwrap();
        let wake = format!("codex-wake-v2:{}", "b".repeat(64));
        let message = format!(
            "HALT {}\nHALT {}",
            json!({"ticket":"SWM-1380","state":"waiting","job":"a".repeat(16),"wake":wake}),
            json!({"ticket":"SWM-1389","state":"blocked","blocker":"SWM-1390","evidence":"linear:SWM-1390"})
        );
        let mut input: Input =
            serde_json::from_value(json!({"last_assistant_message":message})).unwrap();
        assert!(input.install_declared_wait_lease(&wake, lease));
        assert_eq!(input.codex_waiting_ticket().as_deref(), Some("SWM-1380"));
        let evidence = ["linear:SWM-1390".into()];
        assert_eq!(
            input.verify_ticket_without_journal(&context, "SWM-1380", &facts, &build.effect, &[]),
            Ok(())
        );
        assert!(
            input
                .verify_ticket_without_journal(
                    &context,
                    "SWM-1389",
                    &facts,
                    &blocked.effect,
                    &evidence
                )
                .is_err()
        );
        facts.tickets.insert(
            "SWM-1389".into(),
            TicketFacts {
                blockers: [("SWM-1390".into(), "linear:SWM-1390".into())].into(),
                ..Default::default()
            },
        );
        assert!(
            input
                .verify_ticket_without_journal(&context, "SWM-1389", &facts, &blocked.effect, &[])
                .is_err()
        );
        assert_eq!(
            input.verify_ticket_without_journal(
                &context,
                "SWM-1389",
                &facts,
                &blocked.effect,
                &evidence
            ),
            Ok(())
        );
        assert!(
            input
                .verify_ticket_without_journal(
                    &context,
                    "SWM-1389",
                    &facts,
                    &build.effect,
                    &evidence
                )
                .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-2")]
    fn codex_wait_refuses_a_legacy_cron_even_when_the_attempt_is_running() {
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "fixture",
            child: None,
        };
        let job = "a".repeat(16);
        let input: Input = serde_json::from_value(json!({"session_crons":[{
            "id":"wake-1","schedule":"*/15 * * * *","recurring":true,
            "prompt": format!("RESUME SWM-1380 {job}")
        }]}))
        .unwrap();
        let declaration: Declaration = serde_json::from_value(json!({
            "ticket":"SWM-1380","state":"waiting","job":job,"wake":"wake-1"
        }))
        .unwrap();
        let facts = codex_wait_facts(&context);
        let mut evidence = None;
        assert!(matches!(
            input.verify(&context, &declaration, &facts, &mut evidence),
            Err(EvidenceFailure::Refused(
                "Codex waiting requires a registered build wake"
            ))
        ));
        assert!(matches!(
            evidence,
            Some(SourceEvidence::Wake {
                verified: Some(false),
                ..
            })
        ));

        let id = "a".repeat(64);
        let wake = format!("codex-wake-v2:{id}");
        for (registration, available, expected) in [
            (
                Ok(None),
                true,
                "no registered Codex wake matches the declared wake ID",
            ),
            (
                Err("Codex wake registry unavailable"),
                false,
                "Codex wake registry unavailable",
            ),
        ] {
            let mut evidence = None;
            let result = verify_codex_wait(
                &context,
                &facts,
                "SWM-1380",
                &facts.tickets["SWM-1380"],
                (&"a".repeat(16), &wake),
                &mut evidence,
                |requested, expected| {
                    assert_eq!(requested, id);
                    assert_eq!(expected.ticket, "SWM-1380");
                    assert_eq!(expected.recipient.session, context.session);
                    assert_eq!(expected.attempt.attempt_sha256, id);
                    registration
                },
            );
            assert_eq!(result.unwrap_err().reason(), expected);
            let audit = serde_json::to_value(evidence).unwrap();
            assert_eq!(audit["job"]["live"], true);
            assert_eq!(audit["registry"]["available"], available);
            assert_eq!(audit["verified"], json!(available.then_some(false)));
        }
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-2")]
    fn a_new_bound_dependency_overrides_a_still_live_codex_wake() {
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "11111111-1111-4111-8111-111111111111",
            child: None,
        };
        let mut facts = codex_wait_facts(&context);
        let binding = facts.codex.as_ref().unwrap();
        let lease: LeaseEvidence = serde_json::from_value(json!({
            "watcher":binding.coordinator,"recipient":binding.recipient,
            "program_revision":1,"scope_revision":2,"scope_set_at_ms":100,
            "ticket_epoch_ms":100,"attempt_sha256":"a".repeat(64),"queued_at_ms":200,
            "running_at_ms":300,"expires_at_ms":65_300,"matches":true
        }))
        .unwrap();
        let waiting = Declaration {
            ticket: "SWM-1380".into(),
            disposition: Disposition::Waiting {
                job: "a".repeat(16),
                wake: format!("codex-wake-v2:{}", "b".repeat(64)),
            },
        };
        let input = Input::default();
        let mut source = None;
        assert!(
            input
                .verify_with_wake_lookup(&context, &waiting, &facts, &mut source, |_, _| {
                    Ok(Some(lease))
                })
                .is_ok()
        );

        facts.dependency_held_request = Some(waiting.ticket.clone());
        facts
            .tickets
            .get_mut(&waiting.ticket)
            .unwrap()
            .blockers
            .insert("SWM-1389".into(), "linear:SWM-1389".into());
        let refusal = input
            .verify_with_wake_lookup(&context, &waiting, &facts, &mut source, |_, _| {
                panic!("a known dependency must refuse the wait before consulting the registry")
            })
            .unwrap_err();
        assert_eq!(
            refusal.reason(),
            "the current bound request has a verified dependency and requires its matching HALT blocked"
        );
        assert!(
            matches!(source, Some(SourceEvidence::DependencyHold { requested_ticket })
            if requested_ticket == waiting.ticket)
        );

        let mut blocked = Declaration {
            ticket: waiting.ticket,
            disposition: Disposition::Blocked {
                blocker: "SWM-1389".into(),
                evidence: "linear:SWM-1389".into(),
            },
        };
        assert!(input.verify(&context, &blocked, &facts, &mut None).is_ok());
        facts.tickets.insert(
            "SWM-1458".into(),
            TicketFacts {
                blockers: facts.tickets[&blocked.ticket].blockers.clone(),
                ..Default::default()
            },
        );
        blocked.ticket = "SWM-1458".into();
        assert!(matches!(
            input.verify(&context, &blocked, &facts, &mut None),
            Err(EvidenceFailure::Refused(_))
        ));
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn blocked_stop_without_a_verified_blocker_names_the_missing_evidence() {
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "fixture",
            child: None,
        };
        let facts = Facts {
            tickets: BTreeMap::from([("SWM-1380".into(), TicketFacts::default())]),
            ..Default::default()
        };
        let input: Input = serde_json::from_value(json!({
            "last_assistant_message": r#"HALT {"ticket":"SWM-1380","state":"blocked","blocker":"SWM-1443","evidence":"linear:SWM-1443"}"#
        }))
        .unwrap();
        let reason = "no verified current blocker matches the declared blocker and evidence";
        let refusal = input.check_with_journal(&context, Ok(&facts), None, |events| {
            assert_eq!(events[0]["source_evidence"]["kind"], "blocker");
            assert_eq!(events[0]["source_evidence"]["ticket"], "SWM-1443");
            assert_eq!(events[0]["source_evidence"]["current"], false);
            assert_eq!(events[0]["reason"], reason);
            assert_eq!(events.last().unwrap()["answer"], "refuse");
            Ok(())
        });
        assert!(
            refusal
                .unwrap()
                .starts_with(&format!("Halt refused. {reason}."))
        );
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn reviewer_done_is_refused_until_authority_is_verified() {
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:reviewer",
            session: "fixture",
            child: None,
        };
        let input = Input::default();
        let declaration: Declaration = serde_json::from_str(
            r#"{"ticket":"SWM-1380","state":"done","evidence":"pr@current-head"}"#,
        )
        .unwrap();
        let facts = Facts {
            tickets: BTreeMap::from([(
                "SWM-1380".into(),
                TicketFacts {
                    completion_unavailable: true,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };

        let mut source_evidence = None;
        assert!(matches!(
            input.verify(&context, &declaration, &facts, &mut source_evidence),
            Err(EvidenceFailure::Refused(
                "assigned reviewer authority is unavailable; refused until verified"
            ))
        ));
        assert!(matches!(
            source_evidence,
            Some(SourceEvidence::Completion { current: None, .. })
        ));
    }

    #[test]
    #[trace("FR-054-AC-26", "FR-057-AC-18")]
    fn swm1474_role_replay_wait_requires_an_exact_registered_wake() {
        let input: Input = serde_json::from_value(json!({
            "session_crons":[{"id":"wake-1","schedule":"*/15 * * * *","recurring":true,
                "prompt":"RESUME SWM-9 job-1 check the result"}]
        }))
        .unwrap();
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "fixture",
            child: None,
        };
        let mut facts = Facts {
            tickets: BTreeMap::from([(
                "SWM-9".into(),
                TicketFacts {
                    done: BTreeSet::from(["pr@current-head".into()]),
                    blockers: BTreeMap::from([("SWM-8".into(), "linear:SWM-8".into())]),
                    builds: BTreeSet::from(["job-1".into()]),
                    builds_available: true,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        for (claim, expected) in [
            (
                r#"{"ticket":"SWM-9","state":"done","evidence":"pr@current-head"}"#,
                true,
            ),
            (
                r#"{"ticket":"SWM-9","state":"done","evidence":"pr@stale-head"}"#,
                false,
            ),
            (
                r#"{"ticket":"SWM-10","state":"done","evidence":"pr@current-head"}"#,
                false,
            ),
            (
                r#"{"ticket":"SWM-9","state":"blocked","blocker":"SWM-8","evidence":"linear:SWM-8"}"#,
                true,
            ),
            (
                r#"{"ticket":"SWM-9","state":"blocked","blocker":"SWM-8","evidence":"linear:SWM-7"}"#,
                false,
            ),
            (
                r#"{"ticket":"SWM-9","state":"waiting","job":"job-1","wake":"wake-1"}"#,
                true,
            ),
            (
                r#"{"ticket":"SWM-9","state":"waiting","job":"job-1","wake":"unknown"}"#,
                false,
            ),
            (
                r#"{"ticket":"SWM-9","state":"waiting","job":"a26bba43d338111c89cfe9bfe9fe1304:r48681","wake":"a26bba43d338111c89cfe9bfe9fe1304:r48681"}"#,
                false,
            ),
        ] {
            let declaration = serde_json::from_str(claim).expect("halt protocol");
            let mut source_evidence = None;
            assert_eq!(
                input
                    .verify(&context, &declaration, &facts, &mut source_evidence)
                    .is_ok(),
                expected,
                "{claim}"
            );
        }
        let waiting = serde_json::from_str(
            r#"{"ticket":"SWM-9","state":"waiting","job":"job-1","wake":"wake-1"}"#,
        )
        .unwrap();
        let mut source_evidence = None;
        let missing_registry =
            Input::default().verify(&context, &waiting, &facts, &mut source_evidence);
        assert!(matches!(
            &missing_registry,
            Err(EvidenceFailure::Unknown(_))
        ));
        crate::role_state::replay_case(
            "waiting-with-unavailable-wake-registry",
            "cannot_decide",
            if matches!(&missing_registry, Err(EvidenceFailure::Refused(_))) {
                "refused"
            } else if matches!(&missing_registry, Err(EvidenceFailure::Unknown(_))) {
                "cannot_decide"
            } else {
                "accepted"
            },
            &["authoritative wake registry read"],
        );
        let absent_registry = Input {
            last_assistant_message: None,
            session_crons: Some(vec![]),
            declared_wait_lease: None,
            declared_request_wait: None,
        }
        .verify(&context, &waiting, &facts, &mut None);
        assert!(matches!(absent_registry, Err(EvidenceFailure::Refused(_))));
        crate::role_state::replay_case(
            "waiting-with-readable-registry-and-no-matching-wake",
            "refused",
            if matches!(absent_registry, Err(EvidenceFailure::Refused(_))) {
                "refused"
            } else if matches!(absent_registry, Err(EvidenceFailure::Unknown(_))) {
                "cannot_decide"
            } else {
                "accepted"
            },
            &[],
        );
        let source_evidence = serde_json::to_value(source_evidence).unwrap();
        assert_eq!(source_evidence["kind"], "wake");
        assert_eq!(source_evidence["job"]["live"], true);
        assert_eq!(source_evidence["registry"]["available"], false);
        let mut available_evidence = None;
        assert!(
            input
                .verify(&context, &waiting, &facts, &mut available_evidence)
                .is_ok(),
            "registered live wake"
        );
        crate::role_state::replay_case(
            "waiting-with-exact-registered-wake",
            "waiting_accepted",
            if input.verify(&context, &waiting, &facts, &mut None).is_ok() {
                "waiting_accepted"
            } else {
                "waiting_refused"
            },
            &[],
        );
        let available_evidence = serde_json::to_value(available_evidence).unwrap();
        assert_eq!(available_evidence["kind"], "wake");
        assert_eq!(available_evidence["registry"]["available"], true);
        assert_eq!(
            available_evidence["registry"]["matching_entries"][0]["prompt_matches"],
            true
        );
        facts.tickets.get_mut("SWM-9").unwrap().builds_available = false;
        let mut unknown_inventory = None;
        assert!(matches!(
            input.verify(&context, &waiting, &facts, &mut unknown_inventory),
            Err(EvidenceFailure::Unknown("build inventory unavailable"))
        ));
        let unknown_inventory = serde_json::to_value(unknown_inventory).unwrap();
        assert!(unknown_inventory["job"]["live"].is_null());
        assert_eq!(unknown_inventory["registry"]["available"], true);
        assert_eq!(
            unknown_inventory["registry"]["matching_entries"][0]["prompt_matches"],
            true
        );
        assert!(unknown_inventory["verified"].is_null());
        assert!(
            STOP_DECIDER(&StopDecisionFacts {
                refusal_present: true,
                evidence_unavailable: true,
            }) == StopAnswer::CannotDecide
        );
        assert!(
            STOP_DECIDER(&StopDecisionFacts {
                refusal_present: true,
                evidence_unavailable: false,
            }) == StopAnswer::Refuse
        );
        assert!(
            serde_json::from_str::<Declaration>(
                r#"{"ticket":"SWM-9","state":"done","evidence":"pr@current-head","override":true}"#
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn direct_child_handoff_requires_child_attribution() {
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:code",
            session: "parent-session",
            child: Some("child-session"),
        };
        let declaration = Declaration {
            ticket: "SWM-9".into(),
            disposition: Disposition::HandedOff {
                recipient: "titan:dev:recipient".into(),
                receipt: "parent-receipt".into(),
            },
        };
        let facts = Facts {
            tickets: BTreeMap::from([("SWM-9".into(), TicketFacts::default())]),
            ..Default::default()
        };
        let mut evidence = None;
        assert!(matches!(
            Input::default().verify(&context, &declaration, &facts, &mut evidence),
            Err(EvidenceFailure::Unknown(
                "direct child handoff authority is unavailable"
            ))
        ));
        let Some(SourceEvidence::Handoff {
            receipt_id, relay, ..
        }) = evidence
        else {
            panic!("missing handoff audit evidence");
        };
        assert_eq!(receipt_id, "parent-receipt");
        assert!(relay.matching_receipt.is_none());
        assert!(relay.verified.is_none());
    }

    #[test]
    #[trace("FR-054-AC-26", "FR-057-AC-18")]
    fn handoff_source_receipts_are_bounded_and_typed() {
        let receipt = Receipt {
            original_id: "r-1".into(),
            outcome: "acted".into(),
            sender: "titan:dev:lead".into(),
            target: "titan:dev:worker/session-1".into(),
            expect_ticket: Some("SWM-9".into()),
            session: Some("session-1".into()),
            delivered_at_ms: Some(100),
            event_time_ms: Some(101),
            observed_at_ms: 102,
        };
        let evidence = ReceiptEvidence::from_receipt(&receipt);
        let value = serde_json::to_value(evidence).unwrap();
        assert_eq!(value["outcome"], "acted");
        assert_eq!(value["original_id"], "r-1");
        assert_eq!(value["expect_ticket"], "SWM-9");
        assert_eq!(value["delivered_at_ms"], 100);
        assert_eq!(value["event_time_ms"], 101);
        assert_eq!(bounded(&"x".repeat(512), 128).len(), 128);
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn ordinary_stop_handoff_requires_an_acted_receipt_for_the_exact_current_recipient() {
        let context = Context {
            program: "FACTORY",
            lane: "titan:dev:lead",
            session: "sender-session",
            child: None,
        };
        let ticket = "SWM-1380";
        let recipient = "titan:dev:recipient";
        let target = "titan:recipient-session";
        let facts = Facts {
            since_ms: 95,
            tickets: BTreeMap::from([(ticket.into(), TicketFacts::default())]),
            ..Default::default()
        };
        let input: Input = serde_json::from_value(json!({
            "last_assistant_message":format!("HALT {}",json!({"ticket":ticket,"state":"handed_off","recipient":recipient,"receipt":"r-1"}))
        })).unwrap();
        let matching = json!({"original_id":"r-1","outcome":"acted","sender":context.lane,"target":target,"expect_ticket":ticket,"session":"recipient-session","delivered_at_ms":110,"event_time_ms":111,"observed_at_ms":112});
        for (field, replacement, answer) in [
            ("outcome", json!("acted"), "allow"),
            ("outcome", json!("delivered"), "refuse"),
            ("target", json!("titan:other-session"), "refuse"),
            ("session", json!("superseded-session"), "refuse"),
            ("expect_ticket", json!("SWM-999"), "refuse"),
            ("original_id", json!("r-2"), "refuse"),
            ("delivered_at_ms", json!(99), "refuse"),
            ("unavailable", json!(null), "cannot_decide"),
        ] {
            let mut event = matching.clone();
            event[field] = replacement;
            let refusal = input.check_with_handoff(
                &context,
                Ok(&facts),
                None,
                |events| {
                    assert_eq!(events.last().unwrap()["answer"], answer, "{field}");
                    let receipt = &events[0]["source_evidence"]["relay"]["matching_receipt"];
                    if answer == "allow" {
                        assert_eq!(receipt["original_id"], "r-1");
                        assert_eq!(receipt["session"], "recipient-session");
                    } else {
                        assert!(receipt.is_null());
                    }
                    Ok(())
                },
                |context, ticket, address, receipt, since| {
                    assert_eq!(address, recipient);
                    if field == "unavailable" {
                        return (None, HandoffSourceEvidence::default());
                    }
                    let page = serde_json::from_value(
                        json!({"complete":true,"has_more":false,"events":[{"event":event}]}),
                    )
                    .unwrap();
                    let scope = HandoffSourceEvidence {
                        recipient_valid: Some(true),
                        recipient_is_current_lane: Some(false),
                        recipient_in_scope: Some(true),
                        recipient_session_verified: Some(true),
                        ..Default::default()
                    };
                    verify_handoff_receipts(
                        scope,
                        &page,
                        (context.lane, ticket, receipt),
                        (target, "recipient-session"),
                        since.max(100)..=120,
                    )
                },
            );
            assert_eq!(refusal.is_none(), answer == "allow", "{field}");
        }
    }
}
