// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Live readers: relay Redis through relay-core, Prometheus over its HTTP API, and the transport
//! receipt reader.

use super::SourceError;
use super::lane_scope::ScopeStore;
use super::ledger::{Ledger, resolve_path};
use super::report::{
    HostSeries, ProbeReading, RegInfo, RelayConfig, RelaySnapshot, SeriesSource, parse_event,
};
use super::tick::TickSettings;
use super::{FleetConfig, FleetReport};
use ix_trace_rs::implements;
use relay_core::config::{CoreFlags, load_core};
use relay_core::receipts::{
    RECEIPT_EVENT_CAP, RECEIPT_PAGE_CAP, ReceiptCoverageReason, ReceiptEvent, ReceiptExport,
};
use relay_core::{ACTIVITY_MAX_EVENTS, Address, Relay};
use std::time::{Duration, Instant};

/// Maximum number of relay activity stream entries consumed by one session-turn ledger pass.
pub const SESSION_TURN_PAGE_SIZE: usize = 500;

/// One Redis stream entry returned for incremental session-turn ingestion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionTurnStreamEntry {
    /// Monotonic Redis stream ID (`milliseconds-sequence`).
    pub id: String,
    /// Relay-authored activity event JSON.
    pub event_json: Option<String>,
}

/// A bounded page of stream entries and the oldest currently retained entry ID.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SessionTurnStreamPage {
    /// Entries after the durable cursor, in ascending Redis stream order.
    pub entries: Vec<SessionTurnStreamEntry>,
    /// Oldest event currently present in the capped stream, when any.
    pub oldest_available_id: Option<String>,
}

#[implements("FR-039-AC-14")]
/// Reads one bounded page after `cursor` from the relay activity stream.
///
/// The public relay API exposes a newest-N snapshot, not stream IDs or cursor pagination. This
/// reader uses Redis' stable XRANGE stream API and the prefix resolved by relay-core so the ledger
/// can persist a loss-detectable position without requesting the capped snapshot repeatedly.
///
/// # Errors
/// Returns a source error for relay configuration, Redis connection, or command failures.
pub fn read_session_turn_page(
    cursor: Option<(i64, i64)>,
    timeout: Duration,
) -> Result<SessionTurnStreamPage, SourceError> {
    use redis::streams::StreamRangeReply;

    let settings = relay_core::config::load_core(CoreFlags::default())
        .map_err(|error| SourceError(format!("relay configuration: {error}")))?;
    let client = redis::Client::open(settings.url.value.as_str())
        .map_err(|error| SourceError(format!("relay activity client: {error}")))?;
    let mut connection = client
        .get_connection_with_timeout(timeout)
        .map_err(|error| SourceError(format!("relay activity connect: {error}")))?;
    connection
        .set_read_timeout(Some(timeout))
        .map_err(|error| SourceError(format!("relay activity read timeout: {error}")))?;
    connection
        .set_write_timeout(Some(timeout))
        .map_err(|error| SourceError(format!("relay activity write timeout: {error}")))?;
    let key = format!("{}activity", settings.prefix.value);
    let oldest: StreamRangeReply = redis::cmd("XRANGE")
        .arg(&key)
        .arg("-")
        .arg("+")
        .arg("COUNT")
        .arg(1)
        .query(&mut connection)
        .map_err(|error| SourceError(format!("relay activity oldest entry: {error}")))?;
    let oldest_available_id = oldest.ids.first().map(|entry| entry.id.clone());
    let start = cursor.map_or_else(
        || "-".to_owned(),
        |(milliseconds, sequence)| format!("({milliseconds}-{sequence}"),
    );
    let page: StreamRangeReply = redis::cmd("XRANGE")
        .arg(&key)
        .arg(start)
        .arg("+")
        .arg("COUNT")
        .arg(SESSION_TURN_PAGE_SIZE)
        .query(&mut connection)
        .map_err(|error| SourceError(format!("relay activity page: {error}")))?;
    let entries = page
        .ids
        .into_iter()
        .map(|entry| {
            let event_json = entry.get::<String>("event");
            SessionTurnStreamEntry {
                id: entry.id,
                event_json,
            }
        })
        .collect();
    Ok(SessionTurnStreamPage {
        entries,
        oldest_available_id,
    })
}

/// Reads and commits one bounded relay activity page to the session-turn ledger.
///
/// The stream position and prompt rows share one SQLite transaction, so a crash cannot advance
/// the cursor past rows that were not committed. Historical coverage begins at the oldest event
/// available when this cursor is first installed and is exposed by
/// `session_turn_stream_coverage`.
pub fn record_session_turn_page(
    config: &FleetConfig,
    settings: &TickSettings,
    role_observations: &[super::RawEvent],
    report: &mut FleetReport,
) {
    let result = (|| -> Result<(), String> {
        let path = resolve_path(config).map_err(|error| error.to_string())?;
        let mut ledger = Ledger::open(&path, config).map_err(|error| error.to_string())?;
        let cursor = ledger.session_turn_stream_cursor()?;
        let page = read_session_turn_page(cursor, config.host_timeout).map_err(|error| error.0)?;
        let entries = page
            .entries
            .iter()
            .map(|entry| {
                (
                    entry.id.clone(),
                    entry
                        .event_json
                        .as_deref()
                        .and_then(super::report::parse_event),
                )
            })
            .collect::<Vec<_>>();
        ledger.record_session_turn_page(
            settings,
            &entries,
            role_observations,
            page.oldest_available_id.as_deref(),
            report.run_ms,
        )?;
        Ok(())
    })();
    if let Err(error) = result {
        report.add_unreadable_source(super::UnscopedSource::RelaySessionTurn, error);
    }
}

/// Reads the relay snapshot over one bounded connection. The URL and key prefix resolve like
/// every ix-relay binary (`IX_RELAY_URL`, then `~/.ix/relay/config.toml`).
#[implements("FR-034-AC-17")]
pub fn read_relay(timeout: Duration) -> Result<RelaySnapshot, SourceError> {
    read_selected(timeout, None)
}

/// Reads the relay snapshot needed by one selected lane roster without the global stale-pane scan.
#[implements("FR-054-AC-8")]
pub(crate) fn read_relay_selected(
    timeout: Duration,
    selected: &[String],
) -> Result<RelaySnapshot, SourceError> {
    read_selected(timeout, Some(selected))
}

