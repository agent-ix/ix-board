// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Recorded fleet assignments and relay hooks of this host's roster lanes (FR-088).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use ix_trace_rs::implements;
use rusqlite::{Connection, OpenFlags};

use crate::fleet::{HookKind, contract::relay, ledger, live};
use crate::program_review::ProgramScope;

use super::super::event::{Empty, LaneAssigned, NewEvent, Payload, TurnEnded};
use super::super::model::{HostName, ItemId, LaneName, Source, Subject, Timestamp};
use super::{Adapter, Facts, Unreadable};

/// Only the program's lanes on the machine running ingest.
pub struct LaneRecords<'a> {
    scope: &'a ProgramScope,
    ledger: Option<PathBuf>,
}

impl<'a> LaneRecords<'a> {
    /// Read assignments from the local fleet ledger when present or explicitly configured.
    #[must_use]
    pub fn new(scope: &'a ProgramScope, path: Option<PathBuf>) -> Self {
        let ledger = path
            .or_else(|| {
                std::env::var_os("IX_BOARD_LEDGER_PATH")
                    .filter(|p| !p.is_empty())
                    .map(PathBuf::from)
            })
            .or_else(|| ledger::default_path().ok().filter(|p| p.exists()));
        Self { scope, ledger }
    }

    /// Programs without a roster supply no activity source by default.
    #[must_use]
    pub fn configured(&self) -> bool {
        !self.scope.lanes.is_empty()
            && local_host().is_none_or(|host| !self.local(&host).is_empty())
    }

    #[implements("FR-088-AC-23")]
    fn local(&self, host: &str) -> BTreeMap<String, String> {
        self.scope
            .lanes
            .iter()
            .filter(|lane| {
                lane.address
                    .split_once(':')
                    .is_some_and(|(machine, _)| machine.eq_ignore_ascii_case(host))
            })
            .map(|lane| (lane.address.to_lowercase(), lane.address.clone()))
            .collect()
    }
}

impl Adapter for LaneRecords<'_> {
    fn source(&self) -> Source {
        Source::Lane
    }

    #[implements("FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-11", "FR-088-AC-23")]
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let host =
            local_host().ok_or_else(|| Unreadable("cannot identify the local lane host".into()))?;
        let lanes = self.local(&host);
        if lanes.is_empty() {
            return Err(Unreadable("program has no roster lane on this host".into()));
        }
        let mut facts = Facts::default();
        let history = if let Some(path) = &self.ledger {
            ledger::check_compatible(path).map_err(|e| Unreadable(e.to_string()))?;
            let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| Unreadable(e.to_string()))?;
            assignments(&connection, &lanes, self.scope, since, &mut facts)?
        } else {
            History::new()
        };
        let mut cursor = None;
        // Bound a pass even if producers keep the stream full while we read.
        for _ in 0..=relay_core::ACTIVITY_MAX_EVENTS.div_ceil(live::SESSION_TURN_PAGE_SIZE) {
            let page = live::read_session_turn_page(cursor, Duration::from_secs(5))
                .map_err(|e| Unreadable(e.0))?;
            for entry in &page.entries {
                hook(entry, &lanes, &history, since, &mut facts)?;
            }
            if page.entries.len() < live::SESSION_TURN_PAGE_SIZE {
                return Ok(facts);
            }
            cursor = page.entries.last().and_then(|entry| {
                let (ms, seq) = entry.id.split_once('-')?;
                Some((ms.parse().ok()?, seq.parse().ok()?))
            });
            if cursor.is_none() {
                return Err(Unreadable("invalid relay activity stream id".into()));
            }
        }
        Err(Unreadable(
            "relay activity changed faster than the retained window".into(),
        ))
    }
}

fn local_host() -> Option<String> {
    if let Ok(host) = std::env::var("IX_BOARD_HOST")
        && !host.trim().is_empty()
    {
        return Some(host.trim().to_owned());
    }
    #[cfg(unix)]
    let system = Some(
        rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned(),
    );
    #[cfg(not(unix))]
    let system: Option<String> = None;
    system
        .or_else(|| std::env::var("HOSTNAME").ok())
        .map(|name| name.split('.').next().unwrap_or_default().trim().to_owned())
        .filter(|host| !host.is_empty())
}

