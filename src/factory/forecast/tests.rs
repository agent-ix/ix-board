// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::json;

use super::{
    Constraint, Finish, forecast, issue,
    resources::{Demand, Resources},
    schedule::{Job, Step, simulate},
};
use crate::factory::{
    event::{CapacitySampled, Event, NewEvent, Payload},
    fold::{FoldKind, FoldRules, Replay, Stay},
};

#[test]
#[trace("FR-091-AC-2")]
fn a_gap_or_a_late_endpoint_disqualifies_a_stay() {
    let mut stay = Stay {
        state: "Coding".into(),
        entered: Some(Timestamp::EPOCH),
        left: Some(Timestamp::from_millis(15).unwrap()),
        seconds: Some(0),
        incomplete: false,
        observed_after: false,
    };
    let mut next = Stay {
        state: "Done".into(),
        entered: stay.left,
        left: None,
        seconds: None,
        incomplete: false,
        observed_after: false,
    };
    assert_eq!(super::durations::exact_stay(&stay, &next).unwrap().ms, 15);
    stay.incomplete = true;
    assert!(super::durations::exact_stay(&stay, &next).is_none());
    stay.incomplete = false;
    next.observed_after = true;
    assert!(super::durations::exact_stay(&stay, &next).is_none());
}
use crate::{
    factory::{
        log::FactoryLog,
        model::{Coverage, HostName, ItemId, ProgramId, Resource, Subject, Timestamp},
    },
    plan::{document::Plan, rules::Fsl},
    program_review::LaneRef,
    program_store::MemoryStore,
};

#[test]
#[ix_trace_rs::trace("FR-090-AC-5", "FR-083-AC-4")]
fn recorded_wait_kinds_are_not_assumed_to_clear_when_an_item_with_the_same_name_finishes() {
    use super::schedule::predecessors;
    use crate::plan::document::{Wait, WaitKind};
    let mut plan = crate::factory::tests::plan();
    let id = plan.changes[0].ticket.clone();
    let clearer = plan.changes[1].ticket.clone();
    plan.changes[0].status.wait = Some(Wait {
        kind: Some(WaitKind::ClockTime),
        reason: "validator opens at 16:00 PT".into(),
        on: Some(clearer.clone()),
        by: "lead".into(),
        since_ms: 20,
        resumes_to: "Coding".into(),
    });
    let Finish::NoEstimate { reason, .. } = predecessors(&plan, &id).unwrap_err() else {
        panic!("a recorded gate needs evidence of release");
    };
    assert!(
        reason.contains("16:00 PT") && reason.contains(&clearer),
        "{reason}"
    );
    plan.changes[0].status.wait = None;
    assert!(predecessors(&plan, &id).unwrap().is_empty());
}

#[test]
#[ix_trace_rs::trace("FR-098-AC-8")]
fn a_need_is_placed_after_its_tickets_and_undated_when_none_will_meet_it() {
    use super::{Constraint, schedule::predecessors};
    let mut plan = crate::factory::tests::plan();
    let (first, later) = (
        plan.changes[0].ticket.clone(),
        plan.changes[1].ticket.clone(),
    );
    plan.delivery = serde_json::from_value(json!({
        "deliverables":[{"name":"base", "title":"Base", "done_when":"it is there"}],
        "delivers":[{"ticket":first, "deliverable":"base"}],
        "needs":[{"ticket":later, "deliverable":"base", "why":{"kind":"deliverable","kind_revision":1,"subject":{"deliverable":"base","level":"in_place"},"note":"it stands on it"}}]
    }))
    .unwrap();
    let after = predecessors(&plan, &later).unwrap();
    assert!(
        after.contains(&(first.clone(), Constraint::Dependency)),
        "{after:?}"
    );

    plan.delivery.needs[0].level = crate::plan::delivery::Level::Proven;
    plan.delivery.needs[0].why.as_mut().unwrap().subject.level =
        crate::plan::delivery::Level::Proven;
    let Finish::NoEstimate { reason, .. } = predecessors(&plan, &later).unwrap_err() else {
        panic!("nobody brings the proof");
    };
    assert!(
        reason.contains("it stands on it") && reason.contains("nobody has recorded"),
        "{reason}"
    );
    plan.delivery.needs.clear();
    plan.delivery.milestones = serde_json::from_value(json!([{
        "name":"m", "title":"M", "contents":[{"deliverable":"base"}], "opens":[{"ticket":later}]
    }]))
    .unwrap();
    let after = predecessors(&plan, &later).unwrap();
    assert!(
        after.contains(&(first, Constraint::Dependency)),
        "{after:?}"
    );
}

fn id(text: &str) -> ItemId {
    ItemId::new(text).unwrap()
}

fn work(name: &str, choices: Vec<Vec<Demand>>) -> Job {
    Job {
        id: id(name),
        after: vec![],
        landing_after: None,
        paths: Ok(vec![
            vec![Step {
                ms: 10,
                choices: std::sync::Arc::new(choices),
                queue: false,
                runs: Vec::new(),
            }];
            3
        ]),
        members: vec![],
        running: false,
        window: None,
    }
}

fn median(finish: &Finish) -> i64 {
    let Finish::Range { range, .. } = finish else {
        panic!("missing range: {finish:?}")
    };
    range.median_ms
}

