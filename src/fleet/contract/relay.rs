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
use crate::fleet::{RawEvent, parse_event};

/// Decodes one stored activity event.
///
/// # Errors
/// `relay_record_decode` naming the event's position.
#[implements("FR-053-AC-10")]
pub fn event(json: &str, position: usize) -> Result<RawEvent, Violation> {
    parse_event(json).ok_or_else(|| {
        Violation::new(
            Rule::RelayRecordDecode,
            &format!("activity event {position} does not decode"),
        )
    })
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
pub fn check(events: &[String], registrations: usize, skipped: &[(String, String)]) -> RelaySummary {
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
    let agents = relay.agents().map_err(|e| format!("relay registrations: {e}"))?;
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
