// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Native entry points for the declared child lifecycle.

use std::io::Read;
use std::process::ExitCode;
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::{Value, json};

use super::{DeclareChildBindingArgs, Target, declared_child, epochs, native};
#[cfg(all(test, feature = "declared-lead-policy"))]
use crate::lead::declared_policy::{Decision, Input, Policy};
use crate::lead::declared_policy::{PolicyError, Resolution};

/// Persist exact plan/relay/native evidence after a fleet assignment commits.
pub(crate) fn record_case_assignment(
    fleet: &crate::fleet::FleetConfig,
    program: &crate::program_registry::ProgramDefinition,
    report: &crate::fleet::assign::AssignReport,
    recorded: &crate::plan::assign::Recorded,
) -> Result<(), String> {
    let policy = match crate::lead::declared_policy::embedded() {
        Ok(policy) => policy,
        Err(PolicyError::Unavailable) => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    let transitions = recorded.assignment_transitions().map_err(str::to_owned)?;
    let target = Target {
        program: program.name().to_owned(),
        lane: report.lane.clone(),
    };
    let work = super::read_work_with_timeout(&target, None, std::time::Duration::from_secs(15))
        .map_err(str::to_owned)?;
    let sample = native::case_sample(program.name(), &work, None)?;
    let now_ms = crate::work_scope::now_ms();
    if !sample.matches(&work, now_ms) || sample.unavailable().is_some() {
        return Err("post-commit native binding or assignment epoch is unavailable".into());
    }
    let assignment = epochs::read_assignment_revision(&work)
        .ok_or_else(|| "post-commit exact assignment epoch is unavailable".to_owned())?;
    let mut cases = crate::fleet::ledger::declared_cases::CaseStore::for_fleet(fleet)?;
    cases
        .record_assignment(
            policy,
            program.name(),
            report,
            &transitions,
            &work,
            &sample,
            &assignment,
            now_ms,
            program.revision(),
        )
        .map_err(str::to_owned)?;
    Ok(())
}

const INPUT_LIMIT: u64 = 64 * 1024;

#[cfg(test)]
mod wire_tests {
    use super::*;

    #[test]
    fn denied_pre_tool_call_uses_the_native_codex_hook_response() {
        assert_eq!(
            pre_tool_denial("declared assignment unavailable"),
            json!({"hookSpecificOutput": {
                "hookEventName":"PreToolUse",
                "permissionDecision":"deny",
                "permissionDecisionReason":"declared assignment unavailable"
            }})
        );
    }
}

/// The model-derived answers for each declared case and the lane-wide Stop.
#[cfg(all(test, feature = "declared-lead-policy"))]
#[derive(Debug)]
struct Evaluation {
    pub(crate) cases: Vec<Decision>,
    pub(crate) lane: Decision,
    /// Number of model fallback outcomes observed in this evaluation.
    pub(crate) on_unknown_events: u64,
    /// Number of lane-table fallback outcomes observed in this evaluation.
    pub(crate) lane_fallback_events: u64,
    /// Total fallback outcomes, for a compact summary.
    pub(crate) fallback_events: u64,
}

/// A readback of cumulative fallback telemetry; failures are visible without affecting a decision.
#[derive(Debug, Serialize)]
pub(crate) struct FallbackMetrics {
    pub(crate) on_unknown: Option<u64>,
    pub(crate) lane_fallback: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) telemetry_error: Option<&'static str>,
}

pub(crate) fn read_fallback_metrics(program: &str, lane: &str) -> FallbackMetrics {
    match fallback_counts(program, lane) {
        Ok((on_unknown, lane_fallback)) => FallbackMetrics {
            on_unknown: Some(on_unknown),
            lane_fallback: Some(lane_fallback),
            telemetry_error: None,
        },
        Err(reason) => FallbackMetrics {
            on_unknown: None,
            lane_fallback: None,
            telemetry_error: Some(reason),
        },
    }
}