#[test]
#[trace("FR-091-AC-14")]
fn handoff_capacity_scenario_retains_the_booked_calendar() {
    use super::schedule::{Reserved, simulate_reserved};
    let held = Finish::NoEstimate {
        code: crate::factory::error::FactoryErrorCode::NoEstimate,
        reason: "external evidence absent".into(),
        found: 0,
        needed: 1,
    };
    for capacity in [1, 2] {
        let mut pool = Resources::default();
        let demand = pool.environment(super::Basis::Set, "lab", Some(capacity));
        let mut blocked = work("held", vec![demand.clone()]);
        blocked.paths = Err(held.clone());
        let jobs = [work("independent", vec![demand.clone()]), blocked];
        let reserved = [Reserved {
            resource: demand[0].index,
            owner: id("hidden"),
            from: 0,
            until: 30,
        }];
        let simulated = simulate_reserved(
            &jobs,
            &reserved,
            0,
            1,
            4,
            super::schedule::Draws::InTurn,
            Default::default(),
        );
        let (results, starts) = (simulated.items, simulated.starts);
        assert_eq!(
            median(&results[&id("independent")]),
            if capacity == 1 { 40 } else { 10 }
        );
        assert_eq!(
            starts[&id("independent")].median_ms,
            if capacity == 1 { 30 } else { 0 }
        );
        assert_eq!(results[&id("held")], held);
    }
}

