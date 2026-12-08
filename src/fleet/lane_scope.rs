// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The one place ix-board reads and writes lane scopes in the relay (FR-055). Every other module
//! takes a [`Scope`] or the ticket lists derived from it, so the relay surface stays here.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use relay_core::Relay;
use relay_core::assignment::{AssignWrite, AssignWriter, AssignedTicket};

use crate::work_scope::{Scope, ScopeRef, ScopeRefKind, rfc3339};

/// Connects to the relay named by the standard ix-relay settings.
///
/// # Errors
///
/// The settings cannot be read or the relay cannot be reached.
pub fn connect(timeout: std::time::Duration) -> Result<Relay, String> {
    let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
        .map_err(|error| error.to_string())?;
    Ok(Relay::connect(&settings.url.value, timeout)
        .map_err(|error| format!("relay connect: {error}"))?
        .with_prefix(settings.prefix.value.clone()))
}

/// Every lane scope the relay holds, keyed by lower-case lane address.
///
/// # Errors
///
/// The relay could not be read.
#[implements("FR-055-AC-6")]
pub fn read_all(relay: &mut Relay) -> Result<BTreeMap<String, Scope>, String> {
    let lists = relay
        .assignments()
        .map_err(|error| format!("relay lane scopes: {error}"))?;
    Ok(lists
        .into_iter()
        .map(|list| {
            let refs = list
                .tickets
                .into_iter()
                .map(|ticket| ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: if ticket.id.trim().is_empty() {
                        ticket.reference
                    } else {
                        ticket.id
                    },
                    label: None,
                })
                .collect();
            let scope = Scope {
                description: None,
                set_by: String::new(),
                set_at: rfc3339(list.written_at_ms),
                refs,
            };
            (list.lane.to_lowercase(), scope)
        })
        .collect())
}

/// One lane's scope.
///
/// # Errors
///
/// The relay could not be read.
pub fn read(relay: &mut Relay, lane: &str) -> Result<Option<Scope>, String> {
    Ok(read_all(relay)?.remove(&lane.to_lowercase()))
}

/// The explicit ticket references of every lane scope: the tickets reserved to each lane, in
/// order, keyed by lower-case lane address.
#[must_use]
#[implements("FR-055-AC-6")]
pub fn ticket_lists(scopes: &BTreeMap<String, Scope>) -> BTreeMap<String, Vec<String>> {
    scopes
        .iter()
        .map(|(lane, scope)| (lane.clone(), scope.tickets()))
        .collect()
}

/// Reads the relay and returns [`ticket_lists`].
///
/// # Errors
///
/// The relay could not be read.
pub fn read_ticket_lists(relay: &mut Relay) -> Result<BTreeMap<String, Vec<String>>, String> {
    read_all(relay).map(|scopes| ticket_lists(&scopes))
}

/// Writes a lane scope as the orchestrator assignment of `writer`.
///
/// # Errors
///
/// The relay refused the write.
#[implements("FR-055-AC-11")]
pub fn assign(
    relay: &mut Relay,
    writer: &AssignWriter,
    lane: &str,
    scope: &Scope,
) -> Result<u64, String> {
    let tickets = scope
        .tickets()
        .into_iter()
        .map(|id| AssignedTicket {
            reference: id.clone(),
            id,
        })
        .collect();
    relay
        .assign(writer, lane, &AssignWrite::Set(tickets))
        .map(|list| list.version)
        .map_err(|error| error.to_string())
}

/// Writes a lane scope set by the lane or an operator.
///
/// # Errors
///
/// The relay refused the write.
pub fn write(relay: &mut Relay, lane: &str, scope: &Scope) -> Result<(), String> {
    let _ = (relay, lane, scope);
    Err(UNSUPPORTED.to_owned())
}

/// Removes a lane scope.
///
/// # Errors
///
/// The relay refused the write.
pub fn clear(relay: &mut Relay, lane: &str) -> Result<(), String> {
    let _ = (relay, lane);
    Err(UNSUPPORTED.to_owned())
}

const UNSUPPORTED: &str = "this relay-core has no lane scope writes";
