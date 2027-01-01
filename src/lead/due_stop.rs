// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Attribution for an unusable declaration on an already scoped native main Stop.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use ix_trace_rs::implements;
use relay_work_wire::{ScopeRefKind, Snapshot};
use serde_json::{Value, json};

use super::{
    Event, Target, attempt, awaiting_assignment, declared_lane,
    declared_policy::{self, Decision, EffectResult, Input, Policy, Resolution, TrackerRead},
    epochs,
};
use crate::{
    agents::lead_eval,
    fleet::{FleetConfig, WhenRelayUnreachable, ledger::declared_cases::CaseStore},
    halt::{self, Context},
};

const REFUSAL: &str = "LaneStopDeclarationRequired";
const SOURCE_HOLD: &str = "LaneStopDeclarationAuthorityRequired";
const READ_TIMEOUT: Duration = Duration::from_millis(500);

enum DeclarationProblem<'a> {
    Role(&'a str),
    MissingHalt(BTreeSet<String>),
}

impl DeclarationProblem<'_> {
    fn reason(&self) -> &str {
        match self {
            Self::Role(reason) => reason,
            Self::MissingHalt(_) => {
                "A separate plain HALT declaration with the due ticket is required."
            }
        }
    }

    fn covers(&self, ticket: &str) -> bool {
        matches!(self, Self::MissingHalt(tickets) if tickets.contains(ticket))
    }
}

#[implements("FR-057-AC-26", "FR-057-AC-37")]
pub(super) fn response(
    target: &Target,
    event: &Event,
    context: &Context<'_>,
    role_refusal: Option<&str>,
    scoped_work: Option<(bool, &Snapshot)>,
    deadline: Instant,
    stop: Option<&attempt::Stop>,
) -> Option<Value> {
    let policy = declared_policy::embedded().ok()?;
    if !policy.rule_ids().any(|rule| rule == REFUSAL) {
        return None;
    }
    let problem = role_refusal.map_or_else(
        || DeclarationProblem::MissingHalt(event.halt.declared_tickets()),
        DeclarationProblem::Role,
    );
    if matches!(problem, DeclarationProblem::MissingHalt(_))
        && scoped_work
            .filter(|(declared, _)| !declared || policy.verified_merge_trigger_facts().is_none())
            .and_then(|(_, work)| verify_scoped_work(target, work).ok())
            .is_some_and(|scope| {
                !scope.is_empty() && scope.iter().all(|ticket| problem.covers(ticket))
            })
    {
        return None;
    }
    let mut scoped_intake = false;
    let result = record_verified_refusal(
        target,
        event,
        context,
        policy,
        deadline,
        &problem,
        &mut scoped_intake,
        stop,
    );
    match result {
        Ok(reason) => reason.map(block),
        Err(source) => {
            let decision = scoped_intake
                .then(|| stop_decision(policy, vec![], vec![], Some(source)))
                .transpose()
                .ok()
                .flatten();
            let reason = format!(
                "{} Protected due-ticket authority is unavailable. {source}.",
                problem.reason()
            );
            let row = event
                .halt
                .scoped_declaration_refusal_event(None, decision.as_ref(), &reason);
            let _ = halt::append_scoped_refusal(context, row.clone(), None);
            if scoped_intake && let Some(stop) = stop {
                stop.candidate(context, row);
            }
            Some(block(reason))
        }
    }
}

fn block(reason: String) -> Value {
    json!({"decision":"block","reason":reason})
}

fn stop_decision(
    policy: &Policy,
    scope: Vec<String>,
    due: Vec<String>,
    missing_source: Option<&str>,
) -> Result<Decision, &'static str> {
    let decision = policy
        .evaluate(&Input::Lane {
            facts: [
                ("lane_scoped_stop_intake_verified".into(), Some(true)),
                ("lane_stop_declaration_unusable".into(), Some(true)),
                (
                    "lane_stop_due_authority_unavailable".into(),
                    Some(missing_source.is_some()),
                ),
                (
                    "lane_stop_due_ticket_verified".into(),
                    Some(!due.is_empty()),
                ),
            ]
            .into(),
            scope,
            unbound_children: vec![],
            case_moves: BTreeMap::new(),
            missing_case_evidence: BTreeMap::new(),
            missing_halt: vec![],
            due_stop_tickets: due,
            missing_lane_source: missing_source.map(str::to_owned),
        })
        .map_err(|_| "pinned scoped Stop declaration rule is unavailable")?;
    let rule = if missing_source.is_some() {
        SOURCE_HOLD
    } else {
        REFUSAL
    };
    if decision.rule_id.as_deref() != Some(rule)
        || decision.effect.result != EffectResult::Hold
        || decision.effect.tracker_read != Some(TrackerRead::None)
        || decision.resolution != Resolution::Matched
    {
        return Err("pinned scoped Stop declaration result is inconsistent");
    }
    Ok(decision)
}