#[test]
#[trace("FR-091-AC-14")]
fn handoff_forecast_places_real_member_admissions_without_releasing_holds() {
    use super::{ForecastModel, Scenario, forecast_for_model};
    use crate::factory::{
        event::{Blocker, ItemAdded, Moved, Origin},
        model::{BatchName, EnvironmentId, Ticket},
    };
    use crate::plan::{
        document::Kind,
        rules::{PackDirs, Rules},
    };

    let Some(root) = std::env::var_os("IX_BOARD_TEST_HANDOFF_RULES").map(std::path::PathBuf::from)
    else {
        return;
    };
    let rules = Rules::load(
        &PackDirs {
            change_pack: Some(root.join("code-factory-change")),
            batch_pack: Some(root.join("code-factory-batch")),
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(Fsl("fsl".into())),
    )
    .unwrap();
    let batch_rules = rules.of(Kind::Batch).unwrap().clone();
    let change_rules = rules.of(Kind::Change).unwrap().clone();
    let bindings = crate::plan::handoff::Bindings::load(&batch_rules).unwrap();
    let fold_rules = FoldRules::new()
        .with(FoldKind::Batch, batch_rules)
        .with(FoldKind::Change, change_rules);
    let t = |ms| Timestamp::from_millis(ms).unwrap();
    let worker = "host:forecast:worker";
    let lab_worker = "host:forecast:lab";
    let rows = [
        ("SPEC", "Planned", "start_spec", "Speccing", worker),
        ("CODE-P", "Planned", "start_code", "Coding", worker),
        ("CODE-S", "Speccing", "start_code", "Coding", worker),
        ("SHARED", "Planned", "start_code", "Coding", worker),
        ("HIDDEN", "Planned", "start_code", "Coding", lab_worker),
        ("TRACKER", "Planned", "start_spec", "Speccing", worker),
        ("EVIDENCE", "Planned", "start_spec", "Speccing", worker),
        ("UNKNOWN", "Planned", "start_code", "Coding", worker),
        (
            "NO-LANE",
            "Planned",
            "start_code",
            "Coding",
            "host:forecast:missing",
        ),
    ];
    let changes: Vec<_> = rows.iter().map(|(ticket, _, _, _, lane)| json!({
        "ticket": ticket, "repository":"example/repo",
        "status":{"lifecycle":"SM-CODE-FACTORY-CHANGE","state":"Ready","since_ms":0,"lane":lane}
    })).collect();
    let mut batches: Vec<_> = rows.iter().map(|(ticket, state, _, _, lane)| json!({
        "name": format!("batch-{ticket}"), "repository":"example/repo","members":[ticket],
        "status":{"lifecycle":"SM-CODE-FACTORY-BATCH","state":state,"since_ms":0,"lane":lane}
    })).collect();
    let mut log = Vec::new();
    let mut fact = |subject, at, payload| {
        let key = format!("example:{}", log.len());
        log.push(Event {
            fact: NewEvent::exact(&key, t(at), subject, payload).unwrap(),
            observed_time: t(at),
        });
    };
    for with_spec in [false, true] {
        for journey in 0..3 {
            let batch = format!("history-{with_spec}-{journey}");
            batches.push(json!({
                "name":batch,"repository":"example/repo","members":[],
                "status":{"lifecycle":"SM-CODE-FACTORY-BATCH","state":"Planned","since_ms":0}
            }));
            let subject = Subject::Batch(BatchName::new(&batch).unwrap());
            let item = ItemId::new(&batch).unwrap();
            fact(
                subject.clone(),
                100,
                Payload::PlanItemAdded(ItemAdded {
                    revision: 1,
                    item: item.clone(),
                    item_kind: Kind::Batch,
                    repository: None,
                }),
            );
            let mut move_at = |at, from: &str, operation: &str, to: &str, ended| {
                fact(
                    subject.clone(),
                    at,
                    Payload::PlanMoved(Moved {
                        revision: 1,
                        item: item.clone(),
                        operation: operation.into(),
                        from: from.into(),
                        to: to.into(),
                        guard_not_checked: None,
                        r#final: ended,
                        origin: Origin::Command,
                        source: None,
                    }),
                );
            };
            if with_spec {
                move_at(110, "Planned", "start_spec", "Speccing", false);
            }
            move_at(
                120,
                if with_spec { "Speccing" } else { "Planned" },
                "start_code",
                "Coding",
                false,
            );
            move_at(130, "Coding", "cancel", "Cancelled", true);
        }
    }
    fact(
        Subject::Change(Ticket::new("TRACKER").unwrap()),
        990,
        Payload::TrackerBlockerAdded(Blocker {
            blocker: Ticket::new("OUTSIDE").unwrap(),
        }),
    );
    let paths: Vec<_> = rows.iter().map(|(ticket, from, operation, to, _)| json!({
        "change":ticket, "operations":[], "admission_revision":bindings.revision,
        "admissions":[{"change":ticket,"subject":"batch_member","from":from,"operation":operation,"to":to}]
    })).collect();
    let hidden = json!({"operation":paths[4]["admissions"][0],"resource":"lab"});
    let shared = json!({"operation":paths[3]["admissions"][0],"resource":"lab"});
    let unknown = json!({"operation":paths[7]["admissions"][0],"resource":"offline"});
    let output = json!({"provider":"outside","output":"decision"});
    let plan: Plan = serde_json::from_value(json!({
        "changes":changes,"batches":batches,
        "handoffs":{
            "operation_model":true,"paths":paths,
            "outputs":[{"output":{"id":output,"owner":"host:forecast:owner","issuer":"host:forecast:witness",
                "scope":{"kind":"agreed_interface","contract":"v1"}},"revision":1}],
            "uses":[{"input":output,"operation":paths[6]["admissions"][0]}],"observations":[],
            "environments":[{"id":"lab","owner":"host:forecast:lab","source":"calendar"},
                {"id":"offline","owner":"host:forecast:lab","source":"calendar"}],
            "resource_needs":[hidden,shared,unknown],
            "reservations":[{"owner":"host:forecast:lab","recorded_at":t(990),"window":{
                "program":"P","need":hidden,"booking":"booking-1","source":"calendar",
                "from":t(1000),"until":t(1060),"observed_at":t(990)}}]
        }
    })).unwrap();
    let lanes: Vec<LaneRef> = [worker, lab_worker]
        .map(|address| {
            serde_json::from_value(json!({
                "address": address, "slots":1
            }))
            .unwrap()
        })
        .into();
    let runner = Fsl("fsl".into());
    let replay = Replay {
        rules: &fold_rules,
        plan: &plan,
        program: "P",
        plan_revision: 1,
        runner: &runner,
    };
    for slots in [1, 2] {
        let scenario = Scenario {
            lane_slots: [(worker.to_owned(), slots)].into(),
            environment_slots: [(EnvironmentId::new("lab").unwrap(), slots)].into(),
        };
        let forecast = forecast_for_model(
            &replay,
            &lanes,
            &log,
            t(1000),
            1,
            1000,
            ForecastModel {
                order: &[],
                scenario: Some(&scenario),
                operations: true,
                added: None,
            },
            &[],
        )
        .unwrap();
        let row = |ticket| {
            forecast
                .operations
                .iter()
                .find(|row| row.operation.change == ticket)
                .unwrap()
        };
        let start = |ticket| row(ticket).start.as_ref().unwrap().median_ms;
        assert_eq!(start("SPEC"), 1000);
        assert_eq!(start("CODE-P"), if slots == 1 { 1010 } else { 1000 });
        assert!(start("CODE-S") >= 1010);
        assert_eq!(start("SHARED") >= 1060, slots == 1);
        for (ticket, reason) in [
            ("EVIDENCE", "Unobserved"),
            ("TRACKER", "tracker blocker"),
            ("UNKNOWN", "availability for offline"),
            ("NO-LANE", "compatible work lane"),
        ] {
            assert!(
                matches!(&row(ticket).finish, Finish::NoEstimate { reason: refused, .. } if refused.contains(reason)),
                "{ticket}: {:?}",
                row(ticket).finish
            );
        }
    }
}

#[test]
#[trace("FR-091-AC-3", "FR-089-AC-5", "FR-091-AC-7")]
fn coding_reserves_only_the_lane_it_uses_and_unknowns_are_visible() {
    for slots in [1, 2] {
        let lanes = vec![LaneRef {
            address: "t:w:code".into(),
            slots: Some(slots),
            binding: None,
        }];
        let mut resources = Resources::new(&Plan::default(), &lanes, &[]);
        let a = work(
            "running",
            resources.stage("Coding", None, Some("t:w:code"), "o/r"),
        );
        let b = work("queued", resources.stage("Coding", None, None, "o/r"));
        let (items, chain) = simulate(&[a, b], 0, 1, 10);
        assert_eq!(
            median(&items[&id("queued")]),
            if slots == 1 { 20 } else { 10 }
        );
        if slots == 1 {
            assert_eq!(chain[0].kind, Constraint::Lane);
            assert_eq!(chain[0].on, id("running"));
        }
        resources.stage("Review", None, None, "o/r");
        assert!(
            resources
                .report
                .iter()
                .any(|r| r.resource == Resource::Reviewer && r.coverage == Coverage::Unknown)
        );
    }
}

#[test]
#[trace("FR-091-AC-3", "FR-091-AC-4", "FR-091-AC-7")]
fn two_runs_fit_the_units_but_wait_for_host_memory() {
    let host = HostName::new("terra").unwrap();
    let event = Event {
        fact: NewEvent::exact(
            "sample",
            Timestamp::EPOCH,
            Subject::Host(host),
            Payload::BuildCapacitySampled(CapacitySampled {
                units_total: 4,
                units_used: 0,
                memory_total: Some(100),
                memory_used: Some(10),
            }),
        )
        .unwrap(),
        observed_time: Timestamp::EPOCH,
    };
    use crate::factory::event::{Queued, build_subject};
    let status = json!({"lifecycle":"T","state":"Testing","since_ms":0});
    let plan: Plan = serde_json::from_value(json!({"batches":[
        {"name":"a","repository":"o/r","members":[],"status":status,
         "builds":[{"purpose":"test","targets":["cargo test"],"request":"r1"}]},
        {"name":"b","repository":"o/r","members":[],"status":status,
         "verification":{"targets":["cargo test"]}}
    ]}))
    .unwrap();
    let mut queued = NewEvent::exact(
        "request",
        Timestamp::EPOCH,
        build_subject("s", "r1").unwrap(),
        Payload::BuildQueued(Queued {
            subjects: vec![],
            class: None,
            units: 1,
            memory_bytes: Some(50),
            queue_position: 0,
        }),
    )
    .unwrap();
    queued.host = Some(HostName::new("terra").unwrap());
    let mut events = vec![
        event,
        Event {
            fact: queued,
            observed_time: Timestamp::EPOCH,
        },
    ];
    for hosts in 1..=2 {
        let mut resources = Resources::new(&plan, &[], &events);
        let jobs = plan
            .batches
            .iter()
            .map(|b| work(&b.name, resources.stage("Test", Some(b), None, "o/r")))
            .collect::<Vec<_>>();
        let (items, chain) = simulate(&jobs, 0, 7, 10);
        assert_eq!(median(&items[&id("b")]), if hosts == 1 { 20 } else { 10 });
        if hosts == 1 {
            assert_eq!(chain[0].name, "terra");
            assert_eq!(chain[0].kind, Constraint::Host);
            assert!(
                resources.report.iter().any(
                    |r| r.resource == Resource::HostMemory && r.coverage == Coverage::Known(90)
                )
            );
            let mut second = events[0].clone();
            second.fact.subject = Subject::Host(HostName::new("second").unwrap());
            second.fact.id =
                crate::factory::event::EventId::new(crate::factory::model::Source::Build, "second")
                    .unwrap();
            events.push(second);
        }
    }

    let mixed: Plan = serde_json::from_value(json!({"batches":[
        {"name":"mixed","repository":"o/r","members":[],"status":status,
         "builds":[{"purpose":"test","targets":["cargo test"],"request":"r1"},
                   {"purpose":"lint","targets":["cargo clippy"],"request":"r2"}]}
    ]}))
    .unwrap();
    events.truncate(2);
    events.push(Event {
        fact: NewEvent::exact(
            "request-without-memory",
            Timestamp::EPOCH,
            build_subject("s", "r2").unwrap(),
            Payload::BuildQueued(Queued {
                subjects: vec![],
                class: None,
                units: 2,
                memory_bytes: None,
                queue_position: 0,
            }),
        )
        .unwrap(),
        observed_time: Timestamp::EPOCH,
    });
    let mut resources = Resources::new(&mixed, &[], &events);
    let choices = resources.stage("Test", mixed.batches.first(), None, "o/r");
    assert_eq!(choices[0].len(), 1);
    assert_eq!(choices[0][0].amount, 2);
    assert!(
        resources
            .report
            .iter()
            .any(|r| r.resource == Resource::HostUnits && r.coverage == Coverage::Known(4))
    );
    assert!(
        resources
            .report
            .iter()
            .any(|r| r.resource == Resource::HostMemory && r.coverage == Coverage::Unknown)
    );
}

#[test]
#[trace("FR-091-AC-5", "FR-091-AC-6", "FR-091-AC-7")]
fn landing_tests_serialize_only_in_the_same_repository() {
    let mut pool = Resources::default();
    let jobs = ["o/r", "o/r", "o/s"]
        .into_iter()
        .enumerate()
        .map(|(i, repo)| work(&i.to_string(), pool.stage("LandingTest", None, None, repo)))
        .collect::<Vec<_>>();
    let result = simulate(&jobs, 100, 42, 1000);
    assert_eq!(result, simulate(&jobs, 100, 42, 1000));
    let (items, chain) = result;
    assert_eq!(median(&items[&id("0")]), 110);
    assert_eq!(median(&items[&id("1")]), 120);
    assert_eq!(median(&items[&id("2")]), 110);
    assert_eq!(chain[0].kind, Constraint::MergeSlot);
}

#[test]
#[trace(
    "FR-091-AC-1",
    "FR-091-AC-6",
    "FR-091-AC-8",
    "FR-091-AC-12",
    "FR-091-AC-13",
    "FR-100-AC-7"
)]
fn thin_evidence_propagates_and_issue_keeps_the_original_record() {
    let status = json!({"lifecycle":"T","state":"Coding","since_ms":0});
    let plan: Plan = serde_json::from_value(json!({
        "changes":[{"ticket":"A","repository":"o/r","status":status},
        {"ticket":"B","repository":"o/r","status":status,"radius":{"depends_on":["A"]}}],
    }))
    .unwrap();
    let rules = FoldRules::new();
    let runner = Fsl("fsl".into());
    let input = Replay {
        program: "P",
        plan: &plan,
        plan_revision: 1,
        rules: &rules,
        runner: &runner,
    };
    let issued = forecast(&input, &[], &[], Timestamp::EPOCH, 7, 1000, (&[], None)).unwrap();
    let unseen = Event {
        fact: NewEvent::exact(
            "later",
            Timestamp::EPOCH,
            Subject::Host(HostName::new("late").unwrap()),
            Payload::BuildCapacitySampled(CapacitySampled {
                units_total: 55,
                units_used: 0,
                memory_total: None,
                memory_used: None,
            }),
        )
        .unwrap(),
        observed_time: Timestamp::from_millis(10).unwrap(),
    };
    assert_eq!(
        issued,
        forecast(
            &input,
            &[],
            &[unseen],
            Timestamp::EPOCH,
            7,
            1000,
            (&[], None)
        )
        .unwrap()
    );
    assert!(issued.goals.is_empty() && issued.targets.is_empty());
    let wire = serde_json::to_value(&issued).unwrap();
    assert!(wire.get("goals").is_none() && wire.get("targets").is_none());
    assert_eq!(issued.seed, 7);
    assert_eq!(issued.runs, 1000);
    assert_eq!(
        issued,
        forecast(&input, &[], &[], Timestamp::EPOCH, 7, 1000, (&[], None)).unwrap()
    );
    for name in ["A", "B"] {
        assert!(matches!(
            issued.items[&id(name)],
            Finish::NoEstimate {
                found: 0,
                needed: 3,
                ..
            }
        ));
    }
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("history.jsonl");
    let mut store = MemoryStore::default();
    let program = ProgramId::new("P").unwrap();
    let mut log = FactoryLog::new(&mut store, &program);
    let alternative = forecast(
        &input,
        &[],
        &[],
        Timestamp::EPOCH,
        7,
        1000,
        (&[id("B"), id("A")], None),
    )
    .unwrap();
    assert!(log.read().unwrap().is_empty());
    assert!(!path.exists());
    assert_eq!(alternative.order, issued.order);
    issue(&mut log, &path, &issued, Timestamp::EPOCH).unwrap();
    let before = std::fs::read(&path).unwrap();
    issue(&mut log, &path, &issued, Timestamp::EPOCH).unwrap();
    let events = log.read().unwrap();
    assert_eq!(events.len(), 1);
    assert!(matches!(&events[0].payload,Payload::FactoryForecastIssued(f) if f.items.len()==2));
    let later = Replay {
        plan_revision: 2,
        ..input
    };
    let new = forecast(&later, &[], &events, Timestamp::EPOCH, 7, 1000, (&[], None)).unwrap();
    assert_ne!(new.id, issued.id);
    assert_eq!(std::fs::read(path).unwrap(), before);
    assert_eq!(plan.changes.len(), 2);
    let mut independent = plan.clone();
    independent.changes[1].radius = None;
    let free = Replay {
        plan: &independent,
        ..later
    };
    let reverse = forecast(
        &free,
        &[],
        &[],
        Timestamp::EPOCH,
        7,
        1000,
        (&[id("B"), id("A")], None),
    )
    .unwrap();
    assert_eq!(reverse.order, vec![id("B"), id("A")]);
    assert_eq!(log.read().unwrap().len(), 1);
}

