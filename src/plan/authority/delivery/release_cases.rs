// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases,
    tests::{original, reference, revision},
};

#[test]
#[trace("FR-1692-AC-1", "FR-1692-AC-2", "FR-1692-AC-3", "FR-1692-AC-4")]
fn each_release_binding() {
    let (_, member) = super::super::super::coordination::assignment::tests::issued_fixture();
    row_cases::run(Machine::Release, |row| fixture(row, &member));
}

fn fixture(row: &row_cases::RowCase, member: &CaseAuthorityCut) -> (Record, Data) {
    let operation = row.binding.operation.as_str();
    let tracker = tracker_fixture(member);
    let open = opening_fixture(
        member.clone(),
        (operation != "m49_t16_case").then_some(tracker.clone()),
    );
    let mut before = transition(None, &open, Vec::new()).unwrap();
    let super::super::State::Release(state) = &mut before.next else {
        panic!("release fixture");
    };
    let child = reference("child", "original child");
    let resource = reference("worktree", "original resource");
    let effect = reference("effect", "original effect");
    let wait = reference("wake", "original wait");
    state.scope.children.insert(child.clone());
    state.scope.resources.insert(resource.clone());
    state.scope.effects.insert(effect.clone());
    state.scope.waits.insert(wait.clone());
    let settled = |item: &QualifiedRef| -> Inventory {
        [(
            item.clone(),
            ResourceCustody::Settled(original("receipt", &item.issued_id)),
        )]
        .into()
    };
    let owned = |item: &QualifiedRef| -> Inventory {
        [(
            item.clone(),
            ResourceCustody::Owned(original("current_custody", &item.issued_id)),
        )]
        .into()
    };
    let children = settled(&child);
    let resources = settled(&resource);
    let effects = settled(&effect);
    let waits = settled(&wait);
    let outcome = original("E205", "original terminal disposition");
    state.outcome = Some(outcome.clone());
    state.child_settlement = Some(children.clone());
    state.resource_settlement = Some(resources.clone());
    state.effect_settlement = Some(effects.clone());
    state.wake_settlement = Some(waits.clone());
    let release = original("M49-EvaluateRelease", "original joint release");
    if row.from == "Released" {
        state.release = Some(release.clone());
    }
    let clock = merge::Clock {
        instance: revision("clock", "original settlement"),
        owner: reference("clock", "board"),
        armed_at: 10,
        expires: 100,
    };
    let data = match operation {
        "m49_t02" | "m49_t02_readback" => {
            state.outcome = None;
            Input::CaseOutcome {
                member: member.clone(),
                original: if operation == "m49_t02" {
                    row_cases::occurrence(row)
                } else {
                    outcome
                },
                tracker_closed: Some(original("M48-ClosureFinalized", "original qualified close")),
            }
        }
        "m49_t04" => Input::Transferred {
            member: member.clone(),
            fence: original("Runtime-fence", "original predecessor"),
        },
        "m49_t05" => Input::Withdrawn {
            member: member.clone(),
            original: row_cases::occurrence(row),
        },
        "m49_t06" => Input::Proposed(member.clone()),
        "m49_t07" => Input::Start {
            original: outcome,
            arm: Some(clock.clone()),
        },
        "m49_t08_evaluate" | "m49_t08_child" | "m49_t08_inventory" => Input::Children {
            inventory: children,
            arm: Some(clock.clone()),
        },
        "m49_t09" => Input::Children {
            inventory: owned(&child),
            arm: None,
        },
        "m49_t10_fence" | "m49_t10_close" => Input::Generation {
            generation: member.native_generation.clone(),
        },
        "m49_t10_cleanup" => Input::Cleanup {
            worktree: resource.clone(),
            ordered: vec![resource.clone()],
            exclusions: BTreeSet::new(),
        },
        "m49_t11_evaluate" | "m49_t11_cleanup" | "m49_t11_artifact" | "m49_t11_resource" => {
            Input::Resources {
                inventory: resources,
                arm: Some(clock.clone()),
            }
        }
        "m49_t12" => Input::Resources {
            inventory: owned(&resource),
            arm: None,
        },
        "m49_t13_request" | "m49_t13_publication" => Input::ResourceNotice { resource },
        "m49_t14_evaluate" | "m49_t14_wait" => Input::Effects {
            inventory: effects,
            wakes: waits,
            arm: Some(clock.clone()),
        },
        "m49_t15_evaluation" => Input::Effects {
            inventory: owned(&effect),
            wakes: waits,
            arm: None,
        },
        "m49_t16_ticket" | "m49_t16_case" => Input::Commit {
            member: member.clone(),
            settlement: original("case-settlement", "exact original outcome"),
            children,
            resources,
            effects,
            wakes: waits,
            duties: QualifiedMap::default(),
            arm: None,
        },
        "m49_t17" | "m49_t18" => Input::Measure(Capacity {
            release,
            scope: member.clone(),
            measurement: original("measurement", "M13 exact lane and epoch"),
            released: 1,
            remaining: if operation == "m49_t17" { 1 } else { 0 },
            sibling_epochs: QualifiedMap::default(),
            lane_enabled: true,
            duties: QualifiedMap::default(),
        }),
        "m49_t19" => Input::CapacityUnknown,
        "m49_t20_1" | "m49_t20_2" | "m49_t20_3" | "m49_t20_4" | "m49_t20_5" => {
            Input::Reopen(tracker.issue)
        }
        "m49_t25_clock_1" | "m49_t25_clock_2" | "m49_t25_clock_3" | "m49_t25_clock_4" => {
            state.clock = Some(clock.clone());
            Input::Deadline {
                clock: clock.clone(),
                observed_at: clock.expires,
            }
        }
        operation => panic!("missing M49 fixture {operation}"),
    };
    (before, Data::Release(Box::new(data)))
}