fn verify_scoped_work(target: &Target, work: &Snapshot) -> Result<Vec<String>, &'static str> {
    if work.version != relay_work_wire::SNAPSHOT_VERSION
        || !super::fresh_ms(crate::work_scope::now_ms(), work.observed_at_ms, 10_000)
        || work.binding.address != target.lane
        || work.binding.kind != "codex"
    {
        return Err("protected native lane binding is stale or unverified");
    }
    let scope = work
        .scope
        .as_ref()
        .ok_or("protected Relay lane scope is unavailable")?;
    relay_core::scope::validate_lane_scope(scope)
        .map_err(|_| "protected Relay lane scope is malformed")?;
    scope
        .refs
        .iter()
        .map(|reference| {
            if reference.kind != ScopeRefKind::Ticket
                || !crate::work_scope::is_ticket_identifier(&reference.id)
            {
                return Err("protected Relay lane scope does not contain exact ticket identities");
            }
            Ok(reference.id.to_ascii_uppercase())
        })
        .collect()
}

#[implements("FR-057-AC-26")]
fn record_verified_refusal(
    target: &Target,
    event: &Event,
    context: &Context<'_>,
    policy: &Policy,
    deadline: Instant,
    problem: &DeclarationProblem<'_>,
    scoped_intake: &mut bool,
    stop: Option<&attempt::Stop>,
) -> Result<Option<String>, &'static str> {
    let work = super::read_work_with_timeout(target, Some(event), READ_TIMEOUT)?;
    let scope = verify_scoped_work(target, &work)?;
    let (callback, declared) = lead_eval::lead_stop_caller(&target.program, &work.binding)?;
    let origin = awaiting_assignment::scoped_native_stop(target, &work, event, &callback)?;
    *scoped_intake = true;
    if let Some(stop) = stop {
        stop.verify(&event.session_id);
    }

    let settings = crate::settings_value().map_err(|_| "fleet settings unavailable")?;
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "protected program authority unavailable")?;
    let program = program
        .filter(|program| {
            program.name() == target.program && program.lane_addresses().contains(&target.lane)
        })
        .ok_or("target lane is not registered in the exact fleet program")?;

    let (prefix, mut connection) =
        halt::connect().map_err(|_| "protected Relay refusal journal unavailable")?;
    let relay_settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "protected Relay registration settings are unavailable")?;
    let mut relay = relay_core::Relay::connect(&relay_settings.url.value, READ_TIMEOUT)
        .map_err(|_| "protected Relay registration is unavailable")?
        .with_prefix(prefix.clone());
    let scope_versions = epochs::scope_versions_key(&prefix);
    let program_key = format!("{prefix}program:{}", target.program);
    redis::cmd("WATCH")
        .arg(&[
            format!("{prefix}lane:scope"),
            scope_versions.clone(),
            program_key.clone(),
            format!("{prefix}agents"),
        ])
        .exec(&mut connection)
        .map_err(|_| "protected Relay assignment fence unavailable")?;
    let assignment = epochs::read_assignment_revision(&work)
        .ok_or("protected Relay ticket assignment epoch is unavailable")?;
    let compare_relay = |connection: &mut redis::Connection, relay: &mut relay_core::Relay| {
        let current_revision: Option<u64> = redis::cmd("HGET")
            .arg(&program_key)
            .arg("revision")
            .query(connection)
            .map_err(|_| "protected Relay program revision is unavailable")?;
        if current_revision != Some(program.revision()) {
            return Err("protected Relay program revision changed before refusal recording");
        }
        let (revision, epochs) =
            epochs::read_scope_version(connection, &scope_versions, &target.lane)
                .map_err(|_| "protected Relay assignment revision is unavailable")?;
        if !assignment.matches_scope_version(revision.as_deref(), epochs.as_deref()) {
            return Err(
                "protected Relay assignment revision or ticket epoch changed before refusal recording",
            );
        }
        let fresh = super::read_work_with_timeout(target, Some(event), READ_TIMEOUT)?;
        verify_scoped_work(target, &fresh)?;
        if fresh.binding != work.binding || fresh.scope != work.scope {
            return Err(
                "protected Relay lane scope or native binding changed before refusal recording",
            );
        }
        let now = relay
            .relay_now_ms()
            .map_err(|_| "protected Relay clock is unavailable")?;
        let registered = relay
            .agents()
            .map_err(|_| "protected Relay registration is unavailable")?;
        if !super::declared_execution::native_registration_matches(
            &registered.registrations,
            &fresh.binding,
            now,
        ) {
            return Err("protected Relay native registration changed before refusal recording");
        }
        Ok(fresh)
    };
    let mut cases = CaseStore::existing_writer_for_fleet(&fleet)
        .map_err(|_| "protected case source is unavailable")?;
    cases.with_stop_refusal_projection(policy, &target.program, &work, &assignment, |projection| {
        if !projection.missing_tickets.is_empty() {
            return Err("protected case revision is unavailable for the current scope");
        }
        let due = declared_lane::due_stop_tickets(policy, &projection, declared, |ticket| {
            problem.covers(ticket)
        }).map_err(|_| "protected case obligation cannot be evaluated")?;
        if due.is_empty() && matches!(problem, DeclarationProblem::MissingHalt(_)) {
            return Ok(None);
        }
        let decision = if due.is_empty() {
            None
        } else {
            Some(stop_decision(policy, scope.clone(), due, None)?)
        };
        let fresh = compare_relay(&mut connection, &mut relay)?;
        if awaiting_assignment::scoped_native_stop(target, &fresh, event, &callback)? != origin
            || Instant::now() >= deadline
        {
            return Err("protected native Stop turn or rollout changed before refusal recording");
        }
        let tickets = projection.cases.iter().map(|case| {
            (case.ticket.as_str(), json!({
                "ticket_epoch_ms":case.assignment_epoch_ms, "case_id":case.case_id,
                "case_revision":case.revision,
            }))
        }).collect::<BTreeMap<_, _>>();
        let mut authority = json!({
            "scope_revision":assignment.revision, "since_ms":assignment.set_at_ms,
            "tickets":tickets, "ordered_scope":scope, "native_binding":work.binding,
        });
        let reason = if let Some(decision) = &decision {
            let ticket = decision.ticket.as_deref().ok_or("pinned rule returned no verified due ticket")?;
            if !tickets.contains_key(ticket) {
                return Err("selected due ticket has no protected case");
            }
            authority["ticket"] = json!(ticket);
            let failure = if problem.covers(ticket) {
                "The declared HALT cannot discharge the current protected closure obligation."
            } else {
                problem.reason()
            };
            declaration_reason(failure, ticket)
        } else {
            format!("{} The local assignment and case cut is verified. Its protected case records identify no verified due obligation.", problem.reason())
        };
        let row = event.halt.scoped_declaration_refusal_event(Some(authority), decision.as_ref(), &reason);
        match halt::append_scoped_refusal(context, row.clone(), Some((&prefix, &mut connection)))? {
            halt::RefusalAppend::Stored => {
                if let Some(stop) = stop {
                    stop.candidate(context, row);
                }
                Ok(Some(reason))
            }
            halt::RefusalAppend::ScopeChanged => Err(compare_relay(&mut connection, &mut relay)
                .err()
                .unwrap_or("a watched protected source changed before refusal recording")),
        }
    })
}

fn declaration_reason(failure: &str, ticket: &str) -> String {
    format!(
        "{failure} Due ticket {ticket}. Continue its recorded obligation. Once the authority verifies a Stop result, use these separate plain lines:\nROLE_STATE {{\"role\":\"code_lead\",\"state\":\"<verified role state>\",\"result\":\"<verified Stop result>\",\"next_move\":null}}\nHALT {{\"ticket\":\"{ticket}\",\"state\":\"<verified Stop disposition>\",\"<required evidence field>\":\"<verified evidence>\"}}\nReplace the placeholders and supply all evidence fields required by the verified HALT disposition."
    )
}