#[test]
#[trace("FR-091-AC-6")]
fn distinct_journeys_give_a_repeatable_distribution() {
    let mut job = work("draw", vec![vec![]]);
    job.paths = Ok([5, 10, 30]
        .map(|ms| {
            vec![Step {
                ms,
                choices: std::sync::Arc::new(vec![vec![]]),
                queue: false,
                runs: Vec::new(),
            }]
        })
        .to_vec());
    let replay = simulate(&[job.clone()], 0, 7, 1000);
    assert_eq!(replay, simulate(&[job], 0, 7, 1000));
    let Finish::Range { range, .. } = &replay.0[&id("draw")] else {
        panic!("expected bootstrap quantiles")
    };
    assert_eq!((range.low_ms, range.median_ms, range.high_ms), (5, 10, 30));
}

/// Two workers' tickets that bring one deliverable, one that has no comparable history, and what
/// stands on them.
fn goals_of(
    delivery: serde_json::Value,
    jobs: &[Job],
) -> (Vec<super::GoalForecast>, Vec<super::TargetForecast>) {
    let status = |state: &str| json!({"lifecycle":"T","state":state,"since_ms":0});
    let mut changes = ["A", "B", "C", "R"]
        .map(|ticket| json!({"ticket":ticket, "repository":"o/r", "status":status("Coding")}))
        .to_vec();
    let mut cancelled = status("Cancelled");
    cancelled["ended"] = json!(true);
    changes.push(json!({"ticket":"X", "repository":"o/r", "status":cancelled}));
    let plan: Plan =
        serde_json::from_value(json!({"changes":changes, "delivery":delivery})).unwrap();
    let left = crate::plan::delivery::report(&plan, None, Some(0));
    let simulated = super::schedule::simulate_reserved(
        jobs,
        &[],
        0,
        3,
        1000,
        super::schedule::Draws::InTurn,
        Default::default(),
    );
    super::goals::forecast(&left, &simulated.replays, &[("A-build", "A")].into())
}

