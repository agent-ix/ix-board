// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;

use super::*;
use crate::plan::lifecycle::Lifecycle;
use crate::plan::why::{Blocker, Motion, Observed, explain};
use crate::project::samples;

fn desk_with(radii: &[(&str, &[&str], &[&str])]) -> Desk {
    let mut desk = Desk::with_jobs(3);
    for job in tickets(1..=3) {
        desk.moves(&job, &["clear"]);
    }
    for (job, depends_on, files) in radii {
        desk.done("radius set", |e| {
            e.radius_set(
                job,
                Radius {
                    depends_on: depends_on.iter().map(|d| (*d).to_owned()).collect(),
                    files: files.iter().map(|f| (*f).to_owned()).collect(),
                    ..Radius::default()
                },
            )
        });
    }
    desk
}

fn observed(desk: &Desk, builds: Result<BTreeMap<String, Vec<String>>, String>) -> Observed {
    Observed {
        now_ms: desk.now_ms,
        builds,
        projection: Err("no projection in this test".to_owned()),
    }
}

fn why(desk: &Desk, observed: &Observed) -> crate::plan::why::Why {
    explain(&desk.plan, &desk.rules, "DEMO", 1, None, observed).unwrap()
}

#[test]
fn a_batch_member_proceeds_once_its_one_blocker_clears() {
    let mut desk = desk_with(&[("EX-1", &["EX-3"], &[])]);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    let batch = |desk: &Desk| {
        why(desk, &observed(desk, Ok(BTreeMap::new())))
            .items
            .into_iter()
            .find(|item| item.item == "B1")
            .unwrap()
            .members
            .unwrap()
    };
    let members = batch(&desk);
    assert_eq!(members.eligible_now, ["EX-2"]);
    assert_eq!(members.blocked.len(), 1);
    assert_eq!(members.blocked[0].item, "EX-1");
    assert_eq!(
        members.blocked[0].blockers,
        [Blocker::OpenDependency {
            ticket: "EX-3".to_owned(),
            state: "Cleared".to_owned()
        }]
    );

    desk.moves("EX-3", &["drop"]);
    let members = batch(&desk);
    assert_eq!(members.eligible_now, ["EX-1", "EX-2"]);
    assert!(members.blocked.is_empty());
}

