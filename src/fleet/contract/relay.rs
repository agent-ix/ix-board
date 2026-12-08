// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Relay records: activity events and registrations, decoded through the relay-core types.
//!
//! A record that does not decode is one `relay_record_decode` violation; decodable records are
//! unaffected.

use std::time::Duration;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Rule, Violation};
use crate::fleet::{HookEvent, HookKind, RawEvent};

/// Decodes one stored activity event.
///
/// # Errors
/// `relay_record_decode` naming the event's position.
#[implements("FR-053-AC-10", "FR-034-AC-46")]
pub fn event(json: &str, position: usize) -> Result<RawEvent, Violation> {
    let decode = || {
        Violation::new(
            Rule::RelayRecordDecode,
            &format!("activity event {position} does not decode"),
        )
    };
    let value: serde_json::Value = serde_json::from_str(json).map_err(|_| decode())?;
    let kind = value
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .and_then(HookKind::parse)
        .ok_or_else(decode)?;
    let addr = value
        .get("addr")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(decode)?;
    let server_ms = value
        .get("server_ms")
        .and_then(serde_json::Value::as_i64)
        .ok_or_else(decode)?;
    // A turn that ended on a question to the user is its own kind: the lane waits on a human.
    let kind = if kind == HookKind::Stop
        && value.get("last_class").and_then(serde_json::Value::as_str) == Some("question")
    {
        HookKind::Question
    } else {
        kind
    };
    Ok(RawEvent {
        addr: addr.to_owned(),
        transcript_id: value
            .get("session")
            .and_then(serde_json::Value::as_str)
            .filter(|session| !session.trim().is_empty())
            .map(str::to_owned),
        session_role: (kind == HookKind::SessionStart)
            .then(|| value.get("role").and_then(serde_json::Value::as_str))
            .flatten()
            .filter(|role| !role.trim().is_empty())
            .map(str::to_owned),
        event: HookEvent { server_ms, kind },
    })
}

/// Decodes the observed-ticket fields carried alongside a relay activity event.
///
/// A valid event without either observed-ticket field is not an observed ticket.
#[implements("FR-053-AC-1", "FR-053-AC-10")]
pub fn observed_event(
    json: &str,
    position: usize,
) -> Result<Option<(String, crate::fleet::observed::ObservedEvent)>, Violation> {
    let raw = event(json, position)?;
    let value: serde_json::Value = serde_json::from_str(json).map_err(|_| {
        Violation::new(
            Rule::RelayRecordDecode,
            &format!("activity event {position} does not decode"),
        )
    })?;
    let cwd = value.get("cwd").and_then(serde_json::Value::as_str);
    let branch = value.get("branch").and_then(serde_json::Value::as_str);
    if cwd.is_none() && branch.is_none() {
        return Ok(None);
    }
    Ok(Some((
        raw.addr,
        crate::fleet::observed::ObservedEvent {
            server_ms: raw.event.server_ms,
            cwd: cwd.unwrap_or_default().to_owned(),
            branch: branch.unwrap_or_default().to_owned(),
            session: value
                .get("session")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
    )))
}

/// Contract summary of one relay read.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelaySummary {
    /// Activity events read.
    pub events: usize,
    /// Registrations that decoded.
    pub registrations: usize,
    /// One violation per record that did not decode.
    pub violations: Vec<Violation>,
}

/// Checks activity events and registration skips.
#[implements("FR-053-AC-10")]
pub fn check(
    events: &[String],
    registrations: usize,
    skipped: &[(String, String)],
) -> RelaySummary {
    let mut summary = RelaySummary {
        events: events.len(),
        registrations,
        ..RelaySummary::default()
    };
    for (position, json) in events.iter().enumerate() {
        if let Err(violation) = event(json, position) {
            summary.violations.push(violation);
        }
    }
    for (field, error) in skipped {
        summary.violations.push(Violation::new(
            Rule::RelayRecordDecode,
            &format!("registration {field}: {error}"),
        ));
    }
    summary
}

/// Reads the relay's activity stream and registrations and checks them.
///
/// # Errors
/// The relay configuration, connection or read failure, as text.
#[implements("FR-053-AC-10", "FR-053-AC-9")]
pub fn read(timeout: Duration) -> Result<RelaySummary, String> {
    use relay_core::config::{CoreFlags, load_core};
    let settings = load_core(CoreFlags::default()).map_err(|e| e.to_string())?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, timeout)
        .map_err(|e| format!("relay connect: {e}"))?
        .with_prefix(settings.prefix.value.clone());
    let agents = relay
        .agents()
        .map_err(|e| format!("relay registrations: {e}"))?;
    let events = relay
        .activity_events(relay_core::ACTIVITY_MAX_EVENTS)
        .map_err(|e| format!("relay activity stream: {e}"))?;
    let skipped = agents
        .skipped
        .iter()
        .map(|skip| (skip.field.clone(), skip.error.to_string()))
        .collect::<Vec<_>>();
    Ok(check(&events, agents.registrations.len(), &skipped))
}