/// A job whose length is one of several.
fn varied(name: &str, lengths: &[i64], choices: &[Vec<Demand>]) -> Job {
    Job {
        paths: Ok(lengths
            .iter()
            .map(|ms| {
                vec![Step {
                    ms: *ms,
                    choices: std::sync::Arc::new(choices.to_vec()),
                    queue: false,
                    runs: Vec::new(),
                }]
            })
            .collect()),
        ..work(name, vec![vec![]])
    }
}

fn delivered(targets: &serde_json::Value) -> serde_json::Value {
    json!({
        "deliverables":[
            {"name":"both", "title":"Both parts", "done_when":"they fit"},
            {"name":"unknown", "title":"New work", "done_when":"it runs"},
            {"name":"nobody", "title":"Unassigned", "done_when":"it runs"}
        ],
        "delivers":[
            {"ticket":"A", "deliverable":"both", "part":"one"},
            {"ticket":"B", "deliverable":"both", "part":"two"},
            {"ticket":"C", "deliverable":"unknown"},
            {"ticket":"X", "deliverable":"nobody", "dropped":true}
        ],
        "milestones":[
            {"name":"first", "title":"First", "contents":[{"deliverable":"both"}],
             "release":{"version":"1.0", "ticket":"R"}},
            {"name":"second", "title":"Second", "contents":[{"deliverable":"both"}, {"deliverable":"unknown"}]},
            {"name":"third", "title":"Third", "contents":[{"deliverable":"nobody"}],
             "release":{"version":"2.0"}},
            {"name":"fourth", "title":"Fourth", "contents":[{"deliverable":"both"}],
             "release":{"version":"3.0"}},
            {"name":"fifth", "title":"Fifth", "contents":[{"deliverable":"both"}],
             "release":{"version":"4.0", "ticket":"X"}}
        ],
        "targets":targets
    })
}