/// Evaluate each ordered case before the lane table, preserving fallback outcomes even when an
/// independent case move wins lane priority.
#[cfg(all(test, feature = "declared-lead-policy"))]
fn evaluate(policy: &Policy, cases: &[Input], lane: &Input) -> Result<Evaluation, PolicyError> {
    if !matches!(lane, Input::Lane { .. })
        || cases
            .iter()
            .any(|input| !matches!(input, Input::Case { .. }))
    {
        return Err(PolicyError::InvalidInput(
            "declared lane evaluation requires ordered case inputs and one lane input",
        ));
    }
    let cases = cases
        .iter()
        .map(|input| policy.evaluate(input))
        .collect::<Result<Vec<_>, _>>()?;
    let lane = policy.evaluate(lane)?;
    let on_unknown_cases = cases
        .iter()
        .filter(|decision| decision.resolution == Resolution::OnUnknown)
        .count();
    let on_unknown_lane = if lane.resolution == Resolution::OnUnknown {
        1
    } else {
        0
    };
    let lane_fallback_events = if lane.resolution == Resolution::LaneFallback {
        1
    } else {
        0
    };
    let on_unknown_events = u64::try_from(on_unknown_cases)
        .unwrap_or(u64::MAX)
        .saturating_add(on_unknown_lane);
    let fallback_events = on_unknown_events.saturating_add(lane_fallback_events);
    Ok(Evaluation {
        cases,
        lane,
        on_unknown_events,
        lane_fallback_events,
        fallback_events,
    })
}

pub(crate) fn record_resolution_counts(
    program: &str,
    lane: &str,
    counts: &std::collections::BTreeMap<Resolution, u64>,
) -> Result<(), &'static str> {
    record_fallback_increments(
        program,
        lane,
        counts.get(&Resolution::OnUnknown).copied().unwrap_or(0),
        counts.get(&Resolution::LaneFallback).copied().unwrap_or(0),
    )
}

fn record_fallback_increments(
    program: &str,
    lane: &str,
    unknown_events: u64,
    lane_fallback_events: u64,
) -> Result<(), &'static str> {
    if unknown_events == 0 && lane_fallback_events == 0 {
        return Ok(());
    }
    let on_unknown =
        i64::try_from(unknown_events).map_err(|_| "fallback metric increment exceeds its bound")?;
    let lane_fallback = i64::try_from(lane_fallback_events)
        .map_err(|_| "fallback metric increment exceeds its bound")?;
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "declared lead telemetry unavailable")?;
    let timeout = std::time::Duration::from_millis(300);
    let mut connection = redis::Client::open(settings.url.value.as_str())
        .map_err(|_| "declared lead telemetry unavailable")?
        .get_connection_with_timeout(timeout)
        .map_err(|_| "declared lead telemetry unavailable")?;
    connection
        .set_read_timeout(Some(timeout))
        .map_err(|_| "declared lead telemetry unavailable")?;
    connection
        .set_write_timeout(Some(timeout))
        .map_err(|_| "declared lead telemetry unavailable")?;
    let key = metric_key(&settings.prefix.value, program, lane);
    let _: (i64, i64) = redis::cmd("EVAL")
        .arg("local a=redis.call('HINCRBY',KEYS[1],'on_unknown',ARGV[1]); local b=redis.call('HINCRBY',KEYS[1],'lane_fallback',ARGV[2]); return {a,b}")
        .arg(1)
        .arg(key)
        .arg(on_unknown)
        .arg(lane_fallback)
        .query(&mut connection)
        .map_err(|_| "declared lead telemetry unavailable")?;
    Ok(())
}

/// Reads the per-program/lane cumulative fallback count. An unavailable metric never changes the
/// caller's policy decision.
pub(crate) fn fallback_counts(program: &str, lane: &str) -> Result<(u64, u64), &'static str> {
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "declared lead telemetry unavailable")?;
    let timeout = std::time::Duration::from_millis(300);
    let mut connection = redis::Client::open(settings.url.value.as_str())
        .map_err(|_| "declared lead telemetry unavailable")?
        .get_connection_with_timeout(timeout)
        .map_err(|_| "declared lead telemetry unavailable")?;
    connection
        .set_read_timeout(Some(timeout))
        .map_err(|_| "declared lead telemetry unavailable")?;
    let key = metric_key(&settings.prefix.value, program, lane);
    let (on_unknown, lane_fallback): (Option<i64>, Option<i64>) = redis::cmd("HMGET")
        .arg(key)
        .arg("on_unknown")
        .arg("lane_fallback")
        .query(&mut connection)
        .map_err(|_| "declared lead telemetry unavailable")?;
    let decode = |value: Option<i64>| match value {
        None => Ok(0),
        Some(value) => u64::try_from(value).map_err(|_| "declared lead telemetry value is invalid"),
    };
    Ok((decode(on_unknown)?, decode(lane_fallback)?))
}

