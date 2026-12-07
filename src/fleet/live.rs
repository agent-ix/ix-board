// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Live readers: relay Redis through relay-core, Prometheus over its HTTP API, and the order
//! receipt reader and the weak-signal seam.

use super::SourceError;
use super::ledger::{Ledger, resolve_path};
#[cfg(test)]
use super::order_history::RetainedOrderCoverage;
use super::order_history::{OrderSnapshot, RetainedOrderHistoricalGap, read_order_snapshot};
use super::report::{
    ExpiredOrder, HostSeries, OrderReceipts, ProbeReading, ReceiptRead, RegInfo, RelayConfig,
    RelaySnapshot, SeriesSource, UnresolvedOrder, parse_event,
};
use super::tick::TickSettings;
use super::{FleetConfig, FleetReport};
use ix_trace_rs::implements;
use relay_core::config::{CoreFlags, load_core};
use relay_core::receipts::{
    ExpiredOrders, RECEIPT_EVENT_CAP, RECEIPT_PAGE_CAP, ReceiptCoverageReason, ReceiptEvent,
    ReceiptExport,
};
use relay_core::{ACTIVITY_MAX_EVENTS, Address, Relay};
use std::time::Duration;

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
        report.add_unreadable_source("relay:session_turn", error);
    }
}

/// Reads the relay snapshot and the order receipts over one bounded connection. The URL and key
/// prefix resolve like every ix-relay binary (`IX_RELAY_URL`, then `~/.ix/relay/config.toml`).
/// The receipts are matched against the snapshot's registrations, so neither is read twice.
pub fn read_relay(timeout: Duration) -> (Result<RelaySnapshot, SourceError>, ReadReceipts) {
    let connected = load_core(CoreFlags::default())
        .map_err(|e| SourceError(e.to_string()))
        .and_then(|settings| {
            Ok(Relay::connect(&settings.url.value, timeout)
                .map_err(|e| SourceError(format!("relay connect: {e}")))?
                .with_prefix(settings.prefix.value.clone()))
        });
    let mut relay = match connected {
        Ok(relay) => relay,
        Err(error) => return (Err(error.clone()), ReadReceipts(Err(error))),
    };
    read_relay_on(&mut relay, timeout)
}

/// [`read_relay`] over a connection the caller made.
#[implements("FR-034-AC-17", "FR-034-AC-42", "FR-034-AC-43")]
pub fn read_relay_on(
    relay: &mut Relay,
    timeout: Duration,
) -> (Result<RelaySnapshot, SourceError>, ReadReceipts) {
    let mut snapshot = read_snapshot(relay, timeout);
    let receipts = match &mut snapshot {
        Ok(s) if !s.source_errors.is_empty() => {
            s.source_errors.insert(
                "relay.receipts".into(),
                "receipt attribution skipped because a relay source read was unavailable".into(),
            );
            ReadReceipts(Ok(ReceiptRead::default()))
        }
        Ok(s) => ReadReceipts(read_receipts(relay, &s.registrations, s.now_ms)),
        Err(error) => ReadReceipts(Err(error.clone())),
    };
    if let Ok(snapshot) = &mut snapshot {
        read_metrics_health(relay, timeout, snapshot);
    }
    (snapshot, receipts)
}

/// Reads the operator pauses in force at relay time and the lane focus records of the sessions
/// now registered at their lanes. A failed read is a named source error, never an empty map
/// treated as known. Returns whether a timeout made the connection unsafe to reuse.
#[implements("FR-034-AC-45", "FR-037-AC-9")]
fn read_lane_records(relay: &mut Relay, snapshot: &mut RelaySnapshot) -> bool {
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
    match relay.lane_focuses() {
        Ok(focuses) => {
            snapshot.lane_focuses = current_focuses(focuses, &snapshot.registrations);
            false
        }
        Err(error) => {
            snapshot.source_errors.insert(
                "relay.lane_focus".into(),
                format!("relay lane focus: {error}"),
            );
            snapshot.connection_untrusted = error.is_timeout();
            snapshot.connection_untrusted
        }
    }
}