fn uncertain() -> Vec<Job> {
    let mut stuck = varied("C", &[10], &[vec![]]);
    stuck.paths = Err(super::durations::missing("C in Coding", 1, 3));
    let mut release = varied("R", &[5], &[vec![]]);
    release.after = vec![("A".into(), Constraint::Dependency)];
    vec![
        varied("A", &[10, 20, 60], &[vec![]]),
        varied("B", &[15, 30, 40], &[vec![]]),
        stuck,
        release,
    ]
}

#[test]
#[trace("FR-100-AC-1", "FR-100-AC-2", "FR-100-AC-5")]
fn a_goal_ends_with_the_last_ticket_it_needs_in_each_replay() {
    use super::GoalKind::{Deliverable, Milestone, Release};
    let (goals, _) = goals_of(delivered(&json!([])), &uncertain());
    assert_eq!(goals, goals_of(delivered(&json!([])), &uncertain()).0);
    let of = |kind, name: &str| {
        let goal = goals.iter().find(|g| g.kind == kind && g.name == name);
        goal.unwrap_or_else(|| panic!("{name}")).clone()
    };
    let both = of(Deliverable, "both");
    let Finish::Range { range, samples, .. } = &both.finish else {
        panic!("{both:?}");
    };
    // The later of {10, 20, 60} and {15, 30, 40}: 15, 20, 30, 40 or 60, and 30 or more in seven of nine.
    assert_eq!((range.low_ms, range.median_ms, range.high_ms), (15, 40, 60));
    assert_eq!(*samples, 3);
    assert_eq!(of(Milestone, "first").finish, both.finish);
    // The release ticket waits for A alone, and the release still for B.
    let Finish::Range { range, .. } = of(Release, "first").finish else {
        panic!("a release with a ticket");
    };
    assert_eq!((range.low_ms, range.high_ms), (15, 65));

    let reason = |kind, name| match of(kind, name).finish {
        Finish::NoEstimate { reason, .. } => reason,
        other => panic!("{name}: {other:?}"),
    };
    assert!(reason(Deliverable, "unknown").contains("C in Coding"));
    assert!(reason(Milestone, "second").contains("C in Coding"));
    assert!(reason(Milestone, "third").contains("nobody"));
    assert!(reason(Release, "fourth").contains("3.0"));
    assert!(reason(Release, "fifth").contains("X was cancelled"));
    assert!(matches!(
        of(Milestone, "fourth").finish,
        Finish::Range { .. }
    ));
}

#[test]
#[trace("FR-100-AC-1", "FR-100-AC-3")]
fn the_tickets_of_a_goal_are_compared_within_one_replay() {
    let at = |ms: i64| Timestamp::from_millis(ms).unwrap();
    let targets =
        json!([{"name":"soon", "title":"Soon", "on":{"deliverable":"both"}, "by":at(100)}]);
    // Both follow D, which is short or long. Mixing the replays of A and B would make both short
    // in a quarter of the cases and not in half.
    let after_d = |name: &str, lengths: &[i64]| Job {
        after: vec![("D".into(), Constraint::Dependency)],
        ..varied(name, lengths, &[vec![]])
    };
    let jobs = [
        varied("D", &[1, 1000], &[vec![]]),
        after_d("A", &[10, 30]),
        after_d("B", &[20]),
        varied("C", &[10], &[vec![]]),
        varied("R", &[10], &[vec![]]),
    ];
    let (goals, chances) = goals_of(delivered(&targets), &jobs);
    let chance = chances[0].chance_basis_points.unwrap();
    assert!((4_500..5_500).contains(&chance), "{chance}");
    assert_eq!(goals[0].waits, [(Constraint::Dependency, 10_000)].into());
}

#[test]
#[trace("FR-100-AC-2")]
fn a_goal_names_its_ticket_beside_the_one_that_holds_it() {
    let mut jobs = uncertain();
    jobs[0].paths = Err(super::durations::missing("AB in Coding", 0, 3));
    let (goals, _) = goals_of(delivered(&json!([])), &jobs);
    let Finish::NoEstimate { reason, .. } = &goals[0].finish else {
        panic!("{:?}", goals[0]);
    };
    assert_eq!(reason, "A: AB in Coding");
}