pub(crate) fn metric_key(prefix: &str, program: &str, lane: &str) -> String {
    use sha2::{Digest, Sha256};
    let program_digest = Sha256::digest(program.to_ascii_lowercase().as_bytes());
    let lane_digest = Sha256::digest(lane.to_ascii_lowercase().as_bytes());
    let encode = |bytes: &[u8]| {
        use std::fmt::Write;
        let mut output = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            let _ = write!(output, "{byte:02x}");
        }
        output
    };
    format!(
        "{prefix}declared-lead:v1:{}:{}:fallbacks",
        encode(&program_digest),
        encode(&lane_digest)
    )
}

fn input() -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(INPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "native hook input unavailable")?;
    if bytes.len() as u64 > INPUT_LIMIT {
        return Err("native hook input exceeds its bound");
    }
    Ok(bytes)
}

fn interactive_repair_assignment(
    target: &Target,
) -> Result<(relay_work_wire::Snapshot, epochs::Epochs), &'static str> {
    let (_, caller) = crate::fleet::live::relay_time_and_caller(std::time::Duration::from_secs(1))
        .map_err(|_| "native caller identity unavailable")?;
    if caller
        .as_deref()
        .is_none_or(|caller| !caller.eq_ignore_ascii_case(&target.lane))
    {
        return Err("declared child dispatch requires the genuine target-lane caller");
    }
    let work = current_lane_assignment(target)?;
    crate::agents::lead_eval::child_dispatch_granted(&target.program, &work.binding)
        .map_err(|_| "declared child dispatch is not granted by the exact native role manifest")?;
    let epoch = assignment_epoch(&work)?;
    Ok((work, epoch))
}

fn current_lane_assignment(target: &Target) -> Result<relay_work_wire::Snapshot, &'static str> {
    let caller_raw = crate::agents::run_with_output_limit(
        std::process::Command::new("agent-msg").args(["work", "snapshot"]),
        None,
        std::time::Duration::from_secs(2),
        1024 * 1024,
    )
    .map_err(|_| "current caller work snapshot unavailable")?;
    let caller_work: relay_work_wire::Snapshot =
        serde_json::from_str(&caller_raw).map_err(|_| "current caller work snapshot invalid")?;
    if caller_work.version != relay_work_wire::SNAPSHOT_VERSION
        || !crate::lead::fresh_ms(
            crate::work_scope::now_ms(),
            caller_work.observed_at_ms,
            super::REPORT_AGE_MS,
        )
        || !caller_work
            .binding
            .address
            .eq_ignore_ascii_case(&target.lane)
    {
        return Err("current caller is not the exact fresh target-lane binding");
    }
    let work = super::read_work(target, None)?;
    if work.binding != caller_work.binding || work.scope != caller_work.scope {
        return Err("target assignment differs from the genuine caller work snapshot");
    }
    Ok(work)
}

fn assignment_epoch(work: &relay_work_wire::Snapshot) -> Result<epochs::Epochs, &'static str> {
    let epoch = epochs::Epochs::read(work).ok_or("declared child assignment epoch unavailable")?;
    if epoch.assignment_revision(work).is_none() {
        return Err("declared child assignment revision is incomplete");
    }
    Ok(epoch)
}

#[implements("FR-057-AC-24")]
fn native_callback_binding(
    target: &Target,
) -> Result<
    (
        relay_work_wire::Snapshot,
        crate::agents::lead_eval::NativeChildHookCaller,
    ),
    &'static str,
> {
    use relay_core::config::{CoreFlags, load_core};

    let settings = load_core(CoreFlags::default())
        .map_err(|_| "native callback relay settings unavailable")?;
    let address: relay_core::Address = target
        .lane
        .parse()
        .map_err(|_| "native callback requires an exact target lane")?;
    if address.server() != settings.machine.value.as_str()
        || address.tab().is_none()
        || address.pane().is_some()
    {
        return Err("native callback requires an exact local target lane");
    }
    let work = current_lane_assignment(target)?;
    let callback = crate::agents::lead_eval::child_hook_caller(&target.program, &work.binding)?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_secs(1))
        .map_err(|_| "native callback relay registry unavailable")?
        .with_prefix(settings.prefix.value);
    let registrations = relay
        .agents()
        .map_err(|_| "native callback relay registry unavailable")?
        .registrations;
    let now_ms = relay
        .lane_lists()
        .map_err(|_| "native callback relay clock unavailable")?
        .now_ms;
    if !native_registration_matches(&registrations, &work.binding, now_ms) {
        return Err("native callback has no exact fresh relay registration");
    }
    callback.check_current()?;
    Ok((work, callback))
}