/// The focus records whose setting session is the session registered at the lane now, keyed by
/// lower-case lane, with the private summary dropped.
#[implements("FR-037-AC-9")]
fn current_focuses(
    focuses: Vec<relay_work_wire::LaneFocus>,
    registrations: &[RegInfo],
) -> std::collections::BTreeMap<String, relay_work_wire::LaneFocus> {
    focuses
        .into_iter()
        .filter(|focus| {
            let session = registrations
                .iter()
                .find(|reg| reg.addr.eq_ignore_ascii_case(&focus.lane))
                .and_then(|reg| reg.session_id.as_deref())
                .and_then(|id| id.parse::<relay_core::SessionId>().ok());
            relay_core::focus_is_current(focus, session.as_ref())
        })
        .map(|focus| {
            (
                focus.lane.to_lowercase(),
                relay_work_wire::LaneFocus {
                    summary: None,
                    ..focus
                },
            )
        })
        .collect()
}

#[implements("FR-034-AC-17", "FR-034-AC-19", "FR-034-AC-43")]
fn read_snapshot(relay: &mut Relay, timeout: Duration) -> Result<RelaySnapshot, SourceError> {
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
            let closed = closed_registration_history(&agents.registrations, timeout);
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
        connection_untrusted = read_lane_records(relay, &mut snapshot);
    }
    let activity_len = if connection_untrusted {
        snapshot.source_errors.insert(
            "relay.activity".into(),
            "relay activity read skipped because the registrations timeout invalidated the connection".into(),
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
                        super::assign::parse_focus_event(line, position)
                    {
                        snapshot
                            .focus_events
                            .entry(addr.to_lowercase())
                            .or_default()
                            .push(event);
                    }
                    match parse_event(line) {
                        Some(raw) => snapshot.events.push(raw),
                        None => snapshot.unreadable_events += 1,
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
                for last in lasts {
                    for (field, json) in last {
                        if field.starts_with("kind:") || field == "any" {
                            match parse_event(&json) {
                                Some(raw) => snapshot.events.push(raw),
                                None => snapshot.unreadable_events += 1,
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
    client: reqwest::blocking::Client,
}

impl PromHttp {
    /// A client for `base` whose every request is bounded by `timeout`.
    ///
    /// # Errors
    ///
    /// The client could not be built.
    pub fn new(base: &str, timeout: Duration) -> Result<Self, SourceError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| SourceError(format!("prometheus client: {e}")))?;
        Ok(Self {
            base: base.trim_end_matches('/').to_owned(),
            client,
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

impl PromQuery for PromHttp {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        let response = self
            .client
            .get(format!("{}/api/v1/query", self.base))
            .query(&[("query", expr)])
            .send()
            .map_err(|e| SourceError(format!("prometheus: {e}")))?;
        if !response.status().is_success() {
            return Err(SourceError(format!(
                "prometheus: HTTP {}",
                response.status()
            )));
        }
        response
            .text()
            .map_err(|e| SourceError(format!("prometheus: {e}")))
    }

    #[implements("FR-041-AC-10")]
    fn query_at(&self, expr: &str, timestamp_ms: i64) -> Result<String, SourceError> {
        let timestamp = prometheus_timestamp(timestamp_ms)?;
        let response = self
            .client
            .get(format!("{}/api/v1/query", self.base))
            .query(&[("query", expr), ("time", timestamp.as_str())])
            .send()
            .map_err(|e| SourceError(format!("prometheus: {e}")))?;
        if !response.status().is_success() {
            return Err(SourceError(format!(
                "prometheus: HTTP {}",
                response.status()
            )));
        }
        response
            .text()
            .map_err(|e| SourceError(format!("prometheus: {e}")))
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
    /// `ix.fleet.lane.blocked`, gauge, unit `1`. Exported only while a lane is blocked, so an
    /// empty result is normal and is not a `series_absent` defect.
    pub const LANE_BLOCKED: &str = "ix_fleet_lane_blocked_ratio";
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
        let read = |expr: String| -> Result<Vec<Sample>, SourceError> {
            samples(&self.query.query(&expr)?)
        };
        let mut series = HostSeries::default();
        let busy = read(format!("{}{{host=\"{host}\"}}", series::HOST_BUSY_RATIO))?;
        match busy.as_slice() {
            [] => series.absent.push(series::HOST_BUSY_RATIO.to_owned()),
            [(_, value)] if value.is_finite() && (0.0..=1.0).contains(value) => {
                series.busy_ratio = Some(*value);
            }
            [_] => {
                series.busy_ratio_error =
                    Some("host busy ratio must be finite and between 0 and 1".to_owned());
            }
            _ => {
                series.busy_ratio_error =
                    Some("multiple host busy ratio samples for one host".to_owned());
            }
        }
        let busy_ages = read(format!(
            "time() - timestamp({}{{host=\"{host}\"}})",
            series::HOST_BUSY_RATIO
        ))?;
        series.busy_sample_age = busy_ages
            .into_iter()
            .filter_map(|(_, value)| secs(value))
            .max();
        for (labels, value) in read(format!("{}{{host=\"{host}\"}}", series::LANE_BLOCKED))? {
            if value >= 1.0
                && let (Some(lane), Some(reason)) = (labels.get("lane"), labels.get("reason"))
            {
                series.blocked.insert(lane.to_lowercase(), reason.clone());
            }
        }
        for (labels, value) in read(format!(
            "timestamp({}{{host=\"{host}\"}})",
            series::LANE_BLOCKED
        ))? {
            if let (Some(lane), Some(sample_time)) = (labels.get("lane"), secs(value)) {
                series
                    .blocked_observed_at
                    .insert(lane.to_lowercase(), sample_time.as_secs());
            }
        }
        let probes = read(format!("{}{{host=\"{host}\"}}", series::PROBE_OK))?;
        if probes.is_empty() {
            series.absent.push(series::PROBE_OK.to_owned());
        }
        for (labels, value) in probes {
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
            if let Ok(failures) = read(format!("{}{{host=\"{host}\"}}", series::PROBE_FAILURE)) {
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
        let configs = read(format!("{}{{host=\"{host}\"}}", series::CONFIG))?;
        if configs.is_empty() {
            series.absent.push(series::CONFIG.to_owned());
        }
        for (labels, value) in configs {
            match labels.get("name").map(String::as_str) {
                Some("working_window") => config.working_window = secs(value),
                Some("max_tool_runtime") => config.max_tool_runtime = secs(value),
                Some("no_events_after") => config.no_events_after = secs(value),
                _ => {}
            }
        }
        series.config = config;
        let compiles = read(format!("{}{{host=\"{host}\"}}", series::COMPILE_SECONDS))?;
        if compiles.is_empty() {
            series.absent.push(series::COMPILE_SECONDS.to_owned());
        }
        for (labels, value) in compiles {
            if let Some(lane) = labels.get("lane") {
                series.compile_seconds.insert(lane.to_lowercase(), value);
            }
        }
        let ages = read(format!(
            "time() - timestamp({}{{host=\"{host}\"}})",
            series::CONFIG
        ))?;
        series.sample_age = ages.into_iter().filter_map(|(_, value)| secs(value)).max();
        Ok(series)
    }
}

/// The most pages the retained receipt history can fill: its event cap over the page size, plus
/// the final partial page.
const RECEIPT_MAX_PAGES: usize = RECEIPT_EVENT_CAP / RECEIPT_PAGE_CAP + 1;

/// Reads every retained receipt through `fetch`, which returns the page after a cursor. The
/// request spans the relay's whole receipt retention. `fleet assign` and the assignment
/// completion read receipts through it.
///
/// # Errors
///
/// The page could not be read or continued, or the history needs more pages than it can hold.
#[implements("FR-039-AC-12")]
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
                ReceiptCoverageReason::Retention => format!(
                    "retention: requested_since_ms={}, retention_boundary_ms={}; request the retained interval or recover archived receipts",
                    page.requested_since_ms, page.retention_boundary_ms
                ),
                ReceiptCoverageReason::RecordingGap => format!(
                    "recording_gap: start_ms={:?}, end_ms={:?}; inspect interrupted receipt writes; do not mark missing observations complete",
                    page.recording_gap_start_ms, page.recording_gap_end_ms
                ),
                ReceiptCoverageReason::ObservationPending => format!(
                    "observation_pending: pending_observations={}; inspect unsettled delivery attempts and watcher recovery",
                    page.pending_observations
                ),
                ReceiptCoverageReason::BeforeInstrumentation => format!(
                    "before_instrumentation: requested_since_ms={}, instrumentation_start_ms={:?}; request an instrumented interval",
                    page.requested_since_ms, page.instrumentation_start_ms
                ),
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

#[implements("FR-034-AC-22", "FR-034-AC-23", "FR-034-AC-32")]
fn read_receipts(
    relay: &mut Relay,
    registrations: &[RegInfo],
    now_ms: i64,
) -> Result<ReceiptRead, SourceError> {
    let listed = relay
        .expired_orders()
        .map_err(|e| SourceError(format!("relay expired orders: {e}")))?;
    let addrs: Vec<String> = registrations.iter().map(|reg| reg.addr.clone()).collect();
    let mut read = receipt_read_from(&listed, &addrs);
    let snapshot = read_order_snapshot(relay, now_ms);
    append_order_snapshot(&mut read, &snapshot, &listed);
    Ok(read)
}

#[implements("FR-034-AC-32", "FR-054-AC-2", "FR-054-AC-4")]
fn append_order_snapshot(
    read: &mut ReceiptRead,
    snapshot: &OrderSnapshot,
    expired: &ExpiredOrders,
) {
    let mut coverage = snapshot.coverage.clone();
    if coverage.available {
        for order in &expired.orders {
            if !snapshot
                .orders
                .iter()
                .any(|retained| retained.order_id == order.original_id)
            {
                coverage.historical_gaps.push(
                    RetainedOrderHistoricalGap::OutstandingOrderMissing {
                        order: order.clone(),
                    },
                );
                read.unread_coverage_limits.push(format!(
                    "outstanding order {} for {} is absent from retained window {}..={}",
                    order.original_id,
                    order.recipient,
                    snapshot.coverage.since_ms,
                    snapshot.coverage.until_ms
                ));
            }
        }
    }
    read.retained_order_coverage = Some(coverage);
    read.retained_orders.extend(snapshot.orders.iter().cloned());
    if !snapshot.coverage.available {
        let reason = snapshot
            .coverage
            .unavailable_reason
            .as_deref()
            .unwrap_or("incomplete");
        let repair = match reason {
            "index_not_started" => {
                "; no all-orders index exists: restore or initialize the relay order index; confirming a boundary alone does not create it"
            }
            "coverage_unconfirmed" => {
                "; audit retained orders, then confirm their complete-coverage boundary with agent-msg orders coverage"
            }
            _ => "",
        };
        let limit = format!("unread order coverage: {reason}{repair}");
        if !read.unread_coverage_limits.contains(&limit) {
            read.unread_coverage_limits.push(limit);
        }
    }
    read.skipped = read
        .skipped
        .saturating_add(u64::try_from(snapshot.coverage.skipped).unwrap_or(u64::MAX));
    read.unread_orders.extend(
        snapshot
            .orders
            .iter()
            .filter(|order| {
                order.acted_at_ms.is_none()
                    && !matches!(order.state.as_str(), "acted" | "evicted")
                    && !matches!(
                        order.receipt_state.as_deref(),
                        Some("dead_lettered" | "removed")
                    )
            })
            .cloned(),
    );
}

/// Maps the relay's read-only expired-order list (`Relay::expired_orders`) to the report's
/// receipt read. The relay applies the deadline and reports whether a `Delivered` receipt came
/// before expiry, so `truncated`, `skipped` and an index that has not started are carried to the
/// report as defects. A recipient that is not a registered lane address is unresolved.
#[must_use]
#[implements("FR-034-AC-22")]
pub fn receipt_read_from(listed: &ExpiredOrders, lanes: &[String]) -> ReceiptRead {
    let mut read = ReceiptRead {
        truncated: listed.truncated,
        skipped: listed.skipped,
        index_not_started: listed.indexed_since_ms.is_none(),
        ..ReceiptRead::default()
    };
    for order in &listed.orders {
        let recipient: Option<Address> = order.recipient.parse().ok();
        let lane = lanes
            .iter()
            .find(|lane| lane.parse::<Address>().ok() == recipient && recipient.is_some());
        match lane {
            Some(addr) => read.orders.push(ExpiredOrder {
                addr: addr.clone(),
                delivered: order.delivered_before_expiry,
                order_id: order.original_id.clone(),
                enqueued_at_ms: order.enqueued_at_ms,
                expect_ticket: order.expect_ticket.clone(),
            }),
            None => read.unresolved.push(UnresolvedOrder {
                expired_at_ms: order.expired_at_ms,
                order_id: order.original_id.clone(),
                target: order.recipient.clone(),
            }),
        }
    }
    read
}

/// The receipts read together with the relay snapshot, handed to the report as its order source.
pub struct ReadReceipts(pub Result<ReceiptRead, SourceError>);

impl OrderReceipts for ReadReceipts {
    fn expired_orders(&self) -> Result<ReceiptRead, SourceError> {
        self.0.clone()
    }
}

/// The genuine process-ancestry caller's lane, revalidated against the fresh native registry.
/// `None` when the caller is not a registered lane, so the own-lane guard has nothing to compare.
#[implements("FR-054-AC-11", "FR-054-AC-12")]
pub fn caller_lane(relay: &mut Relay, machine: &relay_core::MachineName) -> Option<Address> {
    let identity = crate::relay_identity::current(Duration::from_secs(3)).ok()?;
    let agents = relay.agents().ok()?;
    let now = relay.lane_lists().ok()?.now_ms;
    let address = identity.address.as_deref()?;
    let registration =
        crate::relay_identity::verified_registration(&agents.registrations, address, now)?;
    if registration.machine != *machine {
        return None;
    }
    identity
        .matches(
            registration,
            address,
            std::env::var("HERDR_PANE_ID").ok().as_deref(),
        )
        .then(|| address.parse().ok())
        .flatten()
}

#[cfg(test)]
mod unread_order_tests {
    use super::*;
    use ix_trace_rs::trace;
    use relay_core::receipts::OrderState;

    #[test]
    #[trace("FR-034-AC-32", "FR-054-AC-2", "FR-054-AC-4")]
    fn newer_retained_row_cannot_hide_an_older_outstanding_order_for_the_same_lane() {
        let expired = ExpiredOrders {
            orders: vec![relay_core::receipts::ExpiredOrderState {
                original_id: "older".into(),
                recipient: "host-a:team:lane".into(),
                expect_ticket: Some("SWM-1".into()),
                enqueued_at_ms: 10,
                deadline_ms: 20,
                expired_at_ms: 20,
                delivered_before_expiry: true,
                last_state: "delivered".into(),
                escalation: relay_core::receipts::OrderEscalationState::Pending,
            }],
            indexed_since_ms: Some(0),
            ..ExpiredOrders::default()
        };
        let mut snapshot = OrderSnapshot {
            coverage: RetainedOrderCoverage {
                available: true,
                unavailable_reason: None,
                oldest_available_ms: Some(100),
                since_ms: 100,
                until_ms: 200,
                skipped: 0,
                historical_gaps: Vec::new(),
            },
            orders: vec![OrderState {
                order_id: "newer".into(),
                sender: "host-a:team:sender".into(),
                recipient: "host-a:team:lane".into(),
                receipt_target: "fixture-queue".into(),
                expect_ticket: Some("SWM-2".into()),
                ack_ms: 10,
                deadline_at: 120,
                enqueued_at_ms: 110,
                delivered_at_ms: Some(111),
                acted_at_ms: Some(112),
                state: "acted".into(),
                receipt_state: Some("acted".into()),
                expired: false,
            }],
        };
        let mut read = receipt_read_from(&expired, &["host-a:team:lane".into()]);
        assert!(read.retained_order_coverage.is_none());
        append_order_snapshot(&mut read, &snapshot, &expired);
        let coverage = read
            .retained_order_coverage
            .as_ref()
            .expect("typed live coverage");
        assert!(
            coverage.is_complete(),
            "retained completeness is separate from history"
        );
        assert_eq!((coverage.since_ms, coverage.until_ms), (100, 200));
        assert_eq!(coverage.oldest_available_ms, Some(100));
        assert_eq!(coverage.skipped, 0);
        assert_eq!(
            coverage.historical_gaps,
            [RetainedOrderHistoricalGap::OutstandingOrderMissing {
                order: expired.orders[0].clone(),
            }]
        );
        assert_eq!(read.retained_orders.len(), 1);
        assert_eq!(
            read.orders.len(),
            1,
            "outstanding expired evidence survives"
        );
        assert_eq!(
            read.unread_coverage_limits,
            [
                "outstanding order older for host-a:team:lane is absent from retained window 100..=200"
            ]
        );

        // A source that includes the exact outstanding identity needs no residual gap.
        snapshot.coverage.since_ms = 0;
        snapshot.coverage.oldest_available_ms = Some(0);
        snapshot.orders[0].order_id = "older".into();
        snapshot.orders[0].enqueued_at_ms = 10;
        snapshot.orders[0].deadline_at = 20;
        snapshot.orders[0].expect_ticket = Some("SWM-1".into());
        let mut matched = receipt_read_from(&expired, &["host-a:team:lane".into()]);
        append_order_snapshot(&mut matched, &snapshot, &expired);
        assert!(matched.unread_coverage_limits.is_empty());
        assert!(
            matched
                .retained_order_coverage
                .as_ref()
                .unwrap()
                .historical_gaps
                .is_empty()
        );
    }

    #[test]
    #[trace("FR-034-AC-32", "FR-054-AC-2", "FR-054-AC-4")]
    fn unread_order_pages_preserve_coverage_and_skip_terminal_receipt_states() {
        let order = |id: &str, receipt_state: Option<&str>| OrderState {
            receipt_state: receipt_state.map(str::to_owned),
            order_id: id.into(),
            sender: "host-a:team:sender".into(),
            recipient: "host-a:team:lane".into(),
            receipt_target: "fixture-queue".into(),
            expect_ticket: None,
            ack_ms: 10_000,
            deadline_at: 20_000,
            enqueued_at_ms: 10_000,
            delivered_at_ms: None,
            acted_at_ms: None,
            state: "open".into(),
            expired: false,
        };
        for reason in [
            "coverage_unconfirmed",
            "unindexed_open_orders",
            "unreadable_order_records",
        ] {
            let snapshot = OrderSnapshot {
                coverage: RetainedOrderCoverage {
                    since_ms: 0,
                    until_ms: 100_000,
                    oldest_available_ms: Some(10_000),
                    available: false,
                    unavailable_reason: Some(reason.into()),
                    skipped: 2,
                    historical_gaps: Vec::new(),
                },
                orders: vec![
                    order("dead", Some("dead_lettered")),
                    order("removed", Some("removed")),
                    order("queued", Some("queued")),
                ],
            };
            let mut read = ReceiptRead::default();
            append_order_snapshot(&mut read, &snapshot, &ExpiredOrders::default());
            assert_eq!(
                read.retained_orders, snapshot.orders,
                "ownership retains acted orders too"
            );
            assert_eq!(
                read.unread_orders
                    .iter()
                    .map(|order| order.order_id.as_str())
                    .collect::<Vec<_>>(),
                ["queued"]
            );
            assert_eq!(read.skipped, 2);
            assert_eq!(
                read.unread_coverage_limits,
                [if reason == "coverage_unconfirmed" {
                    format!(
                        "unread order coverage: {reason}; audit retained orders, then confirm their complete-coverage boundary with agent-msg orders coverage"
                    )
                } else {
                    format!("unread order coverage: {reason}")
                }]
            );
            let empty = OrderSnapshot {
                orders: vec![],
                ..snapshot
            };
            let mut read = ReceiptRead::default();
            append_order_snapshot(&mut read, &empty, &ExpiredOrders::default());
            assert!(read.unread_orders.is_empty());
            assert_eq!(read.unread_coverage_limits.len(), 1);
        }
    }
}

#[cfg(test)]
mod lane_record_tests {
    use ix_trace_rs::trace;

    use super::*;

    fn focus(lane: &str, session: &str) -> relay_work_wire::LaneFocus {
        relay_work_wire::LaneFocus {
            lane: lane.into(),
            session: session.into(),
            target: relay_work_wire::FocusTarget {
                kind: relay_work_wire::FocusTargetKind::Ticket,
                id: "SWM-756".into(),
                label: Some("focus record".into()),
            },
            summary: Some("private summary".into()),
            set_at_ms: 1,
        }
    }

    fn registration(addr: &str, session: Option<&str>) -> RegInfo {
        RegInfo {
            addr: addr.into(),
            queue: "queue".into(),
            session_id: session.map(str::to_owned),
            last_seen_ms: 1,
            has_pane: true,
        }
    }

    #[trace("FR-037-AC-9")]
    #[test]
    fn only_the_current_sessions_focus_is_kept_and_its_summary_is_dropped() {
        let registrations = [
            registration("h:w:current", Some("sid-now")),
            registration("h:w:replaced", Some("sid-new")),
            registration("h:w:unbound", None),
        ];
        let kept = current_focuses(
            vec![
                focus("h:w:current", "sid-now"),
                focus("h:w:replaced", "sid-old"),
                focus("h:w:unbound", "sid-any"),
                focus("h:w:gone", "sid-any"),
            ],
            &registrations,
        );
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["h:w:current"]);
        assert_eq!(kept["h:w:current"].summary, None);
        assert_eq!(kept["h:w:current"].target.id, "SWM-756");
    }
}