#[test]
#[trace("FR-100-AC-3", "FR-100-AC-5")]
fn a_target_has_the_share_of_the_replays_that_make_its_date() {
    let at = |ms: i64| Timestamp::from_millis(ms).unwrap();
    let targets = json!([
        {"name":"early", "title":"Early", "on":{"milestone":"first"}, "by":at(14)},
        {"name":"even", "title":"Even", "on":{"deliverable":"both"}, "by":at(30)},
        {"name":"late", "title":"Late", "on":{"deliverable":"both"}, "by":at(60)},
        {"name":"unknown", "title":"Unknown", "on":{"milestone":"second"}, "by":at(60)}
    ]);
    let (goals, chances) = goals_of(delivered(&targets), &uncertain());
    let chance: Vec<_> = chances
        .iter()
        .map(|target| (target.name.as_str(), target.chance_basis_points))
        .collect();
    let even = chance[1].1.unwrap();
    // Four of nine pairs end by 30.
    assert!((4_000..4_900).contains(&even), "{even}");
    assert_eq!(
        chance,
        [
            ("early", Some(0)),
            ("even", Some(even)),
            ("late", Some(10_000)),
            ("unknown", None)
        ]
    );
    assert_eq!(goals, goals_of(delivered(&json!([])), &uncertain()).0);
}

#[test]
#[trace("FR-100-AC-4")]
fn a_goal_names_what_came_before_its_end() {
    let lane = Demand {
        index: 0,
        amount: 1,
        capacity: 1,
        kind: Constraint::Lane,
        name: "code".into(),
    };
    let on_lane = [vec![lane]];
    let mut jobs = uncertain();
    jobs[0] = varied("A", &[10, 20, 60], &on_lane);
    jobs[1] = varied("B", &[15, 30, 40], &on_lane);
    let (goals, _) = goals_of(delivered(&json!([])), &jobs);
    let both = &goals[0];
    assert_eq!(both.waits, [(Constraint::Lane, 10_000)].into());
    // One worker does both, so they take their lengths together.
    assert!(median(&both.finish) >= 50, "{both:?}");
    let (free, _) = goals_of(delivered(&json!([])), &uncertain());
    assert!(free[0].waits.is_empty());

    // A ticket that is worked out by its operations ends with its own last one.
    let mut jobs = uncertain();
    jobs[0].after = vec![("A-build".into(), Constraint::Dependency)];
    jobs.insert(0, varied("A-build", &[500], &[vec![]]));
    let (own, _) = goals_of(delivered(&json!([])), &jobs);
    assert!(own[0].waits.is_empty(), "{:?}", own[0]);
}

#[test]
#[trace("FR-101-AC-1")]
fn a_ticket_keeps_its_durations_in_another_order() {
    use super::schedule::{Draws, simulate_reserved};
    let mut jobs = uncertain();
    jobs[3].after.clear();
    let given = simulate_reserved(&jobs, &[], 0, 3, 1000, Draws::ByItem, Default::default());
    jobs.reverse();
    let turned = simulate_reserved(&jobs, &[], 0, 3, 1000, Draws::ByItem, Default::default());
    for ticket in ["A", "B", "R"] {
        let ends = |of: &super::schedule::Simulated| -> Vec<i64> {
            let row = of.replays.of(ticket).unwrap();
            row.ends.iter().map(|end| end.at).collect()
        };
        assert_eq!(ends(&given), ends(&turned), "{ticket}");
    }
    let Finish::Range { range, .. } = &given.items[&id("A")] else {
        panic!("A has durations");
    };
    assert_eq!((range.low_ms, range.high_ms), (10, 60));
}

#[test]
#[trace("FR-101-AC-2")]
fn added_machines_are_like_the_largest_and_added_reviewers_join_those_there_are() {
    use super::compare::Added;
    let sample = |host: &str, units, used, memory| Event {
        fact: NewEvent::exact(
            &format!("sample-{host}"),
            Timestamp::EPOCH,
            Subject::Host(HostName::new(host).unwrap()),
            Payload::BuildCapacitySampled(CapacitySampled {
                units_total: units,
                units_used: used,
                memory_total: Some(memory),
                memory_used: Some(0),
            }),
        )
        .unwrap(),
        observed_time: Timestamp::EPOCH,
    };
    let events = [sample("small", 2, 0, 50), sample("large", 8, 7, 100)];
    let reviewer: LaneRef = serde_json::from_value(json!({
        "address":"h:s:r", "slots":1, "binding":{"domain":"o/r", "role":"reviewer"}
    }))
    .unwrap();
    let plan = Plan::default();
    let mut pool = Resources::new(&plan, &[reviewer], &events);
    assert_eq!(pool.stage("Test", None, None, "o/r").len(), 2);
    pool.add(&Added {
        build_machines: 2,
        reviewers: 2,
        ..Added::default()
    })
    .unwrap();
    assert_eq!(pool.stage("Test", None, None, "o/r").len(), 4);
    assert_eq!(pool.machine("added build machine 1"), Some((8, Some(100))));
    assert_eq!(pool.stage("Review", None, None, "o/r")[0][0].capacity, 3);
    // Nobody knows the reviewers of another repository, and adding makes none known.
    assert!(pool.stage("Review", None, None, "o/other")[0].is_empty());
    let more = Added {
        workers: 1,
        ..Added::default()
    };
    assert!(pool.add(&more).is_err(), "no worker is on the roster");
}

