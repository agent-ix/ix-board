// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet assign`: send, store the FR-072 list, record the ledger row and return. Most cases run
//! on an in-memory bus; consumer controls use a throwaway Redis fixture.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/relay.rs"]
mod relay_support;

use ix_board::block::BlockSlug;
use ix_board::fleet::FleetConfig;
use ix_board::fleet::assign::block::{assign_block, seed_block};
use ix_board::fleet::assign::{
    AssignBus, AssignCaller, AssignError, AssignLedger, AssignReport, AssignRequest, AssignWriter,
    NoLedger, RegistryView, SendFailure, assign, assignment_batch, assignment_text, render_text,
};
use ix_board::fleet::ledger::AssignSink;
use ix_board::fleet::observed::ObservedEvent;
use ix_board::program_review::AssignmentMode;
use ix_board::retro::sources::RelaySource;
use ix_board::tracker::{LabelChange, Ticket, Tracker};
use ix_board::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_board::{Issue, IssueBatch, IssueId, ProjectId, TeamKey, WorkflowStateType};
use ix_trace_rs::trace;
use redis::Commands;
use relay_core::fleet::FleetLane;
use relay_core::receipts::{ReceiptEvent, ReceiptOutcome, ReceiptRequest};
use relay_core::{AgentName, DirectoryRead, HerdrPlaceIds, Message, Place, Registration, Relay};
use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::Command;

const LANE: &str = "host-c:SWM:one";
const OTHER: &str = "host-c:SWM:two";
const ORCHESTRATOR: &str = "host-c:SWM:orch";

fn issue(id: &str, state: &str, kind: WorkflowStateType, description: &str) -> Issue {
    Issue {
        id: IssueId(format!("uuid-{id}")),
        identifier: id.into(),
        title: format!("Title of {id}"),
        description: Some(description.into()),
        state: state.into(),
        state_name: state.into(),
        state_type: kind,
        parent_id: None,
        team_key: TeamKey("SWM".into()),
        assignee_id: None,
        assignee_name: None,
        project_id: Some(ProjectId("p".into())),
        project_milestone_id: None,
        priority: 2.0,
        sort_order: 0.0,
        blocked_by: vec![],
        created_at: None,
        updated_at: None,
        attachment_urls: vec![],
        attachments_complete: true,
        labels: Vec::new(),
        labels_complete: true,
        started_at: None,
        completed_at: None,
        pull_requests: Vec::new(),
    }
}

fn open(id: &str) -> Issue {
    issue(
        id,
        "Coding",
        WorkflowStateType::Started,
        &format!("Do {id}.\n\nAcceptance criteria:\n- [ ] first\n- [ ] second"),
    )
}

fn batch(issues: Vec<Issue>) -> IssueBatch {
    IssueBatch {
        issues,
        missing: vec![],
        complete: true,
    }
}

fn caller(lane: &str) -> AssignCaller {
    AssignCaller::new(&"host-c".parse().unwrap(), Some(lane.parse().unwrap()))
}

fn orchestrator() -> AssignCaller {
    caller(ORCHESTRATOR)
}

fn ticket_scope(tickets: &[&str]) -> Scope {
    Scope::new(
        tickets
            .iter()
            .map(|t| ScopeRef {
                kind: ScopeRefKind::Ticket,
                id: (*t).to_owned(),
                label: None,
            })
            .collect(),
        None,
        ORCHESTRATOR,
    )
}

fn request(lane: &str, tickets: &[&str]) -> AssignRequest {
    AssignRequest {
        lane: lane.to_owned(),
        scope: ticket_scope(tickets),
        orchestrator: Some(ORCHESTRATOR.to_owned()),
        keep_description: false,
        roster_lanes: None,
        block: None,
        assignment: ix_board::program_review::AssignmentMode::ReadyQueue,
    }
}

/// An in-memory relay: one registry, the FR-072 lists and the sent messages.
struct MemBus {
    stale: bool,
    registrations: usize,
    session: usize,
    lists: BTreeMap<String, Vec<String>>,
    descriptions: BTreeMap<String, Option<String>>,
    sent: Vec<Message>,
    fail_send: bool,
    fail_write: bool,
    /// Commit, then lose the reply.
    lose_reply: bool,
    /// After an assign call, fail every held-scope read.
    fail_scopes_after_assign: bool,
    /// The full scope the last commit stored per lane (lower case).
    stored: BTreeMap<String, Scope>,
    calls: Vec<&'static str>,
}

impl MemBus {
    fn new() -> Self {
        Self {
            stale: false,
            registrations: 1,
            session: 0,
            lists: BTreeMap::new(),
            descriptions: BTreeMap::new(),
            sent: Vec::new(),
            fail_send: false,
            fail_write: false,
            lose_reply: false,
            fail_scopes_after_assign: false,
            stored: BTreeMap::new(),
            calls: Vec::new(),
        }
    }
}

impl AssignBus for MemBus {
    fn registry(&mut self) -> Result<RegistryView, String> {
        self.calls.push("registry");
        Ok(RegistryView {
            now_ms: 1_000,
            lanes: [LANE, OTHER]
                .into_iter()
                .map(|address| FleetLane {
                    address: address.into(),
                    stale: self.stale,
                })
                .collect(),
            registrations: (0..self.registrations)
                .map(|n| {
                    (
                        format!("session/x{}", self.session + n).parse().unwrap(),
                        LANE.into(),
                    )
                })
                .collect(),
        })
    }
    fn lane_scopes(&mut self) -> Result<BTreeMap<String, Scope>, String> {
        self.calls.push("lane_scopes");
        if self.fail_scopes_after_assign && self.calls.contains(&"assign") {
            return Err("relay unreachable".into());
        }
        Ok(self
            .lists
            .iter()
            .map(|(lane, tickets)| {
                let tickets: Vec<&str> = tickets.iter().map(String::as_str).collect();
                let stored = self
                    .stored
                    .get(&lane.to_lowercase())
                    .filter(|stored| stored.tickets() == *tickets)
                    .cloned();
                let scope = stored.unwrap_or_else(|| {
                    let mut scope = ticket_scope(&tickets);
                    scope.description = self.descriptions.get(lane).cloned().flatten();
                    scope
                });
                (lane.to_lowercase(), scope)
            })
            .collect())
    }
    fn receipt_history(&mut self, _: i64) -> Result<(Vec<ReceiptEvent>, Vec<String>), String> {
        self.calls.push("receipts");
        Ok((vec![], vec![]))
    }
    fn lane_events(&mut self, _: &str) -> Result<Vec<ObservedEvent>, String> {
        self.calls.push("events");
        Ok(vec![])
    }
}