#[implements("FR-058-AC-4", "FR-034-AC-17")]
pub(super) fn read_selected(
    timeout: Duration,
    selected: Option<&[String]>,
) -> Result<RelaySnapshot, SourceError> {
    let settings = load_core(CoreFlags::default()).map_err(|e| SourceError(e.to_string()))?;
    let store = ScopeStore::new(settings.url.value.clone(), settings.prefix.value.clone());
    let mut relay = Relay::connect(&settings.url.value, timeout)
        .map_err(|e| SourceError(format!("relay connect: {e}")))?
        .with_prefix(settings.prefix.value.clone());
    let mut snapshot = read_snapshot(&mut relay, &store, timeout, selected)?;
    read_metrics_health(&mut relay, timeout, &mut snapshot);
    Ok(snapshot)
}

/// [`read_relay`] over a connection the caller made to the relay `store` names.
#[implements("FR-034-AC-17", "FR-034-AC-42", "FR-034-AC-43")]
pub fn read_relay_on(
    relay: &mut Relay,
    store: &ScopeStore,
    timeout: Duration,
) -> Result<RelaySnapshot, SourceError> {
    let mut snapshot = read_snapshot(relay, store, timeout, None)?;
    read_metrics_health(relay, timeout, &mut snapshot);
    Ok(snapshot)
}

/// Reads the operator pauses in force at relay time and the lane scopes (FR-055). A failed read is a named source error, never an empty map
/// treated as known. Returns whether a timeout made the connection unsafe to reuse.
#[implements("FR-034-AC-45", "FR-037-AC-9", "FR-055-AC-6")]
fn read_lane_records(
    relay: &mut Relay,
    store: &ScopeStore,
    timeout: Duration,
    snapshot: &mut RelaySnapshot,
) -> bool {
    match relay.lane_pauses(snapshot.now_ms) {
        Ok(pauses) => {
            snapshot.lane_pauses = pauses
                .into_iter()
                .map(|(lane, pause)| {
                    (
                        lane.to_lowercase(),
                        relay_work_wire::LanePauseRecord::new(lane, pause),
                    )
                })
                .collect();
        }
        Err(error) => {
            snapshot.source_errors.insert(
                "relay.lane_pause".into(),
                format!("relay lane pauses: {error}"),
            );
            if error.is_timeout() {
                snapshot.connection_untrusted = true;
                return true;
            }
        }
    }
    match super::lane_scope::read_isolated(relay, store, timeout) {
        Ok(read) => {
            snapshot.lane_scopes = read.scopes;
            for (lane, error) in read.unread {
                snapshot
                    .lane_errors
                    .insert((lane, "relay.lane_scope".into()), error);
            }
            false
        }
        Err(error) => {
            snapshot
                .source_errors
                .insert("relay.lane_scope".into(), error);
            false
        }
    }
}

#[implements(
    "FR-034-AC-17",
    "FR-034-AC-19",
    "FR-034-AC-43",
    "FR-059-AC-1",
    "FR-058-AC-4"
)]
fn read_snapshot(
    relay: &mut Relay,
    store: &ScopeStore,
    timeout: Duration,
    selected: Option<&[String]>,
) -> Result<RelaySnapshot, SourceError> {
    let fail = |what: &str, e: relay_core::Error| SourceError(format!("relay {what}: {e}"));
    let lists = relay.lane_lists().map_err(|e| fail("lane lists", e))?;
    let lane_registry_absent = lists.lists.is_empty();
    let mut snapshot = RelaySnapshot {
        now_ms: lists.now_ms,
        lists: lists.lists,
        unreadable_lists: lists.unreadable,
        lane_registry_absent,
        ..RelaySnapshot::default()
    };
    let mut connection_untrusted = false;
    let registrations = match relay.agents() {
        Ok(agents) => {
            if agents.skipped.is_empty() {
                match super::signals::read_inputs(
                    relay,
                    &agents.registrations,
                    snapshot.now_ms,
                    selected,
                ) {
                    Ok(inputs) => snapshot.relay_inputs = inputs,
                    Err(error) => {
                        connection_untrusted = error.is_timeout();
                        snapshot.connection_untrusted = connection_untrusted;
                        snapshot
                            .source_errors
                            .insert("relay.input".into(), error.to_string());
                    }
                }
            }
            // The historical pane census can touch every remote host. Leave
            // stale records unresolved until a full pass instead of probing or
            // silently declaring them closed. Identity checks still see all rows.
            let closed = if selected.is_none() {
                closed_registration_history(&agents.registrations, timeout)
            } else {
                Default::default()
            };
            if !closed.is_empty() {
                eprintln!(
                    "relay.registrations: {} closed-pane registration(s) retained as informational history; watcher idle retention applies",
                    closed.len()
                );
            }
            let mut registrations = Vec::new();
            for reg in &agents.registrations {
                match reg.full_address() {
                    Some(addr) => registrations.push(RegInfo {
                        addr: addr.to_string(),
                        queue: reg.name.as_str().to_owned(),
                        session_id: reg.session_id.as_ref().map(ToString::to_string),
                        last_seen_ms: reg.last_seen_ms,
                        has_pane: reg.herdr_pane.is_some(),
                    }),
                    None if closed.contains(reg.name.as_str()) => {},
                    None => snapshot.stale_registrations.push(format!(
                        "stale_registration {}: no verified session/pane/place binding (place={}, pane={}, session={}); last_seen_ms={}, age_ms={}; verify the genuine session through SessionStart or let the watcher apply its documented pruning policy; labels alone cannot restore routing",
                        reg.name, reg.place.is_some(), reg.herdr_pane.is_some(), reg.session_id.is_some(),
                        reg.last_seen_ms, lists.now_ms.saturating_sub(reg.last_seen_ms).max(0)
                    )),
                }
            }
            for skipped in &agents.skipped {
                snapshot.registration_defects.push(format!(
                    "registration {}: record did not decode: {}",
                    skipped.field, skipped.error
                ));
            }
            registrations
        }
        Err(error) => {
            connection_untrusted = error.is_timeout();
            snapshot.connection_untrusted = connection_untrusted;
            snapshot.source_errors.insert(
                "relay.registrations".into(),
                format!("relay registrations: {error}"),
            );
            Vec::new()
        }
    };
    snapshot.registrations = registrations;
    if !connection_untrusted {
        connection_untrusted = read_lane_records(relay, store, timeout, &mut snapshot);
    }
    let activity_len = if connection_untrusted {
        snapshot.source_errors.insert(
            "relay.activity".into(),
            "relay activity read skipped because a prior timeout invalidated the connection".into(),
        );
        None
    } else {
        match relay.activity_len() {
            Ok(length) => {
                snapshot.activity_absent = length == 0;
                snapshot.activity_stream_capped = length >= ACTIVITY_MAX_EVENTS;
                Some(length)
            }
            Err(error) => {
                connection_untrusted = error.is_timeout();
                snapshot.connection_untrusted = connection_untrusted;
                snapshot.source_errors.insert(
                    "relay.activity".into(),
                    format!("relay activity length: {error}"),
                );
                None
            }
        }
    };
    if activity_len.is_some() && !connection_untrusted {
        match relay.activity_events(ACTIVITY_MAX_EVENTS) {
            Ok(stream) => {
                for (position, line) in stream.iter().enumerate() {
                    if let Ok(Some((addr, event))) =
                        super::assign::parse_observed_event(line, position)
                    {
                        snapshot
                            .observed_events
                            .entry(addr.to_lowercase())
                            .or_default()
                            .push(event);
                    }
                    match parse_event(line) {
                        Some(raw) => snapshot.events.push(raw),
                        None => snapshot.record_unreadable_event(event_lane(line)),
                    }
                }
            }
            Err(error) => {
                connection_untrusted = error.is_timeout();
                snapshot.connection_untrusted = connection_untrusted;
                snapshot.source_errors.insert(
                    "relay.activity".into(),
                    format!("relay activity stream: {error}"),
                );
            }
        }
    }
    let mut addresses: Vec<String> = relay_core::fleet::fleet_registry(
        &snapshot.lists,
        &snapshot
            .registrations
            .iter()
            .map(|r| r.addr.clone())
            .collect::<Vec<_>>(),
        snapshot.now_ms,
    )
    .into_iter()
    .map(|lane| lane.address)
    .filter(|lane| selected.is_none_or(|lanes| lanes.iter().any(|s| s.eq_ignore_ascii_case(lane))))
    .collect();
    addresses.sort();
    let parsed: Vec<Address> = addresses.iter().filter_map(|a| a.parse().ok()).collect();
    if connection_untrusted {
        snapshot.source_errors.entry("relay.activity".into()).or_insert_with(|| {
            "relay last activity read skipped because a prior timeout invalidated the connection".into()
        });
    } else {
        match relay.activity_last_many(&parsed, timeout) {
            Ok(lasts) => {
                for (lane, last) in parsed.iter().zip(lasts) {
                    for (field, json) in last {
                        if field.starts_with("kind:") || field == "any" {
                            match parse_event(&json) {
                                Some(raw) => snapshot.events.push(raw),
                                None => {
                                    snapshot.record_unreadable_event(Some(lane.to_string()));
                                }
                            }
                        }
                    }
                }
            }
            Err(error) => {
                snapshot.connection_untrusted = error.is_timeout();
                snapshot.source_errors.insert(
                    "relay.activity".into(),
                    format!("relay last activity: {error}"),
                );
            }
        }
    }
    Ok(snapshot)
}