#[test]
#[trace("FR-091-AC-15")]
fn a_batch_begins_with_the_first_of_its_members() {
    let lanes = vec![LaneRef {
        address: "t:w:code".into(),
        slots: Some(1),
        binding: None,
    }];
    let mut resources = Resources::new(&Plan::default(), &lanes, &[]);
    let mut coding = || resources.stage("Coding", None, Some("t:w:code"), "o/r");
    let running = work("running", coding());
    let mut first = work("first", coding());
    // It could be taken at once, and nobody works on it while it is queued.
    let queued = Step {
        ms: 4,
        choices: std::sync::Arc::new(vec![vec![]]),
        queue: true,
        runs: Vec::new(),
    };
    first.paths = first.paths.map(|paths| {
        let with = |path: Vec<Step>| [vec![queued.clone()], path].concat();
        paths.into_iter().map(with).collect()
    });
    let second = work("second", coding());
    // The closeout of this batch takes time of its own, and that of the other takes none.
    let mut batch = work("batch", vec![vec![]]);
    batch.members = vec!["first".into(), "second".into()];
    batch.after = batch
        .members
        .iter()
        .map(|member| (member.clone(), Constraint::Dependency))
        .collect();
    let mut brief = batch.clone();
    brief.id = id("brief");
    brief.paths = Ok(vec![]);
    let simulated = super::schedule::simulate_reserved(
        &[running, first, second, batch, brief],
        &[],
        0,
        1,
        10,
        super::schedule::Draws::InTurn,
        Default::default(),
    );
    assert_eq!(simulated.starts[&id("first")].median_ms, 0);
    let start = |name| simulated.begins[&id(name)].median_ms;
    assert_eq!(start("running"), 0);
    assert_eq!((start("first"), start("second")), (10, 20));
    assert_eq!((start("batch"), start("brief")), (10, 10));
    assert_eq!(median(&simulated.items[&id("brief")]), 30);
    assert_eq!(median(&simulated.items[&id("batch")]), 40);
}

/// B follows A at once, and C has a booking.
#[test]
#[trace("FR-103-AC-5", "FR-103-AC-6")]
fn a_corrected_item_never_ends_before_one_that_it_waits_for() {
    let first = varied("A", &[10, 100, 400], &[vec![]]);
    let mut second = varied("B", &[1], &[vec![]]);
    second.after = vec![("A".into(), Constraint::Dependency)];
    let mut booked = varied("C", &[10], &[vec![]]);
    booked.window = Some((50, 90));
    // It has no work but the booked one.
    let mut whole = varied("D", &[], &[]);
    whole.paths = Ok(Vec::new());
    whole.after = vec![("C".into(), Constraint::Dependency)];
    whole.members = vec!["C".into()];
    let jobs = [first, second, booked, whole];
    let correction = super::correct::Correction::of_all(0, 10_000, 50_000);
    let run = |correction| {
        super::schedule::simulate_reserved(
            &jobs,
            &[],
            0,
            3,
            1000,
            super::schedule::Draws::InTurn,
            correction,
        )
    };
    let (plain, wide) = (run(Default::default()), run(correction));
    assert!(plain.uncorrected.is_empty());
    let range = |name: &str| match &wide.items[&id(name)] {
        Finish::Range { range, .. } => range,
        other @ Finish::NoEstimate { .. } => panic!("{other:?}"),
    };
    let (a, b) = (range("A"), range("B"));
    assert_eq!((a.low_ms, a.median_ms, a.high_ms), (0, 100, 1600));
    assert_eq!((b.low_ms, b.median_ms, b.high_ms), (0, 101, 1601));
    for run in 0..1000 {
        let end = |name| &wide.replays.of(name).unwrap().ends[run];
        let start = end("B").placed.unwrap();
        assert!(end("A").at <= start && start <= end("B").at);
    }
    for name in ["C", "D"] {
        assert_eq!(wide.items[&id(name)], plain.items[&id(name)]);
        assert_eq!(wide.begins[&id(name)], plain.begins[&id(name)]);
    }
    assert!(!wide.uncorrected.contains_key(&id("C")));

    // The waits move with the dates, but for that on the booking. The landing order holds too.
    let mut late = varied("E", &[1], &[vec![]]);
    late.after = vec![("C".into(), Constraint::Dependency)];
    let mut landing = varied("F", &[1], &[vec![]]);
    landing.landing_after = Some("A".into());
    let jobs = [jobs.to_vec(), vec![late, landing]].concat();
    let twice = super::schedule::simulate_reserved(
        &jobs,
        &[],
        0,
        3,
        1000,
        super::schedule::Draws::InTurn,
        super::correct::Correction::of_all(0, 20_000, 10_000),
    );
    let wait = |name: &str| match &twice.items[&id(name)] {
        Finish::Range { range, chain, .. } => (range.median_ms, chain.last().unwrap().until_ms),
        other @ Finish::NoEstimate { .. } => panic!("{other:?}"),
    };
    assert_eq!(wait("B"), (202, 200));
    assert_eq!(wait("E").1, 60);
    for run in 0..1000 {
        let end = |name| twice.replays.of(name).unwrap().ends[run].at;
        assert!(end("A") <= end("F"));
    }
}

#[test]
#[trace("FR-098-AC-8")]
fn typed_external_dependency_is_undated_even_when_its_producer_ended() {
    let mut plan = crate::factory::tests::plan();
    let (a, b) = (
        plan.changes[0].ticket.clone(),
        plan.changes[1].ticket.clone(),
    );
    plan.changes[0].status.ended = true;
    plan.delivery.dependency_edges=serde_json::from_value(json!([{
        "id":"authority","source":{"type":"tracker","reference":"relation-1"},
        "waiting_task":{"kind":"change","id":b,"revision":1},"producing_task":{"kind":"change","id":a,"revision":2},
        "why":{"kind":"decision","kind_revision":1,"subject":{"decision":"review","disposition":"approved"}}
    }])).unwrap();
    assert!(
        matches!(super::schedule::predecessors(&plan,&b),Err(Finish::NoEstimate{reason,..}) if reason.contains("authority")&&reason.contains("M04"))
    );
}