pub(super) fn native_registration_matches(
    registrations: &[relay_core::Registration],
    binding: &relay_work_wire::Binding,
    now_ms: i64,
) -> bool {
    crate::relay_identity::verified_registration(registrations, &binding.address, now_ms)
        .is_some_and(|registration| {
            registration.machine.as_str() == binding.machine
                && registration.kind == binding.kind
                && registration
                    .session_id
                    .as_ref()
                    .map(|session| session.as_str())
                    == Some(binding.session.as_str())
                && registration.herdr_pane.as_ref().map(|pane| pane.as_str())
                    == Some(binding.pane.as_str())
        })
}

fn unsupported_child_operation(phase: Option<&str>, tool: Option<&str>) -> Option<&'static str> {
    if phase != Some("PreToolUse") {
        return None;
    }
    match tool {
        Some("multi_agent_v1resume_agent") => Some("declared child resume is not authorized"),
        Some("multi_agent_v1send_input") => Some("declared child input is not authorized"),
        _ => None,
    }
}

#[implements("FR-057-AC-30")]
pub(super) fn child_hook(target: Target) -> ExitCode {
    let raw = match input() {
        Ok(raw) => raw,
        Err(reason) => {
            println!("{}", pre_tool_denial(reason));
            return ExitCode::SUCCESS;
        }
    };
    let header = serde_json::from_slice::<Value>(&raw).ok();
    let phase = header
        .as_ref()
        .and_then(|event| event["hook_event_name"].as_str());
    let tool = header
        .as_ref()
        .and_then(|event| event["tool_name"].as_str());
    let result = native_callback_binding(&target)
        .map_err(str::to_owned)
        .and_then(|(work, callback)| {
            if phase == Some("SessionStart") {
                return declared_child::coverage::session_start(
                    &target.program,
                    &work,
                    &callback,
                    &raw,
                );
            }
            if let Some(reason) = unsupported_child_operation(phase, tool) {
                return Err(reason.into());
            }
            let epoch = assignment_epoch(&work).ok();
            declared_child::callback::handle(
                &target.program,
                &work,
                epoch.as_ref(),
                &callback,
                &raw,
            )
        });
    match (phase, result) {
        (Some("SessionStart"), Ok(())) => ExitCode::SUCCESS,
        (Some("SessionStart"), Err(reason)) => {
            eprintln!("Declared child coverage refused. {reason}");
            ExitCode::FAILURE
        }
        (Some("PreToolUse"), Ok(_)) | (Some("PostToolUse"), Ok(_)) => {
            println!("{}", json!({}));
            ExitCode::SUCCESS
        }
        (Some("PreToolUse"), Err(reason)) | (None, Err(reason)) => {
            println!("{}", pre_tool_denial(&reason));
            ExitCode::SUCCESS
        }
        (Some("PostToolUse"), Err(reason)) => {
            eprintln!("declared child binding was not committed: {reason}");
            println!("{}", json!({}));
            ExitCode::SUCCESS
        }
        (_, Ok(_)) => {
            eprintln!("declared child hook received an unsupported native event");
            println!("{}", json!({}));
            ExitCode::SUCCESS
        }
        (_, Err(reason)) => {
            eprintln!("declared child hook refused an unsupported native event: {reason}");
            println!("{}", json!({}));
            ExitCode::SUCCESS
        }
    }
}

fn pre_tool_denial(reason: &str) -> serde_json::Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason
        }
    })
}