impl AssignWriter for MemBus {
    fn lane_revision(&mut self, _: &str) -> Result<u64, String> {
        self.calls.push("revision");
        Ok(7)
    }

    fn assign(
        &mut self,
        lane: &str,
        scope: &Scope,
        msg: &Message,
        revision: u64,
    ) -> Result<i64, SendFailure> {
        self.calls.push("assign");
        assert_eq!(revision, 7);
        if self.fail_send {
            return Err("injected send failure".into());
        }
        if self.fail_write {
            return Err(SendFailure::refused("stale scope revision"));
        }
        self.sent.push(msg.clone());
        self.lists.insert(lane.to_owned(), scope.tickets());
        self.descriptions
            .insert(lane.to_owned(), scope.description.clone());
        let mut stored = scope.clone();
        stored.set_at_ms = 1_000;
        self.stored.insert(lane.to_lowercase(), stored);
        if self.lose_reply {
            return Err("relay reply lost".into());
        }
        Ok(1_000)
    }

    fn write_scope(&mut self, lane: &str, scope: &Scope, revision: u64) -> Result<Scope, String> {
        self.calls.push("write_scope");
        assert_eq!(revision, 7);
        if self.fail_write {
            return Err("stale scope revision".into());
        }
        self.lists.insert(lane.to_owned(), scope.tickets());
        self.descriptions
            .insert(lane.to_owned(), scope.description.clone());
        let mut stored = scope.clone();
        stored.set_at_ms = 2_000;
        Ok(stored)
    }
}

/// A throwaway ledger file and the production writer for it.
struct Ledger {
    _dir: tempfile::TempDir,
    path: PathBuf,
    config: FleetConfig,
}

impl Ledger {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ledger.sqlite3");
        let config = FleetConfig {
            ledger_path: Some(path.clone()),
            ..FleetConfig::default()
        };
        Self {
            _dir: dir,
            path,
            config,
        }
    }

    fn sink(&self) -> AssignSink {
        AssignSink::at(self.path.clone(), &self.config)
    }

    /// `(lane, ticket, assigned_at, replaced_at)` in insertion order.
    fn rows(&self) -> Vec<(String, String, i64, Option<i64>)> {
        if !self.path.exists() {
            return Vec::new();
        }
        let connection = rusqlite::Connection::open(&self.path).unwrap();
        let mut statement = connection
            .prepare(
                "SELECT lane, ticket, assigned_at, replaced_at FROM assignment_history ORDER BY id",
            )
            .unwrap();
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }
}

/// A ledger that refuses every write.
struct FailingLedger;

impl AssignLedger for FailingLedger {
    fn record(&mut self, _: &AssignReport) -> Result<(), String> {
        Err("injected ledger failure".into())
    }
    fn recorded(&mut self, _: &str, _: i64) -> Result<bool, String> {
        Err("injected ledger failure".into())
    }
}

