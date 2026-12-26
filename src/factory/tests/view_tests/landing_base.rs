// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::factory::model::HostName;

fn subjects(base: &str) -> Vec<BuildSubject> {
    let mut group = subject_of(BuildSubjectKind::LandingGroup, "G-1", None);
    group.base = Some(head(base));
    vec![
        group,
        subject_of(BuildSubjectKind::Batch, "B-1", None),
        subject_of(BuildSubjectKind::Ticket, "T-1", Some("h1")),
        subject_of(BuildSubjectKind::Ticket, "T-2", Some("h2")),
    ]
}

fn shared_log(world: &World) -> Vec<Event> {
    let log = log_in(world._dir.path());
    let mut writer = log.lock().unwrap();
    let mut facts: Vec<_> = two_open().into_iter().map(|event| event.fact).collect();
    facts.push(build_queued("build:q", 25, "r1", subjects("base1")).fact);
    writer.append(facts, secs(25)).unwrap();
    let mut end = build_ended(
        "build:end",
        30,
        "r1",
        subjects("base1"),
        BuildOutcome::Succeeded,
        true,
    )
    .fact;
    end.host = Some(HostName::new("titan").unwrap());
    let first = writer.append(vec![end.clone()], secs(31)).unwrap();
    assert_eq!(first.appended.len(), 1);
    end.host = Some(HostName::new("luna").unwrap());
    let second = writer.append(vec![end], secs(32)).unwrap();
    assert_eq!((second.appended.len(), second.duplicates), (0, 1));
    assert!(second.conflicts.is_empty());
    log.read().unwrap()
}

#[trace(
    "FR-088-AC-15",
    "FR-088-AC-17",
    "FR-088-AC-22",
    "FR-090-AC-9",
    "FR-090-AC-10"
)]
#[test]
fn changing_only_the_landing_base_invalidates_the_group_pass_and_queue_result() {
    let mut world = world();
    world.plan.landing_groups[0].base = Some("base1".into());
    let events = shared_log(&world);
    let inspect = |world: &World| {
        let replay = world.replay(&events);
        let group = item(&replay, FoldKind::LandingGroup, "G-1");
        let batch = item(&replay, FoldKind::Batch, "B-1");
        assert_eq!(batch.state, "Landing");
        assert!(batch.facts["tested_head"]);
        let report = view(
            world,
            &events,
            Cut::default(),
            &[Section::MergeQueue, Section::Builds],
        );
        let builds = data(&report.builds);
        assert_eq!(builds.total, 1);
        let request = &builds.requests[0];
        assert_eq!(request.request.store_id.as_str(), "store");
        assert_eq!(request.request.request_id.as_str(), "r1");
        assert_eq!(request.outcome, Some(BuildOutcome::Succeeded));
        assert!(request.groups.contains("G-1"));
        assert!(request.batches.contains("B-1"));
        for id in ["T-1", "T-2"] {
            assert_eq!(builds.by_ticket[id], [request.request.clone()]);
        }
        let slot = &data(&report.merge_queue).groups[0];
        assert_eq!(slot.group, "G-1");
        assert_eq!(slot.base, world.plan.landing_groups[0].base);
        assert_eq!(slot.submitted, None);
        (
            group.state.clone(),
            group.facts["tested_head"],
            slot.build.clone(),
            slot.outcome,
        )
    };
    let Subject::Build(request) = crate::factory::event::build_subject("store", "r1").unwrap()
    else {
        unreachable!()
    };
    assert_eq!(
        inspect(&world),
        (
            "Passed".into(),
            true,
            Some(request),
            Some(BuildOutcome::Succeeded)
        )
    );
    world.plan.landing_groups[0].base = Some("base2".into());
    assert_eq!(
        inspect(&world),
        ("Forming".into(), false, None, None),
        "G-1 on base2 cannot use the pass or request from base1"
    );
}

#[trace("FR-090-AC-10")]
#[test]
fn a_submitted_request_cannot_override_the_landing_base() {
    let mut world = world();
    world.plan.landing_groups[0].base = Some("base2".into());
    world.plan.landing_groups[0].submitted = Some("r1".into());
    let report = view(
        &world,
        &shared_log(&world),
        Cut::default(),
        &[Section::MergeQueue],
    );
    let slot = &data(&report.merge_queue).groups[0];
    assert_eq!(slot.submitted.as_deref(), Some("r1"));
    assert_eq!((&slot.build, slot.outcome), (&None, None));
}
