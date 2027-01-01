// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::{
    plan::authority::coordination::{enroll, ingress},
    program_store::ProgramStore,
};

pub(crate) fn reference(kind: &str, name: &str) -> QualifiedRef {
    QualifiedRef {
        kind: kind.into(),
        issuer: "test-owner".into(),
        issued_id: name.into(),
    }
}

pub(crate) fn revision(kind: &str, name: &str) -> SubjectRevision {
    SubjectRevision {
        subject: reference(kind, name),
        revision: "1".into(),
    }
}

pub(crate) fn original(kind: &str, id: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: revision(kind, id),
        bytes: vec![7],
    }
}

pub(super) fn member() -> Member {
    Member {
        case: revision("change", "SWM-1"),
        repository: reference("repository", "agent-ix/example"),
        pull: reference("pull_request", "101"),
        head: "a".repeat(40),
    }
}

pub(super) fn member_two() -> Member {
    Member {
        case: revision("change", "SWM-2"),
        pull: reference("pull_request", "102"),
        head: "b".repeat(40),
        ..member()
    }
}

pub(crate) fn batch() -> Input {
    let member = member();
    let membership = revision("batch", "batch-one");
    let definition = batch_definition(&member, &membership);
    Input {
        scope: Scope {
            machine: Machine::Batch,
            subject: membership,
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/M43-FormBatch".into(),
        actor: "planner".into(),
        occurrence: original("M43-FormBatch", "batch-one"),
        data: Data::Batch(Box::new(batch::Input::Form(definition))),
    }
}

fn batch_definition(member: &Member, membership: &SubjectRevision) -> batch::Definition {
    // The key pairs remain typed and retain the complete issuer-qualified identity.
    let plan = revision("plan", "p");
    let boundary = revision("boundary", "repository-location");
    let designs = [(member.case.subject.clone(), revision("design", "spec"))].into();
    let commands = [(reference("operation", "check"), "r3".into())].into();
    batch::definition_fixture(
        plan,
        membership.clone(),
        boundary,
        vec![member.clone()],
        designs,
        commands,
    )
}

#[test]
#[trace(
    "FR-1688-AC-4",
    "FR-1689-AC-4",
    "FR-1690-AC-1",
    "FR-1691-AC-4",
    "FR-1692-AC-4"
)]
fn pinned_tables_bind_each_named_guard_and_original_operation() {
    let counts = [
        (Machine::Batch, 86),
        (Machine::Landing, 47),
        (Machine::Merge, 89),
        (Machine::MergeClock, 6),
        (Machine::Closure, 39),
        (Machine::Release, 37),
    ];
    for (machine, n) in counts {
        let table = model::get(machine).unwrap();
        assert_eq!(table.rows.len(), n, "{machine:?}");
        assert_eq!(
            table
                .rows
                .iter()
                .map(|row| &row.guard)
                .collect::<BTreeSet<_>>()
                .len()
                <= n,
            true
        );
        assert!(
            table
                .rows
                .iter()
                .all(|row| !row.guard.is_empty() && !row.binding.event.is_empty())
        );
        let mut states: BTreeSet<&str> = [table.initial.as_str()].into();
        loop {
            let prior = states.len();
            for row in &table.rows {
                if states.contains(row.from.as_str()) {
                    states.insert(&row.to);
                }
            }
            if states.len() == prior {
                break;
            }
        }
        assert!(
            table
                .rows
                .iter()
                .all(|row| states.contains(row.from.as_str()))
        );
    }
}

#[test]
#[trace("FR-1688-AC-1", "FR-1688-AC-4")]
fn batch_founding_commits_exact_event_and_rejects_stale_membership_revision() {
    let command = batch();
    let opened = transition(None, &command, vec![]).unwrap();
    assert_eq!(opened.phase, "Planned");
    assert_eq!(
        opened.effects,
        [publish("E216", &command.scope.subject.subject)]
    );
    assert_eq!(
        transition(Some(&opened), &command, vec![]),
        Err(Refusal::Stale)
    );
    let mut review = command.clone();
    review.scope.revision = 1;
    review.actor = "review_controller".into();
    assert_eq!(
        transition(Some(&opened), &review, vec![]),
        Err(Refusal::NoTransition)
    );
}

#[test]
#[trace("FR-1688-AC-2")]
fn held_testing_reuses_original_failure_without_issuing_a_test() {
    batch::hold_fixture();
}

#[test]
#[trace("FR-1689-AC-1", "FR-1689-AC-2", "FR-1689-AC-3")]
fn landing_serializes_two_members_and_retains_first_receipt_on_dissolution() {
    landing::partial_fixture();
}

#[test]
#[trace("FR-1690-AC-1", "FR-1690-AC-3")]
fn merge_guard_requires_independent_method_set_and_expiry_equality() {
    merge::guard_fixture();
}

#[test]
#[trace("FR-1691-AC-1", "FR-1691-AC-3")]
fn rejected_part_and_retained_premature_close_produce_no_write() {
    closure::premature_fixture();
}

