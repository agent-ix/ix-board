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
    fold::{FoldRules, Replay, Stay},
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

fn id(text: &str) -> ItemId {
    ItemId::new(text).unwrap()
}

fn work(name: &str, choices: Vec<Vec<Demand>>) -> Job {
    Job {
        id: id(name),
        after: vec![],
        landing_after: None,
        paths: Ok(vec![vec![Step { ms: 10, choices }]; 3]),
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
        let demand = pool.environment("lab", Some(capacity));
        let mut blocked = work("held", vec![demand.clone()]);
        blocked.paths = Err(held.clone());
        let jobs = [work("independent", vec![demand.clone()]), blocked];
        let reserved = [Reserved {
            resource: demand[0].index,
            owner: id("hidden"),
            from: 0,
            until: 30,
        }];
        let (results, starts, _) = simulate_reserved(&jobs, &reserved, 0, 1, 4);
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
#[trace("FR-091-AC-4", "FR-091-AC-7")]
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
            memory_bytes: 50,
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
    "FR-091-AC-13"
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
                choices: vec![vec![]],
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
