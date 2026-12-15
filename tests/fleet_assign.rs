// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet assign`: send, store the FR-072 list, record the ledger row and return. Most cases run
//! on an in-memory bus; one runs relay-core's real paths against a throwaway Redis (`docker`,
//! redis:7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ix_board::fleet::FleetConfig;
use ix_board::fleet::assign::{
    AssignBus, AssignCaller, AssignError, AssignLedger, AssignReport, AssignRequest, AssignWriter,
    NoLedger, RegistryView, assign, assignment_batch, assignment_text, render_text,
};
use ix_board::fleet::ledger::AssignSink;
use ix_board::fleet::observed::ObservedEvent;
use ix_board::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_board::{Issue, IssueBatch, IssueId, ProjectId, TeamKey, WorkflowStateType};
use ix_trace_rs::trace;
use relay_core::fleet::FleetLane;
use relay_core::receipts::ReceiptEvent;
use relay_core::{AgentName, HerdrPlaceIds, Message, Place, Registration, Relay};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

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
        Ok(self
            .lists
            .iter()
            .map(|(lane, tickets)| {
                let tickets: Vec<&str> = tickets.iter().map(String::as_str).collect();
                let mut scope = ticket_scope(&tickets);
                scope.description = self.descriptions.get(lane).cloned().flatten();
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
    ) -> Result<i64, String> {
        self.calls.push("assign");
        assert_eq!(revision, 7);
        if self.fail_send {
            return Err("injected send failure".into());
        }
        if self.fail_write {
            return Err("stale scope revision".into());
        }
        self.sent.push(msg.clone());
        self.lists.insert(lane.to_owned(), scope.tickets());
        self.descriptions
            .insert(lane.to_owned(), scope.description.clone());
        Ok(1_000)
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
        assignment_text(LANE, &large, &[&big]),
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

struct Container(String);

impl Container {
    fn start() -> (Self, u16) {
        let out = Command::new("docker")
            .args(["run", "-d", "--rm", "-p", "127.0.0.1::6379", "redis:7"])
            .output()
            .expect("docker");
        assert!(out.status.success(), "docker run failed");
        let me = Self(String::from_utf8(out.stdout).unwrap().trim().to_owned());
        let port = Command::new("docker")
            .args(["port", &me.0, "6379/tcp"])
            .output()
            .unwrap();
        let text = String::from_utf8(port.stdout).unwrap();
        let port = text
            .lines()
            .next()
            .and_then(|l| l.rsplit(':').next())
            .and_then(|p| p.trim().parse().ok())
            .expect("mapped port");
        (me, port)
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        let _ = Command::new("docker").args(["rm", "-f", &self.0]).output();
    }
}

fn connect(port: u16) -> Relay {
    let url = format!("redis://127.0.0.1:{port}");
    for _ in 0..50 {
        if let Ok(mut relay) = Relay::connect(&url, Duration::from_secs(5))
            && relay.lane_lists().is_ok()
        {
            return relay.with_prefix("t:".to_owned());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("redis did not come up");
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
    let (_container, port) = Container::start();
    let mut relay = connect(port);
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
}