/// The lane an event that does not decode still names.
fn event_lane(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    Some(value.get("addr")?.as_str()?.to_owned())
}

#[implements("FR-034-AC-19", "FR-034-AC-42")]
fn read_metrics_health(relay: &mut Relay, timeout: Duration, snapshot: &mut RelaySnapshot) {
    let first = if snapshot.connection_untrusted {
        Err(HeartbeatReadError {
            timed_out: true,
            detail: "previous relay subread timed out; reconnecting for heartbeat scan".into(),
        })
    } else {
        relay.heartbeats(&[]).map_err(|error| HeartbeatReadError {
            timed_out: error.is_timeout(),
            detail: format!("heartbeat scan: {error}"),
        })
    };
    let result = retry_heartbeat_scan(first, || read_heartbeats(timeout));
    match result {
        Err(error) => {
            snapshot.metrics_health_error =
                Some(format!("watcher metrics health: {}", error.detail))
        }
        Ok(heartbeats) => {
            if heartbeats.truncated.is_some() || heartbeats.unreadable > 0 {
                snapshot.metrics_health_error = Some(format!(
                    "watcher metrics health: truncated or undecodable heartbeat coverage (cut={:?}, unreadable={})",
                    heartbeats.truncated, heartbeats.unreadable
                ));
            }
            for heartbeat in heartbeats.found {
                if let relay_core::health::HeartbeatRead::Live(hb) = heartbeat.read
                    && (0..=i64::try_from(hb.sweep_secs.saturating_mul(3).saturating_mul(1000))
                        .unwrap_or(i64::MAX))
                        .contains(&snapshot.now_ms.saturating_sub(hb.last_tick_ms))
                    && let Some(relay_core::health::OtlpStatus::Failing {
                        reason, diagnostic, ..
                    }) = hb.otlp
                {
                    snapshot.metrics_failures.insert(heartbeat.machine.as_str().to_owned(), format!(
                        "watcher metrics publication failed: {reason}; {}; dependent thresholds and host_busy_ratio are unavailable; on macOS, when the shell connects, enable relay-watcher in System Settings > Privacy & Security > Local Network",
                        relay_core::text::sanitise_line(diagnostic.as_deref().unwrap_or("OS diagnostic unavailable"))
                    ));
                }
            }
        }
    }
}

#[derive(Debug)]
struct HeartbeatReadError {
    detail: String,
    timed_out: bool,
}

#[implements("FR-034-AC-42")]
fn read_heartbeats(timeout: Duration) -> Result<relay_core::Heartbeats, HeartbeatReadError> {
    let settings = load_core(CoreFlags::default()).map_err(|error| HeartbeatReadError {
        detail: format!("relay configuration: {error}"),
        timed_out: false,
    })?;
    let mut relay = Relay::connect(&settings.url.value, timeout)
        .map_err(|error| HeartbeatReadError {
            timed_out: error.is_timeout(),
            detail: format!("relay connect: {error}"),
        })?
        .with_prefix(settings.prefix.value.clone());
    relay.set_scan_deadline(Some(std::time::Instant::now() + timeout));
    relay.heartbeats(&[]).map_err(|error| HeartbeatReadError {
        timed_out: error.is_timeout(),
        detail: format!("heartbeat scan: {error}"),
    })
}

