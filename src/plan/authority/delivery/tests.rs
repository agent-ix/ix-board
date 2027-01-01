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

pub(in crate::plan::authority) fn batch() -> Input {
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

pub(crate) fn command_fixture() -> (
    crate::program_store::MemoryStore,
    crate::program_registry::ProgramDefinition,
    String,
) {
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
    let operation = journal::key("Controller", &input).unwrap();
    ingress::stage_delivery(&mut db, &operation, input.clone());
    ingress::witness(
        &mut db,
        program.name(),
        &["Planner", "Declaration"],
        &(&operation, &input),
    );
    let declaration = membership_read(
        &journal::Journal::recover(&mut db, &program).unwrap(),
        &input,
    )
    .unwrap()
    .unwrap();
    ingress::attest_fixture(&mut db, "Planner", &declaration);
    ingress::attest_fixture(&mut db, "Declaration", &declaration);
    (db, program, operation.id)
}

pub(crate) fn closure_command_fixture() -> (
    crate::program_store::MemoryStore,
    crate::program_registry::ProgramDefinition,
    String,
    String,
) {
    let (mut db, scope) = crate::plan::authority::coordination::assignment::tests::issued_fixture();
    let program =
        crate::program_registry::fetch(&mut db, &scope.program.subject.issued_id).unwrap();
    let input = closure::open_fixture(release::tracker_fixture(&scope));
    let operation = journal::key("Controller", &input).unwrap();
    ingress::stage_delivery(&mut db, &operation, input.clone());
    ingress::witness(
        &mut db,
        program.name(),
        &["Case", "Merge", "Repository"],
        &(&operation, &input),
    );
    (db, program, operation.id, scope.case.issued_id)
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
#[trace("FR-1688-AC-4", "FR-1689-AC-4")]
fn pinned_tables_bind_each_named_guard_and_original_operation() {
    use serde_json::Value;
    let contracts = [
        (
            Machine::Batch,
            86,
            include_str!("../../../../spec/machines/M43.md"),
        ),
        (
            Machine::Landing,
            47,
            include_str!("../../../../spec/machines/M44.md"),
        ),
        (
            Machine::Merge,
            89,
            include_str!("../../../../spec/machines/merge/machine.md"),
        ),
        (
            Machine::MergeClock,
            6,
            include_str!("../../../../spec/machines/merge/clock-projection.md"),
        ),
        (
            Machine::Closure,
            39,
            include_str!("../../../../spec/machines/closure/machine.md"),
        ),
        (
            Machine::Release,
            37,
            include_str!("../../../../spec/machines/assignment-release/machine.md"),
        ),
    ];
    for (machine, n, source) in contracts {
        let closing_header = source[4..].find("\n---\n").unwrap() + 4;
        let header: Value = serde_yaml::from_str(&source[4..closing_header]).unwrap();
        let contract = &header["operating_contract"];
        let bindings = contract["transitions"].as_array().unwrap();
        let attachments: BTreeMap<_, _> = source[closing_header..]
            .lines()
            .filter_map(|line| {
                let cells: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
                let [from, to, operation, guard, _] = cells.as_slice() else {
                    return None;
                };
                bindings
                    .iter()
                    .any(|binding| binding["operation"] == *operation)
                    .then_some((*operation, (*from, *to, *guard)))
            })
            .collect();
        let table = model::get(machine).unwrap();
        assert_eq!(table.initial, contract["initial_state"]);
        assert_eq!(
            (table.rows.len(), bindings.len(), attachments.len()),
            (n, n, n),
            "{machine:?}"
        );
        let mut seen = BTreeSet::new();
        for row in &table.rows {
            let operation = row.binding.operation.as_str();
            assert!(seen.insert(operation), "{operation}");
            let binding = bindings
                .iter()
                .find(|binding| binding["operation"] == operation)
                .unwrap();
            assert_eq!(
                &serde_json::to_value(&row.binding).unwrap(),
                binding,
                "{operation}"
            );
            assert_eq!(
                (row.from.as_str(), row.to.as_str(), row.guard.as_str()),
                attachments[operation],
                "{operation}"
            );
            let guard = contract["guards"]
                .as_array()
                .unwrap()
                .iter()
                .find(|guard| guard["clause"] == row.guard)
                .unwrap();
            assert_eq!(
                serde_json::to_value(row.unknown).unwrap(),
                guard["on_unknown"],
                "{operation}"
            );
        }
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
#[trace("FR-1688-AC-3")]
fn batch_landing_retains_original_review_and_accounts_for_each_member() {
    batch::review_and_terminal_fixture();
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
#[trace("FR-1691-AC-2", "FR-1691-AC-4")]
fn tracker_finalization_retires_original_uncertainty_and_preserves_attempt_history() {
    closure::uncertainty_fixture();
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
    let read = membership_read(
        &journal::Journal::recover(&mut db, &program).unwrap(),
        &input,
    )
    .unwrap()
    .unwrap();
    let mut wrong = read.clone();
    wrong.declaration = "another declaration".into();
    ingress::attest_fixture(&mut db, "Planner", &read);
    ingress::attest_fixture(&mut db, "Declaration", &wrong);
    assert_eq!(
        advance(
            &mut db,
            &program,
            None,
            &operation.id,
            &[Machine::Batch],
            None
        ),
        Err(Hold::Unverified("complete ordered delivery membership"))
    );
    ingress::attest_fixture(&mut db, "Declaration", &read);
    db.owner_sources
        .insert("principal:Planner".into(), "replacement planner".into());
    assert_eq!(
        advance(
            &mut db,
            &program,
            None,
            &operation.id,
            &[Machine::Batch],
            None
        ),
        Err(Hold::Unverified("Planner"))
    );
    ingress::attest_fixture(&mut db, "Planner", &read);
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

#[test]
#[trace("FR-1688-AC-4")]
fn batch_dispatch_and_hold_retain_individually_delegated_originals() {
    let (mut db, program, id) = command_fixture();
    let mut form = batch();
    let Data::Batch(data) = &mut form.data else {
        panic!("batch fixture");
    };
    batch::governed_fixture(
        data,
        program.scope().originals.as_ref().unwrap().governing_id(),
        "T-2",
    );
    advance(&mut db, &program, None, &id, &[Machine::Batch], None).unwrap();

    let [dispatch, hold] = batch::dispatch_and_hold_fixture(&form);
    for (input, owners, changed) in [
        (
            dispatch,
            &["Planner", "Dispatch", "Case", "Declaration"][..],
            "Dispatch",
        ),
        (hold, &["Planner", "Custody"][..], "Custody"),
    ] {
        let current = crate::program_registry::fetch(&mut db, program.name()).unwrap();
        let operation = journal::key("Controller", &input).unwrap();
        ingress::stage_delivery(&mut db, &operation, input.clone());
        ingress::witness(&mut db, program.name(), owners, &(&operation, &input));
        db.owner_sources
            .insert(format!("principal:{changed}"), "different delegate".into());
        let before = db.event_lines(program.name()).unwrap();
        assert_eq!(
            advance(
                &mut db,
                &current,
                None,
                &operation.id,
                &[Machine::Batch],
                None
            ),
            Err(Hold::Unverified(changed))
        );
        assert_eq!(db.event_lines(program.name()).unwrap(), before);
        ingress::witness(&mut db, program.name(), owners, &(&operation, &input));
        let next = advance(
            &mut db,
            &current,
            None,
            &operation.id,
            &[Machine::Batch],
            None,
        )
        .unwrap();
        assert_eq!(next, current.revision() + 1);
        let durable = db.event_lines(program.name()).unwrap();
        assert_eq!(durable.len(), before.len() + 1);
        assert!(
            durable
                .last()
                .unwrap()
                .contains(&serde_json::to_string(&input.occurrence).unwrap())
        );
        let current = crate::program_registry::fetch(&mut db, program.name()).unwrap();
        assert_eq!(
            advance(
                &mut db,
                &current,
                None,
                &operation.id,
                &[Machine::Batch],
                None
            ),
            Ok(next)
        );
        assert_eq!(db.event_lines(program.name()).unwrap(), durable);
    }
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
    if machine == Machine::Landing {
        let retained = membership_read(
            &journal::Journal::recover(&mut db, &program).unwrap(),
            &input,
        )
        .unwrap()
        .unwrap();
        ingress::attest_fixture(&mut db, "Planner", &retained);
        ingress::attest_fixture(&mut db, "Batch", &retained);
    }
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
#[trace("FR-1689-AC-1", "FR-1689-AC-3", "FR-1689-AC-4")]
fn authenticated_landing_compares_exact_union_pin_and_dissolution_accounting() {
    let (mut db, program) = crate::plan::authority::governing::Record::ready_fixture();
    enroll(&mut db, &program);
    let id = program.scope().originals.as_ref().unwrap().governing_id();
    let input = landing::opening_fixture(id);
    let operation = journal::key("Controller", &input).unwrap();
    ingress::stage_delivery(&mut db, &operation, input.clone());
    ingress::witness(
        &mut db,
        program.name(),
        &["Planner", "Batch", "Review", "Repository"],
        &(&operation, &input),
    );
    let declaration = membership_read(
        &journal::Journal::recover(&mut db, &program).unwrap(),
        &input,
    )
    .unwrap()
    .unwrap();
    ingress::attest_fixture(&mut db, "Planner", &declaration);
    ingress::attest_fixture(&mut db, "Batch", &declaration);
    let revision = advance(
        &mut db,
        &program,
        None,
        &operation.id,
        &[Machine::Landing],
        None,
    )
    .unwrap();
    let p = crate::program_registry::fetch(&mut db, program.name()).unwrap();
    let submit = |db: &mut crate::program_store::MemoryStore, substituted| {
        let test = landing::combined_test_fixture(&input, substituted);
        let operation = journal::key("Controller", &test).unwrap();
        ingress::stage_delivery(db, &operation, test.clone());
        ingress::witness(db, p.name(), &["Build", "Repository"], &(&operation, &test));
        advance(db, &p, None, &operation.id, &[Machine::Landing], None)
    };
    let before = db.event_lines(p.name()).unwrap();
    assert_eq!(submit(&mut db, true), Err(Hold::Conflict));
    assert_eq!(db.event_lines(p.name()).unwrap(), before);
    assert_eq!(submit(&mut db, false), Ok(revision + 1));

    let move_through_board = |db: &mut crate::program_store::MemoryStore, input: &Input, owners| {
        let program = crate::program_registry::fetch(db, p.name()).unwrap();
        let operation = journal::key("Controller", input).unwrap();
        ingress::stage_delivery(db, &operation, input.clone());
        ingress::witness(db, p.name(), owners, &(&operation, input));
        advance(
            db,
            &program,
            Some(program.revision()),
            &operation.id,
            &[Machine::Landing],
            None,
        )
    };
    let [stale_pin, changed, missing_return, accounted] = landing::dissolution_fixture(&input);
    let guarded = db.event_lines(p.name()).unwrap();
    assert!(move_through_board(&mut db, &stale_pin, &["Repository", "Custody"]).is_err());
    assert_eq!(db.event_lines(p.name()).unwrap(), guarded);
    assert_eq!(
        move_through_board(&mut db, &changed, &["Repository", "Custody"]),
        Ok(revision + 2)
    );
    let dissolving = db.event_lines(p.name()).unwrap();
    assert_eq!(
        move_through_board(&mut db, &missing_return, &["Batch", "Custody"]),
        Err(Hold::Unverified("M43 returned members"))
    );
    assert_eq!(db.event_lines(p.name()).unwrap(), dissolving);
    assert_eq!(
        move_through_board(&mut db, &accounted, &["Batch", "Custody"]),
        Ok(revision + 3)
    );
    assert_eq!(
        move_through_board(&mut db, &accounted, &["Batch", "Custody"]),
        Ok(revision + 3)
    );
    let emitted = db.event_lines(p.name()).unwrap();
    for (expected, input) in [("E429", &changed), ("E221", &accounted)] {
        let facts = emitted
            .iter()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|line| line["payload"]["event"] == expected)
            .collect::<Vec<_>>();
        assert_eq!(facts.len(), 1, "{expected}");
        assert_eq!(
            facts[0]["payload"]["source_input"],
            serde_json::to_value(&input.occurrence).unwrap()
        );
    }
    let requests = emitted
        .iter()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|line| line["payload"]["event"] == "owner_request")
        .map(|line| {
            serde_json::from_value::<OwnerRequest>(line["payload"]["request"].clone()).unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(requests.len(), 2);
    let cancel = requests
        .iter()
        .find(|request| request.kind == RequestKind::CancelOriginalCombinedTest)
        .unwrap();
    assert_eq!(cancel.subject, reference("build", "combined"));
    assert_eq!(
        cancel.predecessor,
        Some(journal::key("Controller", &landing::combined_test_fixture(&input, false)).unwrap())
    );
    assert_eq!(
        cancel.decision,
        journal::key("Controller", &changed).unwrap()
    );
    assert_eq!(cancel.input, changed);
    effect::permission_tests::assert_original_handoff(&mut db, p.name(), Machine::Landing, cancel);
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
#[trace(
    "FR-1690-AC-3",
    "FR-1691-AC-4",
    "FR-1692-AC-1",
    "FR-1692-AC-2",
    "FR-1572-AC-3"
)]
fn one_m12_member_closes_with_m49_in_the_same_compare_and_replays_once() {
    release::joint_commit_fixture();
}