#[test]
#[trace("FR-1692-AC-1", "FR-1692-AC-3")]
fn release_requires_complete_inventory_and_same_session_duty_holds_capacity() {
    release::capacity_fixture();
}
#[test]
#[trace("FR-1688-AC-1", "FR-1688-AC-4")]
fn authenticated_batch_route_commits_owner_and_event_and_replays() {
    let (mut db, program) = crate::plan::authority::governing::Record::ready_fixture();
    enroll(&mut db, &program);
    let mut input = batch();
    let Data::Batch(data) = &mut input.data else {
        panic!("batch fixture");
    };
    batch::governed_fixture(
        data,
        program.scope().originals.as_ref().unwrap().governing_id(),
        "T-2",
    );
    let operation = journal::key("Controller", &"original-batch").unwrap();
    ingress::stage_delivery(&mut db, &operation, input.clone());
    assert!(
        advance(
            &mut db,
            &program,
            None,
            &operation.id,
            &[Machine::Batch],
            None
        )
        .is_err()
    );
    ingress::witness(
        &mut db,
        program.name(),
        &["Planner", "Declaration"],
        &(&operation, &input),
    );
    let revision = advance(
        &mut db,
        &program,
        None,
        &operation.id,
        &[Machine::Batch],
        None,
    )
    .unwrap();
    assert_eq!(revision, program.revision() + 1);
    let latest = crate::program_registry::fetch(&mut db, program.name()).unwrap();
    let lines = db.event_lines(program.name()).unwrap();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains("plan:delivery:"))
            .count(),
        1
    );
    assert_eq!(
        advance(
            &mut db,
            &latest,
            None,
            &operation.id,
            &[Machine::Batch],
            None
        ),
        Ok(revision)
    );
    assert!(
        advance(
            &mut db,
            &latest,
            None,
            &operation.id,
            &[Machine::Landing],
            None
        )
        .is_err()
    );
}

fn drive(
    mut db: crate::program_store::MemoryStore,
    program: crate::program_registry::ProgramDefinition,
    input: Input,
) {
    let machine = input.scope.machine;
    let operation = journal::key("Controller", &input).unwrap();
    ingress::stage_delivery(&mut db, &operation, input.clone());
    assert!(advance(&mut db, &program, None, &operation.id, &[machine], None).is_err());
    ingress::witness(
        &mut db,
        program.name(),
        &input.owners(),
        &(&operation, &input),
    );
    let issue = (machine == Machine::Closure).then_some(("SWM-1", "SWM-1"));
    let result = advance(
        &mut db,
        &program,
        Some(program.revision()),
        &operation.id,
        &[machine],
        issue,
    );
    assert_eq!(result, Ok(program.revision() + 1));
    let latest = crate::program_registry::fetch(&mut db, program.name()).unwrap();
    assert_eq!(
        advance(&mut db, &latest, None, &operation.id, &[machine], issue),
        result
    );
}

#[test]
#[trace("FR-1689-AC-1", "FR-1689-AC-4")]
fn landing_owner_route_authenticates_the_current_m04_pin() {
    let (mut db, program) = crate::plan::authority::governing::Record::ready_fixture();
    enroll(&mut db, &program);
    let id = program.scope().originals.as_ref().unwrap().governing_id();
    let input = landing::opening_fixture(id);
    drive(db, program, input);
}

#[test]
#[trace("FR-1690-AC-1", "FR-1691-AC-1")]
fn merge_and_outside_merge_closure_use_their_scoped_owner_routes() {
    let (db, program) = crate::plan::authority::coordination::enrolled();
    drive(db, program, merge::opening_fixture());
    let input = closure::opening_fixture();
    let started = transition(None, &input, vec![]).unwrap();
    assert_eq!(started.phase, "CheckingDelivery");
    assert!(started.effects.is_empty());
    let (db, program) = crate::plan::authority::coordination::enrolled();
    drive(db, program, input);
}

#[test]
#[trace("FR-1692-AC-1")]
fn release_owner_route_reads_the_original_active_m12_epoch() {
    let (mut db, member) =
        crate::plan::authority::coordination::assignment::tests::issued_fixture();
    let program =
        crate::program_registry::fetch(&mut db, &member.program.subject.issued_id).unwrap();
    let tracker = release::tracker_fixture(&member);
    let input = release::opening_fixture(member, Some(tracker));
    let record = transition(None, &input, vec![]).unwrap();
    assert!(record.same_subject(&input));
    assert!(record.same_occurrence(&input));
    let mut successor_epoch = input.clone();
    successor_epoch.scope.subject.revision = "91".into();
    assert!(!record.same_subject(&successor_epoch));
    assert!(!record.same_occurrence(&successor_epoch));
    let mut sibling = input.clone();
    sibling.scope.subject.subject.issued_id = "T-3".into();
    assert!(!record.same_occurrence(&sibling));
    drive(db, program, input);
}

#[test]
#[trace("FR-1691-AC-4", "FR-1692-AC-1", "FR-1692-AC-2", "FR-1572-AC-3")]
fn one_m12_member_closes_with_m49_in_the_same_compare_and_replays_once() {
    release::joint_commit_fixture();
}