// The ledger replaces all tickets on a lane at once. Retain empty sets too:
// a new assignment outside the program closes the previous one.
struct Assignment {
    replaced: Option<i64>,
    items: Vec<Subject>,
}

type History = BTreeMap<String, BTreeMap<i64, Assignment>>;

#[implements("FR-088-AC-2", "FR-088-AC-11", "FR-088-AC-23")]
fn assignments(
    connection: &Connection,
    lanes: &BTreeMap<String, String>,
    scope: &ProgramScope,
    since: Option<Timestamp>,
    facts: &mut Facts,
) -> Result<History, Unreadable> {
    let mut history = History::new();
    let tickets: BTreeSet<_> = scope
        .work_scope()
        .tickets()
        .into_iter()
        .chain(scope.plan.changes.iter().map(|c| c.ticket.clone()))
        .chain(
            scope
                .plan
                .batches
                .iter()
                .flat_map(|b| b.members.iter().cloned()),
        )
        .collect();
    let failure = |error: rusqlite::Error| Unreadable(format!("lane assignment history: {error}"));
    let mut select = connection
        .prepare(
            "SELECT lane,ticket,assigned_at,replaced_at FROM assignment_history
             ORDER BY assigned_at, id",
        )
        .map_err(failure)?;
    let mut rows = select.query([]).map_err(failure)?;
    while let Some(row) = rows.next().map_err(failure)? {
        let address: String = row.get(0).map_err(failure)?;
        let Some(lane) = lanes.get(&address.to_lowercase()) else {
            continue;
        };
        let assigned: Option<String> = row.get(1).map_err(failure)?;
        let at: i64 = row.get(2).map_err(failure)?;
        let replaced = row.get(3).map_err(failure)?;
        let mut items = Vec::new();
        for id in assigned
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
        {
            let Some(id) = tickets.iter().find(|t| t.eq_ignore_ascii_case(id)) else {
                continue;
            };
            let item = ItemId::new(id.clone()).map_err(|e| Unreadable(e.message))?;
            let subject = Subject::Change(item.to_ticket().map_err(|e| Unreadable(e.message))?);
            items.push(subject.clone());
            if since.is_some_and(|cut| at < cut.millis()) {
                continue;
            }
            let mut fact = lane_event(
                lane,
                at,
                &format!("assigned:{at}:{id}"),
                Payload::LaneAssigned(LaneAssigned { item }),
            )?;
            fact.related.push(subject);
            facts.facts.push(fact);
        }
        history
            .entry(lane.clone())
            .or_default()
            .insert(at, Assignment { replaced, items });
    }
    Ok(history)
}

#[implements("FR-088-AC-2", "FR-088-AC-11", "FR-088-AC-23")]
fn hook(
    entry: &live::SessionTurnStreamEntry,
    lanes: &BTreeMap<String, String>,
    history: &History,
    since: Option<Timestamp>,
    facts: &mut Facts,
) -> Result<(), Unreadable> {
    // The activity stream serves the entire fleet. Scope it before checking the hook.
    let Some(text) = entry.event_json.as_deref() else {
        return Ok(());
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Ok(());
    };
    let Some(lane) = value["addr"]
        .as_str()
        .and_then(|addr| lanes.get(&addr.to_lowercase()))
    else {
        return Ok(());
    };
    if since.is_some_and(|cut| {
        value["server_ms"]
            .as_i64()
            .is_some_and(|at| at < cut.millis())
    }) {
        return Ok(());
    }
    let raw = relay::event(text, 0)
        .map_err(|_| Unreadable(format!("unreadable relay activity {}", entry.id)))?;
    let payload = match raw.event.kind {
        HookKind::Stop | HookKind::Question => Payload::LaneTurnEnded(TurnEnded { branch: None }),
        HookKind::Idle => Payload::LaneWentQuiet(Empty {}),
        _ => return Ok(()),
    };
    let at = raw.event.server_ms;
    let mut fact = lane_event(lane, at, &entry.id, payload)?;
    if let Some((_, assignment)) = history
        .get(lane)
        .and_then(|rows| rows.range(..=at).next_back())
    {
        if assignment.items.is_empty() || assignment.replaced.is_some_and(|end| at >= end) {
            return Ok(());
        }
        fact.related.clone_from(&assignment.items);
    }
    facts.facts.push(fact);
    Ok(())
}

