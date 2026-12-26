// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;

fn cleared() -> Desk {
    let mut desk = Desk::with_jobs(3);
    for change in tickets(1..=3) {
        desk.moves(&change, &["clear"]);
    }
    desk
}

#[test]
#[trace("FR-090-AC-5", "FR-090-AC-6")]
fn recorded_wait_kinds_keep_a_gated_member_out_of_an_offer_but_leave_its_peer_free() {
    use crate::plan::document::WaitKind;
    let mut desk = cleared();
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
#[trace("FR-075-AC-6", "FR-090-AC-5")]
fn recorded_wait_kinds_agree_in_dispatch_and_the_factory_view() {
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
        let mut desk = cleared();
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
        desk.done("release", |e| e.release("EX-1"));
        assert!(desk.queue(LANE).iter().any(|offered| offered == "EX-1"));
    }
}

#[test]
#[trace("FR-075-AC-6", "FR-090-AC-5")]
fn recorded_wait_kinds_require_a_reason_and_a_named_clearer() {
    let mut desk = cleared();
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