pub(super) fn declare_child_binding(args: DeclareChildBindingArgs) -> ExitCode {
    let result = (|| {
        let raw = input()?;
        let (work, epoch) = interactive_repair_assignment(&Target {
            program: args.program.clone(),
            lane: args.lane.clone(),
        })?;
        let sample = native::observe(&work, true, false, None)
            .ok_or("live native child inventory unavailable")?;
        if !sample.matches(&work, crate::work_scope::now_ms()) {
            return Err("live native child inventory does not match the exact lane binding");
        }
        declared_child::repair(
            &args.program,
            &work,
            &epoch,
            &args.child_id,
            std::str::from_utf8(&raw).map_err(|_| "child binding envelope is not UTF-8")?,
            &sample,
            crate::work_scope::now_ms(),
        )
    })();
    match result {
        Ok(binding) => {
            println!("{}", json!({"status":"BOUND","child_id":binding.child_id}));
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"UNKNOWN","reason":reason}));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod child_hook_tests {
    use ix_trace_rs::trace;

    use super::unsupported_child_operation;

    #[test]
    #[trace("FR-057-AC-30")]
    fn undeclared_child_effects_are_refused_at_pre_only() {
        let pre = Some("PreToolUse");
        let post = Some("PostToolUse");
        let resume = Some("multi_agent_v1resume_agent");
        let input = Some("multi_agent_v1send_input");
        assert_eq!(
            unsupported_child_operation(pre, resume),
            Some("declared child resume is not authorized")
        );
        assert_eq!(
            unsupported_child_operation(pre, input),
            Some("declared child input is not authorized")
        );
        assert_eq!(unsupported_child_operation(post, resume), None);
        assert_eq!(unsupported_child_operation(pre, Some("spawn_agent")), None);
        assert_eq!(
            unsupported_child_operation(pre, Some("multi_agent_v1close_agent")),
            None
        );
    }
}

#[cfg(all(test, feature = "declared-lead-policy"))]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::lead::declared_policy::Facts;

    #[test]
    fn unknown_case_is_counted_even_when_an_independent_case_move_wins() {
        let policy = crate::lead::declared_policy::embedded().expect("release policy");
        let unknown = Input::Case {
            state: "Ready".into(),
            facts: Facts::new(),
            triggers: Facts::new(),
        };
        let mut facts = Facts::new();
        facts.insert("merge_verified".into(), Some(true));
        facts.insert("guard:CloseAfterMerge".into(), Some(true));
        let mut triggers = Facts::new();
        triggers.insert("close".into(), Some(true));
        let merged = Input::Case {
            state: "Merged".into(),
            facts,
            triggers,
        };
        let mut lane_facts = Facts::new();
        lane_facts.insert("lane_authority_verified".into(), Some(true));
        lane_facts.insert("lane_authority_missing".into(), Some(false));
        lane_facts.insert("independent_case_move_available".into(), Some(true));
        lane_facts.insert("live_child_unbound".into(), Some(false));
        let lane = Input::Lane {
            facts: lane_facts,
            scope: vec!["SWM-1389".into(), "SWM-1388".into()],
            unbound_children: Vec::new(),
            case_moves: BTreeMap::from([("SWM-1388".into(), vec!["close".into()])]),
            missing_case_evidence: BTreeMap::new(),
            missing_halt: Vec::new(),
            due_stop_tickets: Vec::new(),
            missing_lane_source: None,
        };

        let evaluated = evaluate(policy, &[unknown, merged], &lane).unwrap();

        assert_eq!(evaluated.cases[0].resolution, Resolution::OnUnknown);
        assert_eq!(evaluated.lane.ticket.as_deref(), Some("SWM-1388"));
        assert_eq!(evaluated.lane.effect.operation.as_deref(), Some("close"));
        assert_eq!(evaluated.on_unknown_events, 1);
        assert_eq!(evaluated.lane_fallback_events, 0);
        assert_eq!(evaluated.fallback_events, 1);
    }

    #[test]
    fn verified_empty_scope_can_be_allowed() {
        let policy = crate::lead::declared_policy::embedded().expect("release policy");
        let facts = Facts::from([
            ("lane_authority_verified".into(), Some(true)),
            ("lane_authority_missing".into(), Some(false)),
            ("live_child_inventory_verified".into(), Some(true)),
            ("live_child_unbound".into(), Some(false)),
            ("all_case_dispositions_valid".into(), Some(true)),
            ("exact_halt_evidence_verified".into(), Some(true)),
        ]);
        let lane = Input::Lane {
            facts,
            scope: Vec::new(),
            unbound_children: Vec::new(),
            case_moves: BTreeMap::new(),
            missing_case_evidence: BTreeMap::new(),
            missing_halt: Vec::new(),
            due_stop_tickets: Vec::new(),
            missing_lane_source: None,
        };

        let evaluated = evaluate(policy, &[], &lane).unwrap();

        assert_eq!(
            evaluated.lane.effect.result,
            crate::lead::declared_policy::EffectResult::Allow
        );
        assert_eq!(evaluated.fallback_events, 0);
    }
}
