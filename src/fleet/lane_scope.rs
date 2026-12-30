// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The one place ix-board reads and writes lane scopes in the relay (FR-055). Every other module
//! takes a [`Scope`] or the ticket lists derived from it, so the relay surface stays here.

use std::collections::BTreeMap;

use crate::work_scope::Scope;
use ix_trace_rs::implements;
use relay_core::Relay;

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
    Ok(relay
        .lane_scopes()
        .map_err(|error| format!("relay lane scopes: {error}"))?
        .into_iter()
        .map(|(lane, scope)| (lane.to_lowercase(), Scope::from(scope)))
        .collect())
}

/// Lane scopes read with each record decided on its own.
#[derive(Clone, Debug, Default)]
pub struct ScopeRead {
    /// Every scope that was read, keyed by lower-case lane address.
    pub scopes: BTreeMap<String, Scope>,
    /// Lanes whose record could not be read, with why. Their ownership is unknown, not empty.
    pub unread: BTreeMap<String, String>,
}

/// Every lane scope, with one unreadable record costing only its own lane: when the whole read
/// fails, each listed and registered lane's record is read by itself.
///
/// # Errors
///
/// The whole read failed and no lane could be read by itself.
#[implements("FR-034-AC-54")]
pub fn read_isolated(relay: &mut Relay) -> Result<ScopeRead, String> {
    let whole = match read_all(relay) {
        Ok(scopes) => {
            return Ok(ScopeRead {
                scopes,
                unread: BTreeMap::new(),
            });
        }
        Err(error) => error,
    };
    let (Ok(lists), Ok(agents)) = (relay.lane_lists(), relay.agents()) else {
        return Err(whole);
    };
    let registered: Vec<String> = agents
        .registrations
        .iter()
        .filter_map(|registration| registration.full_address())
        .map(|address| address.to_string())
        .collect();
    let mut read = ScopeRead::default();
    let mut answered = false;
    for lane in relay_core::fleet::fleet_registry(&lists.lists, &registered, lists.now_ms) {
        match self::read(relay, &lane.address) {
            Ok(scope) => {
                answered = true;
                if let Some(scope) = scope {
                    read.scopes.insert(lane.address.to_lowercase(), scope);
                }
            }
            Err(error) => {
                read.unread.insert(lane.address.to_lowercase(), error);
            }
        }
    }
    if answered { Ok(read) } else { Err(whole) }
}

/// One lane's scope.
///
/// # Errors
///
/// The relay could not be read.
pub fn read(relay: &mut Relay, lane: &str) -> Result<Option<Scope>, String> {
    relay
        .lane_scope(lane)
        .map(|scope| scope.map(Scope::from))
        .map_err(|error| format!("relay lane scope: {error}"))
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

/// Read one scope and its revision, including the revision of a cleared lane.
///
/// # Errors
/// The relay could not be read.
#[implements("FR-055-AC-14")]
pub fn read_versioned(relay: &mut Relay, lane: &str) -> Result<(Option<Scope>, u64), String> {
    relay
        .lane_scope_versioned(lane)
        .map(|(scope, revision)| (scope.map(Scope::from), revision))
        .map_err(|error| format!("relay lane scope: {error}"))
}

/// Writes a lane scope; the relay stamps `set_at_ms` and returns the stored scope.
///
/// # Errors
///
/// The scope is not valid or the relay refused the write.
#[implements("FR-055-AC-3", "FR-055-AC-11")]
#[implements("FR-055-AC-14")]
pub fn write(
    relay: &mut Relay,
    lane: &str,
    scope: &Scope,
    expected_revision: u64,
) -> Result<Scope, String> {
    relay
        .set_lane_scope(lane, &scope.into(), expected_revision)
        .map(Scope::from)
        .map_err(|error| format!("relay lane scope write: {error}"))
}

/// Removes a lane scope; `false` when the lane had none.
///
/// # Errors
///
/// The relay refused the write.
#[implements("FR-055-AC-3")]
#[implements("FR-055-AC-14")]
pub fn clear(relay: &mut Relay, lane: &str, expected_revision: u64) -> Result<bool, String> {
    relay
        .clear_lane_scope(lane, expected_revision)
        .map_err(|error| format!("relay lane scope clear: {error}"))
}