fn lane_event(lane: &str, at: i64, key: &str, payload: Payload) -> Result<NewEvent, Unreadable> {
    let build = || {
        let mut event = NewEvent::exact(
            &format!("{lane}:{key}"),
            Timestamp::from_millis(at)?,
            Subject::Lane(LaneName::new(lane)?),
            payload,
        )?;
        event.host = Some(HostName::new(lane.split(':').next().unwrap_or_default())?);
        Ok::<_, super::FactoryError>(event)
    };
    build().map_err(|e| Unreadable(e.message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::model::Ticket;
    use crate::program_review::LaneRef;
    use crate::work_scope::{Scope, ScopeRef, ScopeRefKind};
    use ix_trace_rs::trace;

    fn history_fixture(sql: &str) -> (tempfile::TempDir, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fleet.sqlite");
        drop(ledger::Ledger::open(&path, &crate::fleet::FleetConfig::default()).unwrap());
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch(sql).unwrap();
        (dir, connection)
    }

    fn roster() -> ProgramScope {
        let mut scope = ProgramScope::new("DEMO");
        for addr in ["local:DEMO:1", "remote:DEMO:1"] {
            scope.lanes.push(LaneRef {
                address: addr.into(),
                slots: None,
                binding: None,
            });
        }
        scope.scope = Some(Scope::new(
            vec![ScopeRef {
                kind: ScopeRefKind::Ticket,
                id: "DEMO-1".into(),
                label: None,
            }],
            None,
            "lead",
        ));
        scope
    }

    #[trace("FR-088-AC-2", "FR-088-AC-11", "FR-088-AC-23")]
    #[test]
    fn lane_assignment_history_filters_the_machine_program_and_source_time() {
        let (_directory, connection) = history_fixture(
            "INSERT INTO assignment_history(lane,ticket,assigned_at,replaced_at) VALUES
                ('local:DEMO:1','DEMO-1',10,20),
                ('remote:DEMO:1','DEMO-1',20,NULL),
                ('local:DEMO:2','DEMO-1',20,NULL),
                ('LOCAL:demo:1','DEMO-1,OTHER-2',20,NULL);",
        );
        let scope = roster();
        let lanes = LaneRecords::new(&scope, None).local("local");
        let mut facts = Facts::default();
        assignments(
            &connection,
            &lanes,
            &scope,
            Some(Timestamp::from_millis(20).unwrap()),
            &mut facts,
        )
        .unwrap();
        assert_eq!(facts.facts.len(), 1);
        let event = &facts.facts[0];
        assert_eq!(event.host.as_ref().unwrap().as_str(), "local");
        assert_eq!(event.event_time.unwrap().millis(), 20);
        assert_eq!(
            event.related,
            [Subject::Change(Ticket::new("DEMO-1").unwrap())]
        );
        assert!(matches!(&event.payload,Payload::LaneAssigned(a) if a.item.as_str()=="DEMO-1"));
    }

    #[trace("FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-11", "FR-088-AC-23")]
    #[test]
    fn lane_hooks_retain_source_ids_and_report_only_local_stops_and_idle_prompts() {
        let roster = roster();
        let lanes = LaneRecords::new(&roster, None).local("local");
        let mut output = Facts::default();
        let cut = Timestamp::from_millis(100).unwrap();
        let mut feed = |id: &str, lane: &str, kind: &str, at: i64| {
            let entry = live::SessionTurnStreamEntry {
                id: id.into(),
                event_json: Some(
                    serde_json::json!({
                        "kind":kind, "addr":lane, "server_ms":at
                    })
                    .to_string(),
                ),
            };
            hook(&entry, &lanes, &History::new(), Some(cut), &mut output)
        };
        feed("90-0", "remote:DEMO:1", "bad", 110).unwrap();
        feed("90-1", "local:DEMO:1", "bad", 99).unwrap();
        feed("100-0", "local:DEMO:1", "stop", 100).unwrap();
        feed("100-0", "local:DEMO:1", "stop", 100).unwrap();
        feed("100-1", "local:DEMO:1", "idle", 100).unwrap();
        feed("100-2", "local:DEMO:1", "prompt", 100).unwrap();
        assert!(feed("100-3", "local:DEMO:1", "bad", 100).is_err());
        assert_eq!(output.facts.len(), 3);
        let first = &output.facts[0];
        assert_eq!(first, &output.facts[1]);
        assert_ne!(first.id, output.facts[2].id);
        assert_eq!(first.event_time, Some(cut));
        assert_eq!(first.host.as_ref().unwrap().as_str(), "local");
        assert!(matches!(&first.payload, Payload::LaneTurnEnded(_)));
        assert!(matches!(
            &output.facts[2].payload,
            Payload::LaneWentQuiet(_)
        ));
    }

    #[trace("FR-088-AC-2", "FR-088-AC-11", "FR-088-AC-23")]
    #[test]
    fn hooks_follow_current_assignment_even_before_since_and_stop_at_replacement() {
        let (_directory, connection) = history_fixture(
            "INSERT INTO assignment_history(lane,ticket,assigned_at,replaced_at) VALUES
                ('local:DEMO:1','DEMO-1',10,20),
                ('local:DEMO:1','OTHER-2',20,30),
                ('local:DEMO:1','DEMO-1,DEMO-2,OTHER-2',30,35);",
        );
        let mut scope = roster();
        scope.scope.as_mut().unwrap().refs.push(ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: "DEMO-2".into(),
            label: None,
        });
        let lanes = LaneRecords::new(&scope, None).local("local");
        let mut output = Facts::default();
        let cut = Some(Timestamp::from_millis(15).unwrap());
        let history = assignments(&connection, &lanes, &scope, cut, &mut output).unwrap();
        assert_eq!(output.facts.len(), 2);
        for at in [14, 15, 15, 20, 29, 30, 35] {
            let entry = live::SessionTurnStreamEntry {
                id: format!("{at}-0"),
                event_json: Some(
                    serde_json::json!({"kind":"stop","addr":"local:DEMO:1","server_ms":at})
                        .to_string(),
                ),
            };
            hook(&entry, &lanes, &history, cut, &mut output).unwrap();
        }
        assert_eq!(output.facts.len(), 5);
        assert_eq!(output.facts[2], output.facts[3]);
        assert_eq!(output.facts[2].event_time, cut);
        assert_eq!(output.facts[4].event_time.unwrap().millis(), 30);
        let ticket = |id: &str| Subject::Change(Ticket::new(id).unwrap());
        assert_eq!(output.facts[2].related, [ticket("DEMO-1")]);
        assert_eq!(
            output.facts[4].related,
            [ticket("DEMO-1"), ticket("DEMO-2")]
        );
    }

    #[trace("FR-088-AC-6", "FR-088-AC-23")]
    #[test]
    fn no_local_roster_or_missing_explicit_ledger_is_unreadable_without_creating_files() {
        let mut scope = roster();
        scope.lanes.truncate(1);
        let host = local_host().unwrap();
        scope.lanes[0].address = format!("{host}_remote:DEMO:1");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("absent.sqlite");
        let empty = LaneRecords::new(&scope, Some(path.clone()));
        assert!(!empty.configured());
        assert!(empty.read(None).is_err());
        scope.lanes[0].address = format!("{host}:DEMO:1");
        let local = LaneRecords::new(&scope, Some(path.clone()));
        assert!(local.configured());
        assert!(local.read(None).is_err());
        assert!(!path.exists());
    }
}