#[trace("FR-035-AC-1", "FR-035-AC-2", "FR-035-AC-5", "FR-035-AC-7")]
#[test]
fn a_sent_assignment_stores_the_list_records_the_row_and_returns_without_waiting() {
    let mut bus = MemBus::new();
    let ledger = Ledger::new();
    let report = assign(
        &mut bus,
        &mut ledger.sink(),
        &request(LANE, &["SWM-211", "SWM-212"]),
        &batch(vec![open("SWM-211"), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap();

    assert!(report.succeeded(), "{report:#?}");
    assert!(render_text(&report).starts_with("sent lane=host-c:SWM:one tickets=SWM-211,SWM-212"));
    assert_eq!(bus.lists[LANE], ["SWM-211", "SWM-212"]);
    assert_eq!(
        bus.calls,
        ["registry", "revision", "lane_scopes", "assign"],
        "the command neither waits nor reads receipts or lane events"
    );
    let [message] = bus.sent.as_slice() else {
        panic!("{:?}", bus.sent)
    };
    let body = &message.text;
    let want_211 = "Description:\nDo SWM-211.\n\nAcceptance criteria:\n- [ ] first\n- [ ] second\n";
    assert!(body.contains(want_211), "{body}");
    assert!(body.find("SWM-211 ===").unwrap() < body.find("SWM-212 ===").unwrap());
    assert!(body.contains("Title: Title of SWM-212\nState: Coding\n"));
    assert!(
        !body.contains("within"),
        "no acknowledgement deadline: {body}"
    );
    assert_eq!(
        ledger.rows(),
        [(LANE.to_owned(), "SWM-211,SWM-212".to_owned(), 1_000, None)]
    );

    let second = assign(
        &mut bus,
        &mut ledger.sink(),
        &request(LANE, &["SWM-213"]),
        &batch(vec![open("SWM-213")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(second.previous_tickets, ["SWM-211", "SWM-212"]);
    assert_eq!(bus.lists[LANE], ["SWM-213"]);
    let rows = ledger.rows();
    assert_eq!(rows.len(), 2, "the ledger keeps both lists");
    assert_eq!(rows[0].3, Some(1_000));
    assert_eq!(rows[1].1, "SWM-213");
    assert_eq!(rows[1].3, None);
}

#[trace("FR-055-AC-23")]
#[test]
fn an_assignment_without_a_description_keeps_the_lanes_and_empty_clears_it() {
    let mut bus = MemBus::new();
    let send = |bus: &mut MemBus, description: Option<&str>| {
        let mut req = request(LANE, &["SWM-211"]);
        req.keep_description = description.is_none();
        req.scope.description = description
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        assign(
            bus,
            &mut NoLedger,
            &req,
            &batch(vec![open("SWM-211")]),
            &orchestrator(),
        )
        .unwrap()
    };
    // A new description replaces it and is shown.
    let report = send(&mut bus, Some("alpha"));
    assert_eq!(bus.descriptions[LANE].as_deref(), Some("alpha"));
    assert!(render_text(&report).contains("description: alpha"));
    // No description: the lane's current description is kept, sent and shown.
    let report = send(&mut bus, None);
    assert_eq!(bus.descriptions[LANE].as_deref(), Some("alpha"));
    assert_eq!(report.scope.description.as_deref(), Some("alpha"));
    assert!(bus.sent.last().unwrap().text.contains("Description: alpha"));
    // An empty description clears it.
    let report = send(&mut bus, Some(""));
    assert_eq!(bus.descriptions[LANE], None);
    assert!(render_text(&report).contains("description: (none)"));
}

#[trace("FR-035-AC-3")]
#[test]
fn a_send_failure_writes_no_list_and_no_row() {
    let mut bus = MemBus::new();
    bus.fail_send = true;
    let ledger = Ledger::new();
    let error = assign(
        &mut bus,
        &mut ledger.sink(),
        &request(LANE, &["SWM-211"]),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::Send(_)), "{error}");
    assert!(error.operational());
    assert!(bus.lists.is_empty());
    assert!(bus.sent.is_empty());
    assert!(ledger.rows().is_empty());
}

#[trace("FR-035-AC-3", "FR-055-AC-14")]
#[test]
fn a_competing_scope_edit_prevents_enqueue_and_the_ledger_write() {
    let mut bus = MemBus::new();
    bus.fail_write = true;
    let ledger = Ledger::new();
    let error = assign(
        &mut bus,
        &mut ledger.sink(),
        &request(LANE, &["SWM-211"]),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::NotCommitted(_)), "{error}");
    assert!(error.to_string().contains("stale scope revision"));
    assert!(error.operational());
    assert!(bus.sent.is_empty());
    assert!(bus.lists.is_empty());
    assert!(ledger.rows().is_empty());
}

#[trace("FR-035-AC-14")]
#[test]
fn a_ledger_failure_after_the_send_is_a_defect_and_a_failed_result() {
    let mut bus = MemBus::new();
    let report = assign(
        &mut bus,
        &mut FailingLedger,
        &request(LANE, &["SWM-211"]),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    assert!(
        report
            .defects
            .iter()
            .any(|d| d.kind == "ledger_unwritable" && d.detail.contains("injected ledger failure"))
    );
    assert!(!report.succeeded());
    assert!(render_text(&report).starts_with("queued, ledger_unwritable lane="));
    assert_eq!(bus.lists[LANE], ["SWM-211"], "the list is stored");
}

#[trace("FR-035-AC-4")]
#[test]
fn refusals_before_the_send_name_the_holding_lane_and_send_nothing() {
    let mut bus = MemBus::new();
    bus.lists.insert(OTHER.into(), vec!["SWM-211".into()]);
    let all = batch(vec![
        open("SWM-211"),
        open("SWM-212"),
        issue("SWM-300", "Done", WorkflowStateType::Completed, "x"),
        issue("SWM-301", "Canceled", WorkflowStateType::Canceled, "x"),
        issue("SWM-302", "Merged", WorkflowStateType::Started, "x"),
    ]);
    let mut run = |tickets: &[&str]| {
        assign(
            &mut bus,
            &mut NoLedger,
            &request(LANE, tickets),
            &all,
            &orchestrator(),
        )
        .unwrap_err()
    };
    match run(&["SWM-212", "SWM-211"]) {
        error @ AssignError::AssignedElsewhere { .. } => {
            assert!(!error.to_string().contains("scope clear"), "{error}");
            let AssignError::AssignedElsewhere {
                ticket,
                lane,
                off_roster,
            } = error
            else {
                unreachable!()
            };
            assert_eq!(ticket, "SWM-211");
            assert_eq!(lane, OTHER.to_lowercase());
            assert!(!off_roster, "an unread roster names no off-roster holder");
        }
        other => panic!("{other}"),
    }
    for closed in ["SWM-300", "SWM-301", "SWM-302"] {
        assert!(matches!(run(&[closed]), AssignError::Closed { .. }));
    }
    assert!(matches!(run(&["SWM-999"]), AssignError::Unreadable(_)));
    assert!(bus.sent.is_empty());
    assert!(!bus.lists.contains_key(LANE));
    for (roster, off) in [
        (vec![OTHER.to_lowercase()], false),
        (vec![LANE.to_lowercase()], true),
    ] {
        let mut listed = request(LANE, &["SWM-211"]);
        listed.roster_lanes = Some(roster.into_iter().collect());
        let refused = assign(&mut bus, &mut NoLedger, &listed, &all, &orchestrator()).unwrap_err();
        assert!(
            matches!(refused, AssignError::AssignedElsewhere { off_roster, .. } if off_roster == off)
        );
        let text = refused.to_string();
        assert_eq!(
            text.contains(&format!(
                "ix-board scope clear --lane {}",
                OTHER.to_lowercase()
            )),
            off,
            "{text}"
        );
    }
}

#[trace("FR-035-AC-9")]
#[test]
fn a_first_ticket_id_of_65_bytes_fails_before_any_send() {
    let mut bus = MemBus::new();
    let long = format!("SWM-{}", "1".repeat(61));
    assert_eq!(long.len(), 65);
    let error = assign(
        &mut bus,
        &mut NoLedger,
        &request(LANE, &[&long]),
        &batch(vec![open(&long)]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::Refused(_)), "{error}");
    assert!(bus.sent.is_empty());
}

#[trace("FR-035-AC-13")]
#[test]
fn unsafe_text_is_refused_even_for_an_oversized_delivery() {
    let mut bus = MemBus::new();
    let big = issue(
        "SWM-211",
        "Coding",
        WorkflowStateType::Started,
        &format!("{}\u{202E}", "x".repeat(5_000)),
    );
    let bad = issue(
        "SWM-212",
        "Coding",
        WorkflowStateType::Started,
        "a\u{202E}b",
    );
    for (ticket, issue) in [("SWM-211", big), ("SWM-212", bad)] {
        let error = assign(
            &mut bus,
            &mut NoLedger,
            &request(LANE, &[ticket]),
            &batch(vec![issue]),
            &orchestrator(),
        )
        .unwrap_err();
        assert!(matches!(error, AssignError::Text(_)), "{error}");
    }
    assert!(bus.sent.is_empty());
}

#[test]
#[trace("FR-035-AC-13", "FR-035-AC-18")]
fn oversized_assignment_sends_one_compact_order_and_keeps_the_full_scope() {
    let mut bus = MemBus::new();
    let big = issue(
        "SWM-211",
        "Coding",
        WorkflowStateType::Started,
        &"x".repeat(5_000),
    );
    let request = request(LANE, &["SWM-211", "SWM-212"]);
    assign(
        &mut bus,
        &mut NoLedger,
        &request,
        &batch(vec![big.clone(), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(bus.sent.len(), 1);
    let message = &bus.sent[0].text;
    assert!(message.len() <= relay_core::MAX_MESSAGE_BYTES);
    assert!(message.contains("ticket:SWM-211 ticket:SWM-212"));
    assert!(message.contains("ix-board scope show"));
    assert!(message.contains("ix-board issues"));
    assert_eq!(bus.lists[LANE], ["SWM-211", "SWM-212"]);
    let mut large = request.scope.clone();
    large.refs = vec![large.refs[0].clone(); 500];
    assert!(matches!(
        assignment_text(LANE, &large, &[&big], None),
        Err(AssignError::Text(_))
    ));
}

#[test]
#[trace("FR-035-AC-17")]
fn assignment_requires_one_fresh_snapshot_and_every_reference_in_scope() {
    let program = ticket_scope(&["SWM-211"]);
    let mut child = open("SWM-212");
    child.parent_id = Some(IssueId("uuid-SWM-211".into()));
    let snapshot = ix_board::WorkspaceSnapshot {
        issues: vec![open("SWM-211"), child, open("SWM-213")],
        projects: vec![],
        fetched_at: 1_000,
    };
    let lane = ticket_scope(&["SWM-212"]);
    let found = assignment_batch(Some(&program), &lane.refs, &snapshot, false, 1_001).unwrap();
    assert_eq!(found.issues[0].identifier, "SWM-212");
    assert!(assignment_batch(None, &lane.refs, &snapshot, false, 1_001).is_err());
    assert!(assignment_batch(Some(&program), &lane.refs, &snapshot, true, 1_001).is_err());
    assert!(assignment_batch(Some(&program), &lane.refs, &snapshot, false, 1_301).is_err());
    let mut mixed = ticket_scope(&["SWM-212", "SWM-213"]);
    assert!(assignment_batch(Some(&program), &mixed.refs, &snapshot, false, 1_001).is_err());
    mixed.refs[1].kind = ScopeRefKind::Project;
    mixed.refs[1].id = "p".into();
    assert!(assignment_batch(Some(&program), &mixed.refs, &snapshot, false, 1_001).is_err());
    assert!(assignment_batch(Some(&mixed), &mixed.refs, &snapshot, false, 1_001).is_ok());
}

#[trace("FR-035-AC-8", "FR-035-AC-13", "FR-055-AC-11")]
#[test]
fn a_non_orchestrator_an_own_lane_a_stale_host_and_no_recipient_refuse_before_any_send() {
    let issues = batch(vec![open("SWM-211")]);
    let req = request(LANE, &["SWM-211"]);
    let mut bus = MemBus::new();
    assert!(matches!(
        assign(&mut bus, &mut NoLedger, &req, &issues, &caller(OTHER)).unwrap_err(),
        AssignError::NotOrchestrator(_)
    ));
    let unrostered = AssignRequest {
        orchestrator: None,
        ..req.clone()
    };
    assert!(matches!(
        assign(
            &mut bus,
            &mut NoLedger,
            &unrostered,
            &issues,
            &orchestrator()
        )
        .unwrap_err(),
        AssignError::NotOrchestrator(_)
    ));
    let own = AssignRequest {
        orchestrator: Some(LANE.to_owned()),
        ..req.clone()
    };
    assert!(matches!(
        assign(&mut bus, &mut NoLedger, &own, &issues, &caller(LANE)).unwrap_err(),
        AssignError::OwnLane
    ));
    let mut stale = MemBus::new();
    stale.stale = true;
    let error = assign(&mut stale, &mut NoLedger, &req, &issues, &orchestrator()).unwrap_err();
    assert!(
        error.to_string().starts_with("host_registry_stale"),
        "{error}"
    );
    let mut two = MemBus::new();
    two.registrations = 2;
    assert!(matches!(
        assign(&mut two, &mut NoLedger, &req, &issues, &orchestrator()).unwrap_err(),
        AssignError::NoRecipient(_)
    ));
    for fake in [&bus, &stale, &two] {
        assert!(!fake.calls.contains(&"assign"));
    }
}

#[trace("FR-035-AC-7")]
#[test]
fn same_millisecond_orders_retain_each_distinct_claim_and_replay_once() {
    let ledger = Ledger::new();
    let mut bus = MemBus::new();
    let commit = |bus: &mut MemBus, req: &AssignRequest, batch: &IssueBatch| {
        assign(bus, &mut ledger.sink(), req, batch, &orchestrator()).unwrap()
    };
    let mut req = request(LANE, &[]);
    req.scope.refs.push(ScopeRef {
        kind: ScopeRefKind::Project,
        id: "330e8400-e29b-41d4-a716-446655440000".to_owned(),
        label: None,
    });
    let empty = batch(vec![]);
    let first = commit(&mut bus, &req, &empty);
    req.scope.refs[0].id = "330e8400-e29b-41d4-a716-446655440001".to_owned();
    let second = commit(&mut bus, &req, &empty);
    assert_ne!(first.delivery_claim, second.delivery_claim);
    req.scope.description = Some("review".to_owned());
    let third = commit(&mut bus, &req, &empty);
    bus.session += 1;
    let fourth = commit(&mut bus, &req, &empty);
    assert_ne!(third.delivery_claim, fourth.delivery_claim);
    assert_eq!(ledger.rows().len(), 4);
    let ticket = request(LANE, &["SWM-211"]);
    let mut issues = batch(vec![open("SWM-211")]);
    commit(&mut bus, &ticket, &issues);
    issues.issues[0].title.push_str(" updated");
    let latest = commit(&mut bus, &ticket, &issues);
    let replay = commit(&mut bus, &ticket, &issues);
    assert_eq!(latest.delivery_claim, replay.delivery_claim);
    let rows = ledger.rows();
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row.2 == 1_000));
    assert!(rows[..5].iter().all(|row| row.3 == Some(1_000)));
    assert_eq!(rows[5].3, None);
}

fn register(relay: &mut Relay, session: &str, tab: &str) -> (AgentName, String) {
    let machine = "host-c".parse().unwrap();
    let session_id: relay_core::SessionId = session.parse().unwrap();
    let name = AgentName::for_session(&machine, &session_id);
    let reg = Registration {
        name: name.clone(),
        machine: machine.clone(),
        kind: "claude".into(),
        session_id: Some(session_id.clone()),
        cwd: None,
        codex_home: None,
        herdr_pane: Some("w1:p1".parse().unwrap()),
        place: Some(Place {
            workspace: "SWM".into(),
            tab: tab.into(),
            herdr_ids: Some(HerdrPlaceIds {
                workspace: "w1".parse().unwrap(),
                tab: "w1:t1".parse().unwrap(),
                pane: "w1:p1".parse().unwrap(),
                session_id,
                verified_at_ms: 1,
            }),
        }),
        last_seen_ms: 1,
    };
    relay.register(&reg).unwrap();
    let addr = reg.verified_place().unwrap().address(&machine).to_string();
    (name, addr)
}

#[trace("FR-035-AC-1", "FR-035-AC-5")]
#[trace("FR-035-AC-7", "FR-055-AC-14")]
#[test]
fn the_relay_holds_the_sent_message_and_the_ordered_list() {
    let fixture = relay_support::TestRelay::with_programs([]);
    eprintln!("private assignment relay: {}", fixture.url);
    let mut relay = fixture.connect();
    let (name, addr) = register(&mut relay, "s-one", "one");
    let ledger = Ledger::new();
    let report = assign(
        &mut relay,
        &mut ledger.sink(),
        &request(&addr, &["SWM-211", "SWM-212"]),
        &batch(vec![open("SWM-211"), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap();
    assert!(report.succeeded(), "{report:#?}");
    let scope = relay.lane_scope(&addr).unwrap().unwrap();
    assert_eq!(
        scope.refs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["SWM-211", "SWM-212"]
    );
    assert_eq!(scope.set_by, ORCHESTRATOR);
    assert_eq!(report.sent_at_ms, scope.set_at_ms);
    assert_eq!(report.scope.set_at_ms, scope.set_at_ms);
    let replay = assign(
        &mut relay,
        &mut ledger.sink(),
        &request(&addr, &["SWM-211", "SWM-212"]),
        &batch(vec![open("SWM-211"), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(replay.sent_at_ms, report.sent_at_ms);
    let (held, revision) = ix_board::fleet::lane_scope::read_versioned(&mut relay, &addr).unwrap();
    assert_eq!(revision, 1);
    assert_eq!(held.as_ref(), Some(&report.scope));
    assert!(ix_board::fleet::lane_scope::clear(&mut relay, &addr, 0).is_err());
    assert!(ix_board::fleet::lane_scope::write(&mut relay, &addr, &report.scope, 0).is_err());
    assert_eq!(relay.lane_scope(&addr).unwrap(), Some(scope));
    assert_eq!(relay.inbox_len(&name).unwrap(), 1);
    assert_eq!(ledger.rows().len(), 1);
    let first = relay
        .peek_inbox(&name, NonZeroUsize::new(10).unwrap())
        .unwrap();
    assert!(first.rejected.is_empty());
    let stamp = first.messages[0].assignment.as_ref().unwrap();
    assert_eq!(
        stamp.authority.as_ref(),
        Some(&ORCHESTRATOR.parse().unwrap())
    );
    assert_eq!(stamp.lane, addr.parse().unwrap());
    assert_eq!(stamp.recipient, name);
    assert_eq!(stamp.session.as_str(), "s-one");
    assert_eq!(stamp.revision, revision);
    assert_eq!(
        stamp.digest,
        report
            .delivery_claim
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    let original = stamp.clone();
    let next = assign(
        &mut relay,
        &mut ledger.sink(),
        &request(&addr, &["SWM-213"]),
        &batch(vec![open("SWM-213")]),
        &orchestrator(),
    )
    .unwrap();
    let queued = relay
        .peek_inbox(&name, NonZeroUsize::new(10).unwrap())
        .unwrap();
    assert!(queued.rejected.is_empty());
    assert_eq!(queued.messages.len(), 2);
    assert_eq!(queued.messages[0].assignment.as_ref(), Some(&original));
    let replacement = queued.messages[1].assignment.as_ref().unwrap();
    assert_eq!(replacement.authority, original.authority);
    assert_eq!(replacement.recipient, original.recipient);
    assert_eq!(replacement.session, original.session);
    assert_eq!(replacement.revision, revision + 1);
    assert_ne!(replacement.digest, original.digest);
    assert_eq!(
        relay.lane_scope(&addr).unwrap().unwrap().refs[0].id,
        "SWM-213"
    );
    assert_eq!(ledger.rows().len(), 2);
    assert_ne!(report.delivery_claim, next.delivery_claim);
    let replay = assign(
        &mut relay,
        &mut ledger.sink(),
        &request(&addr, &["SWM-213"]),
        &batch(vec![open("SWM-213")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(replay.sent_at_ms, next.sent_at_ms);
    assert_eq!(relay.inbox_len(&name).unwrap(), 2);
    assert_eq!(ledger.rows().len(), 2);
}

fn relay_namespace(fixture: &relay_support::TestRelay) -> BTreeMap<String, Vec<u8>> {
    let mut connection = redis::Client::open(fixture.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let keys: Vec<String> = connection.keys(format!("{}*", fixture.prefix)).unwrap();
    keys.into_iter()
        .map(|key| {
            let bytes = redis::cmd("DUMP").arg(&key).query(&mut connection).unwrap();
            (key, bytes)
        })
        .collect()
}

fn assert_retro_peek(
    fixture: &relay_support::TestRelay,
    address: &str,
    expected: Result<Vec<i64>, String>,
) {
    let before = relay_namespace(fixture);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "retro_peek_reads_legacy_and_managed_envelopes_without_settlement",
            "--nocapture",
            "--test-threads=4",
        ])
        .env("IX_BOARD_RELAY_PEEK_PROBE", address)
        .env(
            "IX_BOARD_RELAY_PEEK_EXPECTED",
            serde_json::to_string(&expected).unwrap(),
        );
    fixture.env(&mut command);
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("1 passed"), "{stdout}");
    assert_eq!(
        relay_namespace(fixture),
        before,
        "peek must change no relay record"
    );
    eprintln!("retro peek child executed: {expected:?}; namespace unchanged");
}

#[trace("FR-024-AC-11")]
#[test]
fn retro_peek_reads_legacy_and_managed_envelopes_without_settlement() {
    if let Ok(address) = std::env::var("IX_BOARD_RELAY_PEEK_PROBE") {
        let expected: Result<Vec<i64>, String> =
            serde_json::from_str(&std::env::var("IX_BOARD_RELAY_PEEK_EXPECTED").unwrap()).unwrap();
        assert_eq!(
            ix_board::retro::live::LiveRelay.pending_sent_at_ms(&address),
            expected
        );
        return;
    }
    let fixture = relay_support::TestRelay::with_programs([]);
    eprintln!("private peek/send relay: {}", fixture.url);
    let mut relay = fixture.connect();
    let (name, address) = register(&mut relay, "peek-recipient", "one");
    assign(
        &mut relay,
        &mut NoLedger,
        &request(&address, &["SWM-211"]),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    // The legacy wire has neither optional field; use the shared decoder.
    let legacy: Message = serde_json::from_str(&format!(
        r#"{{"from":"fixture","to":"{name}","text":"legacy","sent_at_ms":111}}"#
    ))
    .unwrap();
    assert!(legacy.assignment.is_none());
    relay.send(&legacy).unwrap();
    let registration = relay
        .agents()
        .unwrap()
        .registrations
        .into_iter()
        .find(|registration| registration.name == name)
        .unwrap();
    let observation = relay
        .begin_directory_observation(&registration.machine)
        .unwrap();
    assert!(
        relay
            .publish_directory(
                &registration.machine,
                observation,
                std::slice::from_ref(&registration),
            )
            .unwrap()
    );
    let DirectoryRead::Unique(recipient) = relay
        .directory_recipient(&address.parse().unwrap())
        .unwrap()
    else {
        panic!("fixture must publish one native recipient");
    };
    let notice = Message {
        text: "planner shortage fixture".to_owned(),
        sent_at_ms: 112,
        ..legacy
    };
    relay.send_directory(&notice, &recipient).unwrap();
    let now_ms = relay.lane_lists().unwrap().now_ms;
    let receipts = relay
        .receipt_export(&ReceiptRequest {
            since_ms: now_ms - 60_000,
            until_ms: now_ms,
            now_ms,
            page_size: 100,
            after: None,
        })
        .unwrap();
    assert_eq!(
        receipts.events.len(),
        3,
        "every enqueue must record its receipt"
    );
    assert!(receipts.events.iter().all(|receipt| {
        receipt.event.outcome == ReceiptOutcome::Queued && receipt.event.target == name.as_str()
    }));
    assert_eq!(
        receipts
            .events
            .iter()
            .filter(|receipt| receipt.event.sender == "fixture")
            .count(),
        2,
        "ordinary and directory sends must each record one Queued receipt"
    );
    let peek = relay
        .peek_inbox(&name, NonZeroUsize::new(10).unwrap())
        .unwrap();
    assert!(peek.rejected.is_empty());
    assert_eq!(peek.messages.len(), 3);
    assert!(peek.messages[0].assignment.is_some());
    assert!(peek.messages[1].assignment.is_none());
    assert!(peek.messages[2].assignment.is_none());
    let expected = peek
        .messages
        .iter()
        .map(|message| message.sent_at_ms)
        .collect();
    assert_retro_peek(&fixture, &address, Ok(expected));

    let mut raw = redis::Client::open(fixture.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let inbox = format!("{}inbox:{name}", fixture.prefix);
    let keys: Vec<String> = raw.keys("*").unwrap();
    assert!(
        keys.iter().all(|key| key.starts_with(&fixture.prefix)),
        "receipt routing must not create an empty or out-of-namespace key: {keys:?}"
    );
    let stored: String = raw.lindex(&inbox, 0).unwrap();
    let valid: serde_json::Value = serde_json::from_str(&stored).unwrap();
    for corruption in [
        "missing_time",
        "invalid_time",
        "unknown_stamp_field",
        "unknown_schema",
    ] {
        let mut malformed = valid.clone();
        match corruption {
            "missing_time" => {
                malformed.as_object_mut().unwrap().remove("sent_at_ms");
            }
            "invalid_time" => malformed["sent_at_ms"] = "yesterday".into(),
            "unknown_stamp_field" => malformed["assignment"]["unknown"] = true.into(),
            "unknown_schema" => malformed["assignment"]["schema"] = "future_schema".into(),
            _ => unreachable!(),
        }
        let _: () = raw
            .lset(&inbox, 0, serde_json::to_string(&malformed).unwrap())
            .unwrap();
        assert_retro_peek(
            &fixture,
            &address,
            Err(format!("1 queue entr(ies) for {address} do not decode")),
        );
    }
    let _: () = raw.lset(&inbox, 0, stored).unwrap();
    assert_eq!(relay.inbox_len(&name).unwrap(), 3);
}

/// A tracker in memory: labels and comments per ticket, and every call in order.
#[derive(Default)]
struct FakeTracker {
    labels: std::cell::RefCell<BTreeMap<String, Vec<String>>>,
    comments: std::cell::RefCell<BTreeMap<String, Vec<String>>>,
    calls: std::cell::RefCell<Vec<String>>,
    fail_label_on: Option<String>,
    fail_comment: bool,
}

impl FakeTracker {
    fn labelled(ticket: &str, label: &str) -> Self {
        let tracker = Self::default();
        tracker
            .labels
            .borrow_mut()
            .insert(ticket.to_owned(), vec![label.to_owned()]);
        tracker
    }
    fn labels_of(&self, ticket: &str) -> Vec<String> {
        self.labels
            .borrow()
            .get(ticket)
            .cloned()
            .unwrap_or_default()
    }
}

impl Tracker for FakeTracker {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        self.calls.borrow_mut().push(format!("ticket {key}"));
        Ok(Ticket {
            id: format!("uuid-{key}"),
            identifier: key.to_owned(),
            team_id: "team".to_owned(),
            labels: self.labels_of(key),
            comments: self
                .comments
                .borrow()
                .get(key)
                .into_iter()
                .flatten()
                .map(|body| ix_board::MarkerComment {
                    id: None,
                    created_at: None,
                    body: body.clone(),
                })
                .collect(),
        })
    }
    fn post_comment(&self, issue_id: &str, body: &str) -> Result<String, String> {
        self.calls.borrow_mut().push(format!("comment {issue_id}"));
        if self.fail_comment {
            return Err("injected comment failure".into());
        }
        let key = issue_id.trim_start_matches("uuid-").to_owned();
        self.comments
            .borrow_mut()
            .entry(key)
            .or_default()
            .push(body.to_owned());
        Ok("c1".into())
    }
    fn comment_body(&self, _: &str) -> Result<String, String> {
        Err("unused".into())
    }
    fn ensure_label(&self, ticket: &Ticket, name: &str) -> Result<LabelChange, String> {
        self.calls
            .borrow_mut()
            .push(format!("label {}", ticket.identifier));
        if self.fail_label_on.as_deref() == Some(ticket.identifier.as_str()) {
            return Err("injected label failure".into());
        }
        let mut labels = self.labels.borrow_mut();
        let entry = labels.entry(ticket.identifier.clone()).or_default();
        if entry.iter().any(|label| label == name) {
            Ok(LabelChange::Present)
        } else {
            entry.push(name.to_owned());
            Ok(LabelChange::Added)
        }
    }
    fn remove_label(&self, ticket: &Ticket, name: &str) -> Result<(), String> {
        self.calls
            .borrow_mut()
            .push(format!("unlabel {}", ticket.identifier));
        if let Some(labels) = self.labels.borrow_mut().get_mut(&ticket.identifier) {
            labels.retain(|label| label != name);
        }
        Ok(())
    }
}

fn block_request(tickets: &[&str], description: Option<&str>) -> AssignRequest {
    let mut request = request(LANE, tickets);
    request.scope.description = description.map(str::to_owned);
    request.keep_description = description.is_none();
    request.block = Some(BlockSlug::new("limits").unwrap());
    request.assignment = AssignmentMode::Blocks;
    request
}

fn labelled(id: &str, labels: &[&str]) -> Issue {
    let mut issue = open(id);
    issue.labels = labels.iter().map(|label| (*label).to_owned()).collect();
    issue
}

#[trace("FR-035-AC-19", "FR-035-AC-22")]
#[test]
fn a_block_assignment_tokens_the_description_names_the_block_and_comments_once() {
    let mut bus = MemBus::new();
    let ledger = Ledger::new();
    let tracker = FakeTracker::labelled("SWM-211", "block/limits");
    let report = assign_block(
        &mut bus,
        &mut ledger.sink(),
        &tracker,
        &block_request(&["SWM-211", "SWM-212"], Some("block/old: finish limits")),
        &batch(vec![
            labelled("SWM-211", &["block/limits"]),
            open("SWM-212"),
        ]),
        &orchestrator(),
    )
    .unwrap();
    assert!(report.succeeded(), "{:?}", report.defects);
    assert!(!report.resumed);
    assert_eq!(
        report.scope.description.as_deref(),
        Some("block/limits: finish limits")
    );
    assert_eq!(report.block.as_deref(), Some("block/limits"));
    assert_eq!(report.labels_added, ["SWM-212"]);
    let text = &bus.sent[0].text;
    for line in [
        "Block: block/limits",
        "[block/limits]",
        "branch: block/limits",
        "IF WORK IS ASSIGNED AS A BLOCK YOU WORK AS EXACTLY 1 BLOCK.",
    ] {
        assert!(text.contains(line), "{line} missing from {text}");
    }
    let comments = tracker.comments.borrow();
    let first = &comments["SWM-211"];
    assert_eq!(first.len(), 1);
    assert!(first[0].contains(
        "<!-- ix-board assignment lane=host-c:swm:one block=limits scope_set_at_ms=1000 -->"
    ));
    assert_eq!(ledger.rows().len(), 1);
    assert!(render_text(&report).contains("block: block/limits"));
}

#[trace("FR-035-AC-19")]
#[test]
fn the_compact_block_message_keeps_the_block_lines() {
    let big = issue(
        "SWM-211",
        "Coding",
        WorkflowStateType::Started,
        &"x".repeat(5_000),
    );
    let mut scope = ticket_scope(&["SWM-211"]);
    scope.description = Some("block/limits: work".into());
    let slug = BlockSlug::new("limits").unwrap();
    let text = assignment_text(LANE, &scope, &[&big], Some(&slug)).unwrap();
    assert!(text.contains("verify these exact ordered references"));
    assert!(text.contains("Block: block/limits"));
    assert!(text.contains("IF WORK IS ASSIGNED AS A BLOCK YOU WORK AS EXACTLY 1 BLOCK."));
}

#[trace("FR-035-AC-20")]
#[test]
fn a_refused_commit_takes_off_only_the_labels_this_run_added() {
    let mut bus = MemBus::new();
    bus.fail_write = true;
    let tracker = FakeTracker::labelled("SWM-211", "block/limits");
    let error = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-211", "SWM-212"], Some("work")),
        &batch(vec![
            labelled("SWM-211", &["block/limits"]),
            open("SWM-212"),
        ]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::NotCommitted(_)), "{error}");
    assert_eq!(tracker.labels_of("SWM-211"), ["block/limits"]);
    assert!(tracker.labels_of("SWM-212").is_empty());
    let calls = tracker.calls.borrow();
    assert!(calls.contains(&"unlabel SWM-212".to_owned()));
    assert!(!calls.contains(&"unlabel SWM-211".to_owned()));
    assert!(bus.sent.is_empty());
}

#[trace("FR-035-AC-20")]
#[test]
fn a_prepare_refusal_makes_no_tracker_call_and_a_lost_reply_continues_as_committed() {
    let mut bus = MemBus::new();
    bus.lists.insert(OTHER.into(), vec!["SWM-212".into()]);
    let tracker = FakeTracker::default();
    let error = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-211", "SWM-212"], Some("work")),
        &batch(vec![open("SWM-211"), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::AssignedElsewhere { .. }));
    assert!(tracker.calls.borrow().is_empty());

    let mut bus = MemBus::new();
    bus.lose_reply = true;
    let report = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-211"], Some("work")),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(report.scope_set_at_ms, 1_000);
    assert_eq!(tracker.labels_of("SWM-211"), ["block/limits"]);
}

#[trace("FR-035-AC-20")]
#[test]
fn a_lost_reply_with_an_unreadable_held_scope_keeps_the_labels_and_asks_for_a_rerun() {
    let mut bus = MemBus::new();
    bus.lose_reply = true;
    bus.fail_scopes_after_assign = true;
    let tracker = FakeTracker::default();
    let error = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-211"], Some("work")),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap_err();
    assert!(matches!(error, AssignError::Send(_)), "{error}");
    assert!(error.operational(), "an unknown outcome exits 4");
    let text = error.to_string();
    assert!(
        text.contains("outcome unknown") && text.contains("rerun the same command"),
        "{text}"
    );
    assert_eq!(
        tracker.labels_of("SWM-211"),
        ["block/limits"],
        "labels kept"
    );
    assert!(
        !tracker
            .calls
            .borrow()
            .iter()
            .any(|call| call.starts_with("unlabel"))
    );
}

#[trace("FR-035-AC-21", "FR-035-AC-22")]
#[test]
fn a_rerun_resumes_without_a_second_message_row_or_comment_even_after_a_state_change() {
    let mut bus = MemBus::new();
    let ledger = Ledger::new();
    let tracker = FakeTracker::default();
    let request = block_request(&["SWM-211", "SWM-212"], Some("work"));
    let first = assign_block(
        &mut bus,
        &mut ledger.sink(),
        &tracker,
        &request,
        &batch(vec![open("SWM-211"), open("SWM-212")]),
        &orchestrator(),
    )
    .unwrap();
    assert!(!first.resumed);
    let mut moved = open("SWM-212");
    moved.state = "Done".into();
    moved.state_name = "Done".into();
    moved.state_type = WorkflowStateType::Completed;
    let second = assign_block(
        &mut bus,
        &mut ledger.sink(),
        &tracker,
        &request,
        &batch(vec![labelled("SWM-211", &["block/limits"]), moved]),
        &orchestrator(),
    )
    .unwrap();
    assert!(second.resumed, "{second:?}");
    assert!(second.succeeded());
    assert_eq!(bus.sent.len(), 1, "no second message");
    assert_eq!(ledger.rows().len(), 1, "no second ledger row");
    assert_eq!(
        tracker.comments.borrow()["SWM-211"].len(),
        1,
        "no second comment"
    );
    assert!(render_text(&second).starts_with("resumed lane="));
}

#[trace("FR-035-AC-21")]
#[test]
fn a_reordered_chain_or_new_description_is_a_new_assignment() {
    let mut bus = MemBus::new();
    let tracker = FakeTracker::default();
    let all = batch(vec![open("SWM-211"), open("SWM-212")]);
    assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-211", "SWM-212"], Some("work")),
        &all,
        &orchestrator(),
    )
    .unwrap();
    let reordered = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-212", "SWM-211"], Some("work")),
        &all,
        &orchestrator(),
    )
    .unwrap();
    assert!(!reordered.resumed);
    assert_eq!(bus.sent.len(), 2);
    let described = assign_block(
        &mut bus,
        &mut NoLedger,
        &tracker,
        &block_request(&["SWM-212", "SWM-211"], Some("new words")),
        &all,
        &orchestrator(),
    )
    .unwrap();
    assert!(!described.resumed);
    assert_eq!(bus.sent.len(), 3);
}

#[trace("FR-035-AC-22")]
#[test]
fn a_failed_comment_keeps_scope_and_row_and_reports_assignment_comment_unposted() {
    let mut bus = MemBus::new();
    let ledger = Ledger::new();
    let tracker = FakeTracker {
        fail_comment: true,
        ..FakeTracker::default()
    };
    let report = assign_block(
        &mut bus,
        &mut ledger.sink(),
        &tracker,
        &block_request(&["SWM-211"], Some("work")),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    assert!(!report.succeeded());
    assert_eq!(report.defects[0].kind, "assignment_comment_unposted");
    assert_eq!(ledger.rows().len(), 1);
    assert_eq!(bus.lists[LANE], ["SWM-211"]);
    assert!(render_text(&report).starts_with("queued, assignment_comment_unposted lane="));
}

#[trace("FR-035-AC-24", "FR-035-AC-25")]
#[test]
fn another_blocks_label_an_incomplete_list_or_another_mode_is_refused_before_any_write() {
    let tracker = FakeTracker::default();
    let mut partial = open("SWM-212");
    partial.labels_complete = false;
    let cases = [
        (
            block_request(&["SWM-211"], Some("w")),
            batch(vec![labelled("SWM-211", &["block/other"])]),
        ),
        (block_request(&["SWM-212"], Some("w")), batch(vec![partial])),
        (
            AssignRequest {
                assignment: AssignmentMode::Chunks,
                ..block_request(&["SWM-211"], Some("w"))
            },
            batch(vec![open("SWM-211")]),
        ),
    ];
    for (request, tickets) in cases {
        let mut bus = MemBus::new();
        let error = assign_block(
            &mut bus,
            &mut NoLedger,
            &tracker,
            &request,
            &tickets,
            &orchestrator(),
        )
        .unwrap_err();
        assert!(matches!(error, AssignError::Refused(_)), "{error}");
        assert!(!error.operational());
        assert!(bus.sent.is_empty());
        assert!(!bus.calls.contains(&"assign"));
    }
    assert!(tracker.calls.borrow().is_empty());
}

#[trace("FR-055-AC-26")]
#[test]
fn seeding_a_block_labels_and_writes_the_scope_without_a_message() {
    let mut bus = MemBus::new();
    let tracker = FakeTracker::default();
    let stored = seed_block(
        &mut bus,
        &tracker,
        &block_request(&["SWM-211"], Some("already working")),
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(
        stored.description.as_deref(),
        Some("block/limits: already working")
    );
    assert!(bus.sent.is_empty(), "no relay message");
    assert!(bus.calls.contains(&"write_scope"));
    assert_eq!(tracker.labels_of("SWM-211"), ["block/limits"]);
    let refused = seed_block(
        &mut MemBus::new(),
        &tracker,
        &block_request(&["SWM-211"], Some("w")),
        &batch(vec![open("SWM-211")]),
        &caller(OTHER),
    )
    .unwrap_err();
    assert!(matches!(refused, AssignError::NotOrchestrator(_)));
    let mut failing = MemBus::new();
    failing.fail_write = true;
    let fresh = FakeTracker::default();
    assert!(
        seed_block(
            &mut failing,
            &fresh,
            &block_request(&["SWM-212"], Some("w")),
            &batch(vec![open("SWM-212")]),
            &orchestrator(),
        )
        .is_err()
    );
    assert!(
        fresh.labels_of("SWM-212").is_empty(),
        "a refused write takes the label off"
    );
}

#[trace("FR-069-AC-3")]
#[test]
fn an_assignment_without_block_drops_a_leading_token() {
    let mut bus = MemBus::new();
    let mut request = request(LANE, &["SWM-211"]);
    request.scope.description = Some("block/limits: keep this".into());
    let report = assign(
        &mut bus,
        &mut NoLedger,
        &request,
        &batch(vec![open("SWM-211")]),
        &orchestrator(),
    )
    .unwrap();
    assert_eq!(report.scope.description.as_deref(), Some("keep this"));
}

#[test]
#[trace("FR-035-AC-23")]
fn a_program_other_than_the_lanes_roster_program_is_refused_as_exit_3() {
    use ix_board::fleet::assign::check_named_program;
    let refused = check_named_program(LANE, "swm", Some("other")).unwrap_err();
    assert!(matches!(refused, AssignError::Refused(_)), "{refused:?}");
    assert!(!refused.operational(), "a refusal exits 3, not 4");
    assert!(
        refused
            .to_string()
            .contains("roster of program swm, not other")
    );
    assert!(check_named_program(LANE, "swm", Some("swm")).is_ok());
    assert!(check_named_program(LANE, "swm", None).is_ok());
}
