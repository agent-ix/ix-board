// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The one place ix-board reads and writes lane scopes in the relay (FR-055). Every other module
//! takes a [`Scope`] or the ticket lists derived from it, so the relay surface stays here.

use std::collections::BTreeMap;
use std::time::Duration;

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
    crate::source::operation::Port::LaneRead.admit()?;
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

/// Where the relay holds its records: what reading the scope records one by one needs beyond
/// the relay connection, which gives no access to a record it cannot decode.
#[derive(Clone, Debug)]
pub struct ScopeStore {
    url: String,
    prefix: String,
}

impl ScopeStore {
    /// The store at `url` under the relay key `prefix`.
    #[must_use]
    pub fn new(url: impl Into<String>, prefix: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            prefix: prefix.into(),
        }
    }

    /// The store named by the standard ix-relay settings.
    ///
    /// # Errors
    ///
    /// The settings cannot be read.
    pub fn configured() -> Result<Self, String> {
        let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
            .map_err(|error| error.to_string())?;
        Ok(Self::new(
            settings.url.value.clone(),
            settings.prefix.value.clone(),
        ))
    }

    /// Every record of the scope hash, undecoded, in one read.
    #[implements("FR-034-AC-54")]
    fn records(&self, timeout: Duration) -> redis::RedisResult<Vec<(Vec<u8>, Vec<u8>)>> {
        let mut connection =
            redis::Client::open(self.url.as_str())?.get_connection_with_timeout(timeout)?;
        connection.set_read_timeout(Some(timeout))?;
        connection.set_write_timeout(Some(timeout))?;
        redis::cmd("HGETALL")
            .arg(format!("{}lane:scope", self.prefix))
            .query(&mut connection)
    }
}

/// Every lane scope, with one record that does not decode costing only its own lane: when the
/// whole read fails to decode, the records are read once more and each is decoded on its own.
/// Every lane the relay holds a record for is then either read or named unread.
///
/// # Errors
///
/// The relay could not be read. A timeout or any failure other than a record that does not
/// decode is not retried.
#[implements("FR-034-AC-54")]
pub fn read_isolated(
    relay: &mut Relay,
    store: &ScopeStore,
    timeout: Duration,
) -> Result<ScopeRead, String> {
    crate::source::operation::Port::LaneRead.admit()?;
    let whole = match relay.lane_scopes() {
        Ok(scopes) => {
            return Ok(ScopeRead {
                scopes: scopes
                    .into_iter()
                    .map(|(lane, scope)| (lane.to_lowercase(), Scope::from(scope)))
                    .collect(),
                unread: BTreeMap::new(),
            });
        }
        Err(error @ relay_core::Error::Decode { .. }) => format!("relay lane scopes: {error}"),
        Err(error) => return Err(format!("relay lane scopes: {error}")),
    };
    let records = store
        .records(timeout)
        .map_err(|error| format!("{whole}; reading the records one by one: {error}"))?;
    if records.is_empty() {
        return Err(whole);
    }
    let mut read = ScopeRead::default();
    for (lane, record) in records {
        let lane = String::from_utf8_lossy(&lane).to_lowercase();
        match serde_json::from_slice::<relay_core::LaneScope>(&record) {
            Ok(scope) => {
                read.scopes.insert(lane, Scope::from(scope));
            }
            Err(error) => {
                read.unread.insert(
                    lane,
                    format!("relay lane scope: record did not decode: {error}"),
                );
            }
        }
    }
    Ok(read)
}

/// One lane's scope.
///
/// # Errors
///
/// The relay could not be read.
pub fn read(relay: &mut Relay, lane: &str) -> Result<Option<Scope>, String> {
    crate::source::operation::Port::LaneRead.admit()?;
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
    crate::source::operation::Port::LaneRead.admit()?;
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
    crate::source::operation::Port::LaneWrite.admit()?;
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
    crate::source::operation::Port::LaneClear.admit()?;
    relay
        .clear_lane_scope(lane, expected_revision)
        .map_err(|error| format!("relay lane scope clear: {error}"))
}