#[implements("FR-034-AC-42")]
fn retry_heartbeat_scan(
    first: Result<relay_core::Heartbeats, HeartbeatReadError>,
    mut reconnect: impl FnMut() -> Result<relay_core::Heartbeats, HeartbeatReadError>,
) -> Result<relay_core::Heartbeats, HeartbeatReadError> {
    match first {
        Err(error) if error.timed_out => reconnect(),
        Ok(heartbeats) if heartbeats.truncated == Some(relay_core::ScanCut::Deadline) => {
            reconnect()
        }
        result => result,
    }
}

#[cfg(test)]
mod event_lane_tests {
    use super::event_lane;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-54")]
    fn an_event_that_does_not_decode_still_names_its_lane() {
        assert_eq!(
            event_lane(r#"{"addr":"h:w:3","kind":7}"#).as_deref(),
            Some("h:w:3")
        );
        assert_eq!(event_lane("{broken"), None);
    }
}

#[cfg(test)]
mod metrics_health_tests {
    use super::{HeartbeatReadError, retry_heartbeat_scan};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-19", "FR-034-AC-42")]
    fn heartbeat_deadline_cut_and_timeout_retry_once_on_fresh_reads() {
        let mut attempts = 0;
        let first = Ok(relay_core::Heartbeats {
            truncated: Some(relay_core::ScanCut::Deadline),
            ..relay_core::Heartbeats::default()
        });
        let result = retry_heartbeat_scan(first, || {
            attempts += 1;
            Ok(relay_core::Heartbeats::default())
        });
        assert_eq!(result.unwrap(), relay_core::Heartbeats::default());
        assert_eq!(attempts, 1);

        let mut attempts = 0;
        let result = retry_heartbeat_scan(
            Err(HeartbeatReadError {
                detail: "decode error".into(),
                timed_out: false,
            }),
            || {
                attempts += 1;
                Ok(relay_core::Heartbeats::default())
            },
        );
        assert_eq!(result.unwrap_err().detail, "decode error");
        assert_eq!(attempts, 0);

        let mut attempts = 0;
        let result = retry_heartbeat_scan(
            Err(HeartbeatReadError {
                detail: "read timed out".into(),
                timed_out: true,
            }),
            || {
                attempts += 1;
                Ok(relay_core::Heartbeats::default())
            },
        );
        assert_eq!(result.unwrap(), relay_core::Heartbeats::default());
        assert_eq!(attempts, 1);
    }
}

/// Only complete, successful host topology reads can prove a stored pane gone.
#[implements("FR-034-AC-17", "FR-053-AC-1")]
fn closed_registration_history(
    registrations: &[relay_core::Registration],
    timeout: Duration,
) -> std::collections::BTreeSet<String> {
    use super::activity::live::{Reader, SystemReader};
    let reader = SystemReader {
        command_output_limit_bytes: crate::agents::MAX_PROTOCOL_BYTES,
    };
    let profiles = reader
        .read(None, &["herdr", "machine", "list", "--json"], timeout)
        .ok()
        .and_then(|text| crate::fleet::contract::herdr::machines(&text).ok())
        .unwrap_or_default();
    let local = relay_core::machine_name().ok();
    closed_registration_history_with(registrations, timeout, &reader, &profiles, local.as_ref())
}

#[implements("FR-034-AC-17", "FR-053-AC-1")]
fn closed_registration_history_with(
    registrations: &[relay_core::Registration],
    timeout: Duration,
    reader: &dyn super::activity::live::Reader,
    profiles: &[crate::agents::HerdrMachine],
    local: Option<&relay_core::MachineName>,
) -> std::collections::BTreeSet<String> {
    let hosts = registrations
        .iter()
        .filter(|r| r.full_address().is_none())
        .map(|r| r.machine.to_string())
        .collect::<std::collections::BTreeSet<_>>();
    std::thread::scope(|scope| {
        let tasks = hosts
            .iter()
            .map(|host| {
                let reader = &reader;
                let profiles = &profiles;
                let local = &local;
                scope.spawn(move || {
                    let target = if local.as_ref().is_some_and(|m| m.as_str() == host) {
                        None
                    } else {
                        Some(
                            profiles
                                .iter()
                                .find(|p| p.enabled && p.label.eq_ignore_ascii_case(host))?
                                .target
                                .as_str(),
                        )
                    };
                    let text = reader
                        .read(target, &["herdr", "agent", "list"], timeout)
                        .ok()?;
                    let agents = crate::fleet::contract::herdr::agents(&text).ok()?;
                    let pane_text = reader
                        .read(target, &["herdr", "pane", "list"], timeout)
                        .ok()?;
                    let pane_inventory = crate::fleet::contract::herdr::panes(&pane_text).ok()?;
                    let panes = pane_inventory
                        .iter()
                        .chain(agents.iter())
                        .map(|a| a.pane_id.as_str())
                        .collect::<std::collections::BTreeSet<_>>();
                    Some(
                        registrations
                            .iter()
                            .filter(|r| {
                                r.machine.as_str() == host
                                    && r.full_address().is_none()
                                    && r.herdr_pane
                                        .as_ref()
                                        .is_some_and(|p| !panes.contains(p.as_str()))
                                    && !r.session_id.as_ref().is_some_and(|s| {
                                        agents.iter().any(|a| a.session_id() == Some(s.as_str()))
                                    })
                            })
                            .map(|r| r.name.to_string())
                            .collect::<Vec<_>>(),
                    )
                })
            })
            .collect::<Vec<_>>();
        tasks
            .into_iter()
            .filter_map(|t| t.join().ok().flatten())
            .flatten()
            .collect()
    })
}

#[cfg(test)]
mod registration_history_tests {
    use super::*;
    use ix_trace_rs::trace;

    struct Topology {
        agents: Result<String, String>,
        panes: Result<String, String>,
    }
    impl super::super::activity::live::Reader for Topology {
        fn read(&self, _: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
            if argv == ["herdr", "pane", "list"] {
                self.panes.clone()
            } else {
                self.agents.clone()
            }
        }
    }