#[test]
fn a_quiet_started_item_differs_from_a_long_active_build() {
    let mut desk = desk_with(&[]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    let two_hours_on = |builds| Observed {
        now_ms: desk.now_ms + 2 * 3600 * 1000,
        builds,
        projection: Err("none".to_owned()),
    };
    let motion = |builds| {
        let report = why(&desk, &two_hours_on(builds));
        report
            .items
            .into_iter()
            .find(|item| item.item == "EX-1")
            .unwrap()
            .motion
    };
    assert!(matches!(
        motion(Ok(BTreeMap::new())),
        Motion::Quiet { idle_seconds } if idle_seconds >= 7200
    ));
    let building = BTreeMap::from([("EX-1".to_owned(), vec!["req-9".to_owned()])]);
    assert!(matches!(
        motion(Ok(building)),
        Motion::ActiveBuild { requests, .. } if requests == ["req-9"]
    ));
    assert!(matches!(
        motion(Err("ix-build not found".to_owned())),
        Motion::QuietUnknown { .. }
    ));
}

#[test]
fn measured_overlap_blocks_and_possible_overlap_is_shown_apart() {
    let mut desk = desk_with(&[("EX-1", &[], &["src/a.rs"]), ("EX-2", &[], &["src/a.rs"])]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    let report = why(&desk, &observed(&desk, Ok(BTreeMap::new())));
    let item = |id: &str| report.items.iter().find(|item| item.item == id).unwrap();
    assert_eq!(
        item("EX-2").blockers,
        [Blocker::MeasuredOverlap {
            with: "EX-1".to_owned(),
            files: vec!["src/a.rs".to_owned()]
        }]
    );
    assert!(item("EX-2").possible_overlap.is_empty());
    assert!(!item("EX-2").eligible_now);
    // EX-3 names no files: dispatch offers it, and the overlap is only possible.
    assert!(item("EX-3").blockers.is_empty());
    assert!(item("EX-3").eligible_now);
    assert_eq!(item("EX-3").possible_overlap.len(), 1);
    assert_eq!(item("EX-3").possible_overlap[0].with, "EX-1");
    assert!(item("EX-3").unknown_coverage.is_some());
}

#[test]
#[trace("FR-090-AC-5")]
fn a_dependency_used_by_dispatch_is_also_used_by_the_projection() {
    let desk = desk_with(&[("EX-1", &["EX-3"], &[])]);
    let pack = Pack::load(&packs().join("change")).unwrap();
    let lifecycle = Lifecycle::load(&pack).unwrap();
    let projection = crate::project::build(&crate::project::Input {
        program: "DEMO",
        revision: 1,
        plan: &desk.plan,
        lifecycle: &lifecycle,
        lanes: 2,
        lanes_source: "flag",
        plan_journeys: samples::from_plan(&desk.plan),
        log_journeys: Vec::new(),
        pull_requests: &[],
        notes: Vec::new(),
        now_ms: desk.now_ms,
    });
    let observed = Observed {
        now_ms: desk.now_ms,
        builds: Ok(BTreeMap::new()),
        projection: Ok(projection),
    };
    let report = why(&desk, &observed);
    assert_eq!(report.lanes, Some(2));
    assert!(
        report.disagreements.is_empty(),
        "{:?}",
        report.disagreements
    );
    let ex1 = report
        .items
        .iter()
        .find(|item| item.item == "EX-1")
        .unwrap();
    assert!(!ex1.eligible_now);
}

fn projected(desk: &Desk, lanes: u32, source: &'static str) -> crate::project::Projection {
    let pack = Pack::load(&packs().join("change")).unwrap();
    let lifecycle = Lifecycle::load(&pack).unwrap();
    crate::project::build(&crate::project::Input {
        program: "DEMO",
        revision: 1,
        plan: &desk.plan,
        lifecycle: &lifecycle,
        lanes,
        lanes_source: source,
        plan_journeys: samples::from_plan(&desk.plan),
        log_journeys: Vec::new(),
        pull_requests: &[],
        notes: Vec::new(),
        now_ms: desk.now_ms,
    })
}

#[test]
#[trace("FR-083-AC-4", "FR-090-AC-5")]
fn manual_batch_hold_compares_the_batch_with_dispatch() {
    let mut desk = desk_with(&[]);
    for (name, job) in [("B1", 1), ("B2", 2)] {
        desk.done("batch create", |e| {
            e.batch_create(name, &tickets([job]), None)
        });
    }
    desk.plan.batches[1].status.wait = Some(crate::plan::document::Wait {
        kind: None,
        reason: "needs B1".to_owned(),
        on: Some("B1".to_owned()),
        since_ms: desk.now_ms,
        by: "me".to_owned(),
        resumes_to: "Named".to_owned(),
    });
    let projection = projected(&desk, 2, "flag");
    let held = &projection.batches[1].tickets[0];
    assert!(
        held.waits_for
            .iter()
            .any(|wait| wait.kind == "hold" && wait.on.as_deref() == Some("B1"))
    );
    let observed = Observed {
        now_ms: desk.now_ms,
        builds: Ok(BTreeMap::new()),
        projection: Ok(projection),
    };
    let report = why(&desk, &observed);
    assert!(
        report.disagreements.is_empty(),
        "{:?}",
        report.disagreements
    );
}

#[test]
fn a_full_roster_blocks_an_unassigned_item_and_an_assumed_one_does_not() {
    let mut desk = desk_with(&[]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    let with = |source| Observed {
        now_ms: desk.now_ms,
        builds: Ok(BTreeMap::new()),
        projection: Ok(projected(&desk, 1, source)),
    };
    let report = why(&desk, &with("roster"));
    let ex2 = report.items.iter().find(|i| i.item == "EX-2").unwrap();
    assert_eq!(
        ex2.blockers,
        [Blocker::LaneLimit {
            lanes: 1,
            running: 1
        }]
    );
    let report = why(&desk, &with("assumed"));
    let ex2 = report.items.iter().find(|i| i.item == "EX-2").unwrap();
    assert!(ex2.blockers.is_empty());
    assert_eq!(report.lanes, None);
}

#[test]
fn a_hold_is_a_blocker_with_its_reason() {
    let mut desk = desk_with(&[]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    desk.done("hold", |e| {
        e.hold("EX-1", Some("pause"), waits("parts missing"))
    });
    let observed = Observed {
        now_ms: desk.now_ms,
        builds: Ok(BTreeMap::new()),
        projection: Ok(projected(&desk, 2, "flag")),
    };
    let report = why(&desk, &observed);
    let ex1 = report.items.iter().find(|i| i.item == "EX-1").unwrap();
    assert_eq!(ex1.motion, Motion::Held);
    assert_eq!(
        ex1.blockers,
        [Blocker::Hold {
            kind: None,
            on: Some("EX-99".to_owned()),
            reason: "parts missing".to_owned()
        }]
    );
}

#[test]
fn an_unknown_item_is_refused_and_a_member_can_be_asked_for_by_id() {
    let mut desk = desk_with(&[("EX-1", &["EX-3"], &[])]);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    let observed = observed(&desk, Ok(BTreeMap::new()));
    let error = explain(&desk.plan, &desk.rules, "DEMO", 1, Some("EX-77"), &observed).unwrap_err();
    assert!(error.message.contains("EX-77"), "{error}");
    let report = explain(&desk.plan, &desk.rules, "DEMO", 1, Some("EX-1"), &observed).unwrap();
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].item, "EX-1");
    assert!(!report.items[0].blockers.is_empty());
}

#[test]
#[trace("FR-090-AC-5", "FR-090-AC-6")]
fn recorded_wait_kinds_keep_a_gated_member_out_of_an_offer_but_leave_its_peer_free() {
    use crate::plan::document::WaitKind;
    let mut desk = desk_with(&[]);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    desk.plan.changes[0].status.wait = Some(crate::plan::document::Wait {
        kind: Some(WaitKind::UpstreamRelease),
        reason: "capability missing in both shipped versions".to_owned(),
        on: Some("FSL team".to_owned()),
        since_ms: desk.now_ms,
        by: "lane".into(),
        resumes_to: "Cleared".into(),
    });
    let gates = crate::factory::view::why_not_moving::explain(
        &desk.plan,
        &Default::default(),
        &crate::factory::fold::FoldRules::new(),
    );
    assert!(!gates.contains_key("EX-2"));
    assert!(gates.contains_key("B1"));
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    assert!(next.queue.iter().any(|item| item.item == "EX-2"));
    assert!(
        !next
            .queue
            .iter()
            .any(|item| item.item == "EX-1" || item.item == "B1")
    );
    let report = why(&desk, &observed(&desk, Ok(BTreeMap::new())));
    let members = report
        .items
        .iter()
        .find(|i| i.item == "B1")
        .unwrap()
        .members
        .as_ref()
        .unwrap();
    assert_eq!(members.eligible_now, ["EX-2"]);
    assert!(matches!(members.blocked[0].blockers.as_slice(),
        [Blocker::Hold {kind: Some(WaitKind::UpstreamRelease), on: Some(on), ..}] if on == "FSL team"));
    let typed = desk.plan.changes[0].status.wait.take().unwrap();
    desk.plan.batches[0].status.wait = Some(typed);
    let inherited = crate::logjam_facts::recorded_gates(&desk.plan);
    assert_eq!(inherited["EX-2"].1.kind, Some(WaitKind::UpstreamRelease));
    assert!(
        !desk
            .queue(LANE)
            .iter()
            .any(|offered| offered == "B1" || offered == "EX-1" || offered == "EX-2")
    );
}

#[test]
#[trace("FR-075-AC-6", "FR-090-AC-5", "FR-083-AC-4")]
fn recorded_wait_kinds_agree_in_dispatch_explanation_and_schedule() {
    use crate::factory::view::{Evidence, Hold as Gate, eligibility};
    use crate::plan::document::WaitKind;

    for (kind, name, reason, clearer) in [
        (
            WaitKind::OwnerDecision,
            "owner-decision",
            "decide whether to close",
            "Peter",
        ),
        (
            WaitKind::PermissionOrSafetyRefusal,
            "permission-or-safety-refusal",
            "acceptance refused to an agent",
            "Peter",
        ),
        (
            WaitKind::ClockTime,
            "clock-time",
            "validator opens at 16:00 PT",
            "clock",
        ),
        (
            WaitKind::UpstreamRelease,
            "upstream-release",
            "need the FSL capability",
            "FSL release",
        ),
        (
            WaitKind::LandingOrder,
            "landing-order",
            "land after 3302, 3309 and 3234",
            "REG",
        ),
    ] {
        let mut desk = desk_with(&[]);
        desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
        desk.moves("EX-1", &["begin"]);
        let command = Cli::try_parse_from([
            "plan",
            "hold",
            "EX-1",
            "--operation",
            "pause",
            "--kind",
            name,
            "--reason",
            reason,
            "--on",
            clearer,
        ])
        .unwrap()
        .command;
        desk.done("hold", |e| command.action.apply(e));
        let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
        assert!(!next.queue.iter().any(|item| item.item == "EX-1"));
        let wait = next
            .waiting
            .iter()
            .find(|item| item.item == "EX-1")
            .unwrap()
            .wait
            .as_ref()
            .unwrap();
        assert_eq!(
            (wait.kind, wait.reason.as_str(), wait.on.as_deref()),
            (Some(kind), reason, Some(clearer))
        );
        assert_eq!(
            eligibility(&desk.plan, "EX-1", &[], &Evidence::default()),
            [Gate::ManualHold { wait: wait.clone() }]
        );

        let gates = crate::logjam_facts::recorded_gates(&desk.plan);
        let (declaring_item, recorded_wait) = &gates["EX-1"];
        assert_eq!(declaring_item, "EX-1");
        assert_eq!(recorded_wait, wait);

        let projection = projected(&desk, 2, "flag");
        let ticket = projection
            .unbatched
            .iter()
            .find(|row| row.ticket == "EX-1")
            .unwrap();
        assert!(
            ticket
                .finish
                .reason()
                .is_some_and(|why| why.contains(reason) && why.contains(clearer))
        );
        assert!(
            ticket
                .waits_for
                .iter()
                .any(|w| w.wait_kind == Some(kind) && w.on.as_deref() == Some(clearer))
        );
        let report = why(&desk, &observed(&desk, Ok(BTreeMap::new())));
        let item = report.items.iter().find(|i| i.item == "EX-1").unwrap();
        assert!(!item.eligible_now);
        assert!(item.blockers.contains(&Blocker::Hold {
            kind: Some(kind),
            reason: reason.to_owned(),
            on: Some(clearer.to_owned()),
        }));
        desk.done("release", |e| e.release("EX-1"));
        assert!(desk.queue(LANE).iter().any(|offered| offered == "EX-1"));
    }
}

#[test]
#[trace("FR-075-AC-6", "FR-090-AC-5")]
fn recorded_wait_kinds_require_a_reason_and_a_named_clearer() {
    let mut desk = desk_with(&[]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    use crate::plan::document::WaitKind;
    for (reason, on) in [
        (" ", Some("lead")),
        ("decision", None),
        ("decision", Some(" ")),
    ] {
        desk.refused(|e| {
            e.hold(
                "EX-1",
                Some("pause"),
                Hold {
                    kind: Some(WaitKind::OwnerDecision),
                    reason: reason.into(),
                    on: on.map(str::to_owned),
                },
            )
        });
    }
    assert!(
        Cli::try_parse_from([
            "plan",
            "hold",
            "EX-1",
            "--kind",
            "owner-decision",
            "--reason",
            "decide"
        ])
        .is_err()
    );
}

#[test]
#[trace("FR-075-AC-6")]
fn recorded_wait_kinds_round_trip_in_the_plan_and_factory_log() {
    use crate::factory::event::Payload;
    use crate::plan::document::WaitKind;
    let mut store = store();
    let rules = rules();
    write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1]), REPO)
    })
    .unwrap();
    write_plan(&mut store, &rules, &with_events("move", None), |e| {
        e.move_item("EX-1", "clear", None)
    })
    .unwrap();
    write_plan(&mut store, &rules, &with_events("assign", None), |e| {
        e.assign("EX-1", Some(LANE))
    })
    .unwrap();
    write_plan(&mut store, &rules, &with_events("move", None), |e| {
        e.move_item("EX-1", "begin", None)
    })
    .unwrap();
    write_plan(&mut store, &rules, &with_events("hold", None), |e| {
        e.hold(
            "EX-1",
            Some("pause"),
            Hold {
                kind: Some(WaitKind::LandingOrder),
                reason: "land after 3302, 3309 and 3234".into(),
                on: Some("REG".into()),
            },
        )
    })
    .unwrap();
    let (_, plan) = stored(&mut store);
    let wait = plan.status("EX-1").unwrap().wait.as_ref().unwrap();
    let events = plan_log(&mut store);
    let record = events
        .iter()
        .find_map(|event| match &event.payload {
            Payload::PlanHoldSet(record) => Some(record),
            _ => None,
        })
        .unwrap();
    assert_eq!(record.kind, Some(WaitKind::LandingOrder));
    assert_eq!(
        (record.kind, &record.on, &record.reason),
        (wait.kind, &wait.on, &wait.reason)
    );
    let mut old = serde_json::to_value(record).unwrap();
    old.as_object_mut().unwrap().remove("kind");
    let old = serde_json::from_value::<crate::factory::event::HoldSet>(old).unwrap();
    assert_eq!(old.kind, None);
    assert!(serde_json::to_value(old).unwrap().get("kind").is_none());
}