    #[test]
    #[trace("FR-034-AC-17")]
    fn only_complete_absence_of_pane_and_session_classifies_history() {
        let reg: relay_core::Registration = serde_json::from_str(r#"{"name":"historical","machine":"host-a","kind":"codex","session_id":"closed-session","herdr_pane":"w1:p1","place":null,"last_seen_ms":1}"#).unwrap();
        let local = "host-a".parse().unwrap();
        let classify = |text| {
            closed_registration_history_with(
                std::slice::from_ref(&reg),
                Duration::from_secs(1),
                &Topology {
                    agents: text,
                    panes: Ok(r#"{"result":{"panes":[]}}"#.into()),
                },
                &[],
                Some(&local),
            )
        };
        assert!(classify(Ok(r#"{"result":{"agents":[]}}"#.into())).contains("historical"));
        for text in [Err("unavailable".into()), Ok("{broken".into()),
            Ok(r#"{"result":{"agents":[{"agent":"codex","agent_status":"idle","pane_id":"w1:p1"}]}}"#.into()),
            Ok(r#"{"result":{"agents":[{"agent":"codex","agent_status":"idle","pane_id":"w2:p2","agent_session":{"value":"closed-session"}}]}}"#.into())] {
            assert!(classify(text).is_empty());
        }
        let non_agent = Topology {
            agents: Ok(r#"{"result":{"agents":[]}}"#.into()),
            panes: Ok(
                r#"{"result":{"panes":[{"agent_status":"unknown","pane_id":"w1:p1"}]}}"#.into(),
            ),
        };
        assert!(
            closed_registration_history_with(
                std::slice::from_ref(&reg),
                Duration::from_secs(1),
                &non_agent,
                &[],
                Some(&local)
            )
            .is_empty()
        );
    }

    #[test]
    #[trace("FR-034-AC-17", "FR-053-AC-5")]
    fn shell_panes_allow_history_classification_but_still_prove_a_pane_live() {
        let registration: relay_core::Registration = serde_json::from_str(r#"{"name":"historical","machine":"host-a","kind":"codex","session_id":"closed-session","herdr_pane":"w1:p1","place":null,"last_seen_ms":1}"#).unwrap();
        let shell =
            include_str!("../../tests/fixtures/contracts/herdr_list/0.9.1/pane-list-shell.json");
        let local = "host-a".parse().unwrap();
        for (panes, gone) in [
            (shell.to_owned(), true),
            (shell.replace("w1T:p7", "w1:p1"), false),
        ] {
            let history = closed_registration_history_with(
                std::slice::from_ref(&registration),
                Duration::from_secs(1),
                &Topology {
                    agents: Ok(r#"{"result":{"agents":[]}}"#.into()),
                    panes: Ok(panes),
                },
                &[],
                Some(&local),
            );
            assert_eq!(history.contains("historical"), gone);
        }
    }
}

/// Runs one PromQL instant query and returns the response body.
pub trait PromQuery: Send + Sync {
    /// Evaluates `expr`.
    ///
    /// # Errors
    ///
    /// The transport or HTTP failure.
    fn query(&self, expr: &str) -> Result<String, SourceError>;

    /// The longest one request may take, when the implementation bounds its requests.
    fn budget(&self) -> Option<Duration> {
        None
    }

    /// [`Self::query`] that also gives up after `limit`, when the implementation can.
    ///
    /// # Errors
    ///
    /// The transport or HTTP failure.
    fn query_within(&self, expr: &str, _limit: Duration) -> Result<String, SourceError> {
        self.query(expr)
    }

    /// Evaluates `expr` at the requested Unix timestamp in milliseconds.
    ///
    /// Implementations that cannot preserve historical evaluation refuse the request instead
    /// of silently returning a current sample.
    ///
    /// # Errors
    ///
    /// The implementation does not support timestamped queries, or the transport failed.
    fn query_at(&self, _expr: &str, _timestamp_ms: i64) -> Result<String, SourceError> {
        Err(SourceError(
            "prometheus client does not support timestamped queries".to_owned(),
        ))
    }
}

/// The Prometheus HTTP API over a bounded blocking client.
#[derive(Clone)]
pub struct PromHttp {
    base: String,
    timeout: Duration,
}

impl PromHttp {
    /// A client for `base` whose every request is bounded by `timeout`.
    ///
    /// # Errors
    ///
    /// `base` is not a valid URL or carries credentials (userinfo).
    #[implements("FR-048-AC-19")]
    pub fn new(base: &str, timeout: Duration) -> Result<Self, SourceError> {
        crate::http_text::reject_userinfo(base)
            .map_err(|e| SourceError(format!("prometheus: {e}")))?;
        Ok(Self {
            base: base.trim_end_matches('/').to_owned(),
            timeout,
        })
    }
}

#[implements("FR-041-AC-10")]
fn prometheus_timestamp(timestamp_ms: i64) -> Result<String, SourceError> {
    if timestamp_ms < 0 {
        return Err(SourceError(
            "prometheus timestamp must be nonnegative milliseconds".to_owned(),
        ));
    }
    Ok(format!(
        "{}.{:03}",
        timestamp_ms / 1000,
        timestamp_ms % 1000
    ))
}

impl PromHttp {
    /// GETs `/api/v1/query` with `params` through the shared bounded text transport.
    #[implements("FR-048-AC-19")]
    fn get(&self, params: &[(&str, &str)]) -> Result<String, SourceError> {
        let url = reqwest::Url::parse_with_params(&format!("{}/api/v1/query", self.base), params)
            .map_err(|e| SourceError(format!("prometheus: {e}")))?;
        crate::http_text::fetch_text(url.as_str(), self.timeout).map_err(|e| match e {
            crate::http_text::FetchError::Status(status) => {
                SourceError(format!("prometheus: HTTP {status}"))
            }
            other => SourceError(format!("prometheus: {other}")),
        })
    }
}

impl PromQuery for PromHttp {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        self.get(&[("query", expr)])
    }

    fn budget(&self) -> Option<Duration> {
        Some(self.timeout)
    }

    #[implements("FR-034-AC-54")]
    fn query_within(&self, expr: &str, limit: Duration) -> Result<String, SourceError> {
        Self {
            base: self.base.clone(),
            timeout: self.timeout.min(limit),
        }
        .query(expr)
    }

    #[implements("FR-041-AC-10")]
    fn query_at(&self, expr: &str, timestamp_ms: i64) -> Result<String, SourceError> {
        let timestamp = prometheus_timestamp(timestamp_ms)?;
        self.get(&[("query", expr), ("time", timestamp.as_str())])
    }
}

#[cfg(test)]
mod prom_query_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-041-AC-10")]
    fn prometheus_timestamp_preserves_milliseconds() {
        assert_eq!(
            prometheus_timestamp(1_795_636_246_989).unwrap(),
            "1795636246.989"
        );
        assert!(prometheus_timestamp(-1).is_err());
    }
}

/// Prometheus series names, derived in this one place from ix-relay FR-045's declared kinds and
/// units and Prometheus 3's default OTLP translation (`UnderscoreEscapingWithSuffixes`): dots
/// become underscores, unit `s` adds `_seconds` unless the name already ends so, unit `1` on a
/// gauge adds `_ratio`, and a monotonic sum adds `_total`. Live evidence of the rule is
/// `herdr_pane_status_ratio` for `herdr.pane.status` (gauge, unit `1`).
pub mod series {
    /// `ix.fleet.probe_ok`, gauge, unit `1`.
    pub const PROBE_OK: &str = "ix_fleet_probe_ok_ratio";
    /// Safe one-hot failure diagnostics; optional for older watchers.
    pub const PROBE_FAILURE: &str = "ix_fleet_probe_failure_ratio";
    /// `ix.fleet.config`, gauge, unit `s`.
    pub const CONFIG: &str = "ix_fleet_config_seconds";
    /// `ix.fleet.lane.compile_seconds`, monotonic sum, unit `s`.
    pub const COMPILE_SECONDS: &str = "ix_fleet_lane_compile_seconds_total";
    /// `ix.fleet.host.busy_ratio`, gauge, unit `1`.
    pub const HOST_BUSY_RATIO: &str = "ix_fleet_host_busy_ratio";
}

/// A series source that cannot read; the reason is the defect text of every host.
pub struct UnavailablePrometheus(pub String);

impl SeriesSource for UnavailablePrometheus {
    fn host_series(&self, _host: &str) -> Result<HostSeries, SourceError> {
        Err(SourceError(self.0.clone()))
    }
}

/// The watcher series read through a [`PromQuery`].
pub struct PrometheusSeries<Q: PromQuery> {
    /// The query transport.
    pub query: Q,
}

type Sample = (std::collections::BTreeMap<String, String>, f64);

fn samples(body: &str) -> Result<Vec<Sample>, SourceError> {
    let bad = |what: &str| SourceError(format!("prometheus response: {what}"));
    let value: serde_json::Value = serde_json::from_str(body).map_err(|_| bad("not JSON"))?;
    if value["status"] != "success" {
        return Err(bad("status is not success"));
    }
    let result = value["data"]["result"]
        .as_array()
        .ok_or_else(|| bad("no result vector"))?;
    result
        .iter()
        .map(|item| {
            let metric = item["metric"]
                .as_object()
                .ok_or_else(|| bad("sample without labels"))?
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect();
            let number = item["value"][1]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .ok_or_else(|| bad("sample without a numeric value"))?;
            Ok((metric, number))
        })
        .collect()
}

fn escape(host: &str) -> String {
    host.replace('\\', "\\\\").replace('"', "\\\"")
}

fn secs(value: f64) -> Option<Duration> {
    (value.is_finite() && value >= 0.0).then(|| Duration::from_secs_f64(value))
}

impl<Q: PromQuery> SeriesSource for PrometheusSeries<Q> {
    #[implements("FR-034-AC-6", "FR-034-AC-9")]
    fn host_series(&self, host: &str) -> Result<HostSeries, SourceError> {
        let host = escape(host);
        // The host read as a whole has one request's budget. The queries share three quarters
        // of it and no query takes more than a quarter, so a stalled one costs its own fact
        // and leaves time to return the others.
        let budget = self.query.budget();
        let started = Instant::now();
        let read = |expr: String| -> Result<Vec<Sample>, SourceError> {
            let Some(budget) = budget else {
                return samples(&self.query.query(&expr)?);
            };
            let left = (budget * 3 / 4).saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(SourceError(
                    "prometheus: host read deadline reached".to_owned(),
                ));
            }
            samples(&self.query.query_within(&expr, left.min(budget / 4))?)
        };
        let mut series = HostSeries::default();
        let mut first_error = None;
        let mut answered = false;
        let mut read = |expr: String, lost: &mut Option<String>| match read(expr) {
            Ok(samples) => {
                answered = true;
                Some(samples)
            }
            Err(error) => {
                first_error.get_or_insert_with(|| error.clone());
                lost.get_or_insert(error.0);
                None
            }
        };
        let mut busy_lost = None;
        match read(
            format!("{}{{host=\"{host}\"}}", series::HOST_BUSY_RATIO),
            &mut busy_lost,
        )
        .as_deref()
        {
            None => {}
            Some([]) => series.absent.push(series::HOST_BUSY_RATIO.to_owned()),
            Some([(_, value)]) if value.is_finite() && (0.0..=1.0).contains(value) => {
                series.busy_ratio = Some(*value);
            }
            Some([_]) => {
                series.busy_ratio_error =
                    Some("host busy ratio must be finite and between 0 and 1".to_owned());
            }
            Some(_) => {
                series.busy_ratio_error =
                    Some("multiple host busy ratio samples for one host".to_owned());
            }
        }
        let busy_ages = read(
            format!(
                "time() - timestamp({}{{host=\"{host}\"}})",
                series::HOST_BUSY_RATIO
            ),
            &mut busy_lost,
        );
        series.busy_sample_age = busy_ages
            .into_iter()
            .flatten()
            .filter_map(|(_, value)| secs(value))
            .max();
        if busy_lost.is_some() {
            series.busy_ratio_error = busy_lost;
        }
        let mut probes_lost = None;
        let probes = read(
            format!("{}{{host=\"{host}\"}}", series::PROBE_OK),
            &mut probes_lost,
        );
        if probes.as_ref().is_some_and(Vec::is_empty) {
            series.absent.push(series::PROBE_OK.to_owned());
        }
        for (labels, value) in probes.into_iter().flatten() {
            if let Some(source) = labels.get("source") {
                series.probes.push(ProbeReading {
                    source: source.clone(),
                    ok: value >= 1.0,
                    failure: None,
                });
            }
        }
        if series.probes.iter().any(|p| !p.ok) {
            // Optional diagnostics never make a healthy source fail. Old watchers
            // return an empty vector; query failures leave the original defect visible.
            if let Some(failures) = read(
                format!("{}{{host=\"{host}\"}}", series::PROBE_FAILURE),
                &mut None,
            ) {
                for (labels, value) in failures {
                    if !value.is_finite() || value < 1.0 {
                        continue;
                    }
                    let (Some(source), Some(class), Some(message)) = (
                        labels.get("source"),
                        labels.get("error_class"),
                        labels.get("error_message"),
                    ) else {
                        continue;
                    };
                    let safe = |text: &str, limit: usize| {
                        relay_core::text::neutralise(&text.chars().take(limit).collect::<String>())
                            .chars()
                            .take(limit)
                            .map(|c| if c.is_control() { ' ' } else { c })
                            .collect::<String>()
                    };
                    for probe in series
                        .probes
                        .iter_mut()
                        .filter(|p| !p.ok && p.source == *source)
                    {
                        probe.failure = Some(format!(
                            "ix_fleet_probe_ok is 0 ({}): {}",
                            safe(class, 32),
                            safe(message, 160)
                        ));
                    }
                }
            }
        }
        series.probes.sort_by(|a, b| a.source.cmp(&b.source));
        let mut config = RelayConfig::default();
        let mut config_lost = None;
        let configs = read(
            format!("{}{{host=\"{host}\"}}", series::CONFIG),
            &mut config_lost,
        );
        if configs.as_ref().is_some_and(Vec::is_empty) {
            series.absent.push(series::CONFIG.to_owned());
        }
        for (labels, value) in configs.into_iter().flatten() {
            match labels.get("name").map(String::as_str) {
                Some("working_window") => config.working_window = secs(value),
                Some("max_tool_runtime") => config.max_tool_runtime = secs(value),
                Some("no_events_after") => config.no_events_after = secs(value),
                _ => {}
            }
        }
        series.config = config;
        let mut compiles_lost = None;
        let compiles = read(
            format!("{}{{host=\"{host}\"}}", series::COMPILE_SECONDS),
            &mut compiles_lost,
        );
        if compiles.as_ref().is_some_and(Vec::is_empty) {
            series.absent.push(series::COMPILE_SECONDS.to_owned());
        }
        for (labels, value) in compiles.into_iter().flatten() {
            if let Some(lane) = labels.get("lane") {
                series.compile_seconds.insert(lane.to_lowercase(), value);
            }
        }
        let mut age_lost = None;
        let ages = read(
            format!("time() - timestamp({}{{host=\"{host}\"}})", series::CONFIG),
            &mut age_lost,
        );
        series.sample_age = ages
            .into_iter()
            .flatten()
            .filter_map(|(_, value)| secs(value))
            .max();
        if !answered && let Some(error) = first_error {
            return Err(error);
        }
        for (fact, error) in [
            ("prometheus.probes", probes_lost),
            ("prometheus.config", config_lost),
            ("prometheus.compile_seconds", compiles_lost),
            ("prometheus.sample_age", age_lost),
        ] {
            if let Some(error) = error {
                series.lost.insert(fact.to_owned(), error);
            }
        }
        Ok(series)
    }
}

/// The gap text of a receipt export whose retention starts after the requested time.
pub(crate) fn retention_gap_text(requested_since_ms: i64, retention_boundary_ms: i64) -> String {
    format!(
        "{RETENTION_GAP}: requested_since_ms={requested_since_ms}, retention_boundary_ms={retention_boundary_ms}; request the retained interval or recover archived receipts"
    )
}

/// Leads the text of a retention gap; [`is_retention_gap`] reads it back.
const RETENTION_GAP: &str = "retention";

/// Whether `gap`, a text of [`collect_receipts`], reports receipts the relay no longer retains.
#[must_use]
pub fn is_retention_gap(gap: &str) -> bool {
    gap.strip_prefix(RETENTION_GAP)
        .is_some_and(|rest| rest.starts_with(':'))
}

/// The `(start_ms, end_ms)` of a recording gap, a text of [`collect_receipts`]: the interval in
/// which the relay may hold no receipt for something it did. `None` for any other text.
#[must_use]
pub fn recording_gap_bounds(gap: &str) -> Option<(i64, i64)> {
    let rest = gap.strip_prefix(RECORDING_GAP)?.strip_prefix(':')?;
    let bound = |name: &str| {
        let (_, tail) = rest.split_once(name)?;
        tail.split_once(')')?.0.parse::<i64>().ok()
    };
    Some((bound("start_ms=Some(")?, bound("end_ms=Some(")?))
}

/// Leads the text of a gap for receipts the relay failed to record.
const RECORDING_GAP: &str = "recording_gap";

/// Whether `gap` leaves every recorded receipt readable and only withholds receipts that do not
/// exist yet or never existed: a delivery still unsettled, or an interval before the relay
/// recorded receipts. The send of such an action is matched on a later read; a recording gap is
/// not of this kind.
#[must_use]
pub fn is_unsettled_or_unrecorded_gap(gap: &str) -> bool {
    [UNSETTLED_GAP, BEFORE_INSTRUMENTATION_GAP]
        .iter()
        .any(|lead| {
            gap.strip_prefix(lead)
                .is_some_and(|rest| rest.starts_with(':'))
        })
}

/// Leads the text of a gap for deliveries still unsettled.
const UNSETTLED_GAP: &str = "observation_pending";

/// Leads the text of a gap for an interval before the relay's instrumentation start. A relay
/// with no instrumentation start has recorded nothing, so its gap leads with
/// [`NO_INSTRUMENTATION_GAP`] and is not tolerated.
const BEFORE_INSTRUMENTATION_GAP: &str = "before_instrumentation";

/// Leads the text of the gap of a relay that has no instrumentation start.
const NO_INSTRUMENTATION_GAP: &str = "no_instrumentation_start";

/// The most pages the retained receipt history can fill: its event cap over the page size, plus
/// the final partial page.
const RECEIPT_MAX_PAGES: usize = RECEIPT_EVENT_CAP / RECEIPT_PAGE_CAP + 1;

/// Reads every retained receipt through `fetch`, which returns the page after a cursor. The
/// request spans the relay's whole receipt retention. The action-send record reads receipts
/// through it.
///
/// # Errors
///
/// The page could not be read or continued, or the history needs more pages than it can hold.
#[implements("FR-039-AC-13")]
pub fn collect_receipts(
    mut fetch: impl FnMut(Option<String>) -> Result<ReceiptExport, SourceError>,
) -> Result<(Vec<ReceiptEvent>, Vec<String>), SourceError> {
    let mut events = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    let mut seen_reasons = Vec::new();
    let mut after = None;
    for _ in 0..RECEIPT_MAX_PAGES {
        let page = fetch(after.take())?;
        for reason in &page.reasons {
            let detail = match reason {
                ReceiptCoverageReason::SourceUnavailable
                | ReceiptCoverageReason::CursorEvicted
                | ReceiptCoverageReason::CursorUnavailable => {
                    return Err(SourceError(format!(
                        "relay receipts incomplete: {reason:?}"
                    )));
                }
                ReceiptCoverageReason::Retention => {
                    retention_gap_text(page.requested_since_ms, page.retention_boundary_ms)
                }
                ReceiptCoverageReason::RecordingGap => format!(
                    "{RECORDING_GAP}: start_ms={:?}, end_ms={:?}; inspect interrupted receipt writes; do not mark missing observations complete",
                    page.recording_gap_start_ms, page.recording_gap_end_ms
                ),
                ReceiptCoverageReason::ObservationPending => format!(
                    "{UNSETTLED_GAP}: pending_observations={}; inspect unsettled delivery attempts and watcher recovery",
                    page.pending_observations
                ),
                ReceiptCoverageReason::BeforeInstrumentation => {
                    match page.instrumentation_start_ms {
                        Some(start) => format!(
                            "{BEFORE_INSTRUMENTATION_GAP}: requested_since_ms={}, instrumentation_start_ms={start}; request an instrumented interval",
                            page.requested_since_ms
                        ),
                        None => format!(
                            "{NO_INSTRUMENTATION_GAP}: requested_since_ms={}; the relay has not recorded receipts, so no send can be matched",
                            page.requested_since_ms
                        ),
                    }
                }
            };
            if !seen_reasons.contains(reason) {
                gaps.push(detail);
                seen_reasons.push(*reason);
            }
        }
        if !page.complete && page.reasons.is_empty() && !gaps.iter().any(|g| g == "incomplete") {
            gaps.push("incomplete".to_owned());
        }
        events.extend(page.events.into_iter().map(|row| row.event));
        if !page.has_more {
            return Ok((events, gaps));
        }
        after = page.next_cursor;
    }
    Err(SourceError(format!(
        "relay receipts exceed {RECEIPT_MAX_PAGES} pages"
    )))
}

/// The genuine process-ancestry caller's lane, revalidated against the fresh native registry.
/// `None` when the caller is not a registered lane, so the own-lane guard has nothing to compare.
#[implements("FR-054-AC-11", "FR-054-AC-12")]
pub fn caller_lane(relay: &mut Relay, machine: &relay_core::MachineName) -> Option<Address> {
    match caller_identity(relay, machine) {
        CallerIdentity::Session(address) => Some(address),
        CallerIdentity::NoSession | CallerIdentity::Unverified(_) => None,
    }
}

/// The relay server time and the verified caller address (none for a caller with no verified
/// session), for a ledger note or problem report.
///
/// # Errors
///
/// The relay settings, connection or clock read failed.
pub fn relay_time_and_caller(
    timeout: Duration,
) -> Result<(i64, Option<String>), super::FleetError> {
    use super::FleetError;
    let settings = load_core(CoreFlags::default()).map_err(|e| FleetError::Relay(e.to_string()))?;
    let mut relay = Relay::connect(&settings.url.value, timeout)
        .map_err(|e| FleetError::Relay(format!("connect: {e}")))?
        .with_prefix(settings.prefix.value.clone());
    let now_ms = relay
        .lane_lists()
        .map_err(|e| FleetError::Relay(e.to_string()))?
        .now_ms;
    let caller = match caller_identity(&mut relay, &settings.machine.value) {
        CallerIdentity::Session(address) => Some(address.to_string()),
        CallerIdentity::NoSession | CallerIdentity::Unverified(_) => None,
    };
    Ok((now_ms, caller))
}

/// Who is calling a coordination command, resolved from the shared native identity
/// (`agent-msg whoami`) and revalidated against the fresh relay registry on this machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallerIdentity {
    /// A placed lead whose address, pane and machine match one verified registration.
    Session(Address),
    /// No session at all: not under Herdr and not a placed lead (a timer, cron or ssh run).
    NoSession,
    /// A Herdr session whose identity could not be verified; the text says why.
    Unverified(String),
}

/// Resolves the caller of this process. Reads the relay registry only for a placed lead.
#[implements("FR-038-AC-31")]
pub fn caller_identity(relay: &mut Relay, machine: &relay_core::MachineName) -> CallerIdentity {
    let pane = std::env::var("HERDR_PANE_ID")
        .ok()
        .filter(|pane| !pane.is_empty());
    classify_caller(
        crate::relay_identity::current(Duration::from_secs(3)),
        pane.as_deref(),
        || {
            let agents = relay.agents().map_err(|error| error.to_string())?;
            let now = relay
                .lane_lists()
                .map_err(|error| error.to_string())?
                .now_ms;
            Ok((agents.registrations, now))
        },
        machine,
    )
}

/// The registrations of the relay registry and the relay time they were read at.
type RegistryRead = Result<(Vec<relay_core::Registration>, i64), String>;

/// Classifies a caller from its native identity answer, its Herdr pane and the registry.
#[implements("FR-038-AC-31", "FR-054-AC-11", "FR-054-AC-12")]
pub(crate) fn classify_caller(
    whoami: Result<crate::relay_identity::Whoami, SourceError>,
    pane: Option<&str>,
    registry: impl FnOnce() -> RegistryRead,
    machine: &relay_core::MachineName,
) -> CallerIdentity {
    use crate::relay_identity::Whoami;
    let identity = match (whoami, pane) {
        (Ok(Whoami::Lead(identity)), _) => identity,
        (Ok(Whoami::NotALead) | Err(_), None) => return CallerIdentity::NoSession,
        (Ok(Whoami::NotALead), Some(pane)) => {
            return CallerIdentity::Unverified(format!("Herdr pane {pane} is not a placed lead"));
        }
        (Err(error), Some(_)) => return CallerIdentity::Unverified(error.0),
    };
    let unverified = |why: &str| CallerIdentity::Unverified(format!("{}: {why}", identity.name));
    let Some(address) = identity.address.as_deref() else {
        return unverified("the native identity has no verified address");
    };
    let (registrations, now) = match registry() {
        Ok(read) => read,
        Err(error) => return unverified(&format!("relay registry unreadable: {error}")),
    };
    let Some(registration) =
        crate::relay_identity::verified_registration(&registrations, address, now)
    else {
        return unverified("no single fresh verified registration");
    };
    if registration.machine != *machine {
        return unverified("registered on another machine");
    }
    if !identity.matches(registration, address, pane) {
        return unverified("the registration does not match this pane");
    }
    address.parse().map_or_else(
        |_| unverified("the address is not server:workspace:tab"),
        CallerIdentity::Session,
    )
}
