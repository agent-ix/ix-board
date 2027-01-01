// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases,
    tests::{member_two, original, reference, revision},
};

#[test]
#[trace("FR-1689-AC-1", "FR-1689-AC-2", "FR-1689-AC-3", "FR-1689-AC-4")]
fn each_landing_binding() {
    row_cases::run(Machine::Landing, fixture);
}

fn fixture(row: &row_cases::RowCase) -> (Record, Data) {
    let open = opening_fixture("governing declaration");
    let mut head = transition(None, &open, Vec::new()).unwrap();
    let super::super::State::Landing(state) = &mut head.next else {
        panic!("landing fixture");
    };
    let secondary = member_two();
    state.definition.contributors.insert(
        secondary.case.subject.clone(),
        [(
            reference("command", "second verification"),
            "approved".to_owned(),
        )]
        .into(),
    );
    state.definition.ordered.push(secondary);
    let first = state.definition.ordered[0].clone();
    let operation = row.binding.operation.as_str();
    let number = operation.trim_start_matches("m44_b").parse::<u8>().unwrap();
    let expected = Verification {
        request: reference("build", "original combined request"),
        pin: state.definition.membership.clone(),
        scope: state.definition.test_scope().unwrap(),
        commands: state.definition.union().unwrap(),
        verdict: TestOutcome::Live,
    };
    let attempt = Attempt {
        intent: revision("intent", "exact next member"),
        reservation: revision("E391", "exact reservation"),
        lookup: reference("lookup", "exact lookup"),
        attempt: reference("attempt", "exact attempt"),
    };
    let unused = original("E009", "original final nonapplication");
    if row.from == "PartlyLanded" || matches!(number, 29 | 30 | 35 | 36) {
        state.landed.push(MergeReceipt {
            original: original("E201", "first member"),
            candidate: first.clone(),
            target: state.definition.target.clone(),
            base: state.expected_base.clone(),
            commit: "4".repeat(40),
            attempt: Some(Attempt {
                attempt: reference("attempt", "earlier member"),
                ..attempt.clone()
            }),
        });
        state.expected_base = "4".repeat(40);
    }
    let data = match number {
        1 => Input::Test(expected),
        2..=4 => {
            state.test = Some(expected.clone());
            let verdict = match number {
                2 => TestOutcome::Passed,
                3 => TestOutcome::Failed,
                _ => TestOutcome::NoVerdict,
            };
            Input::Test(Verification {
                verdict,
                ..expected
            })
        }
        5 | 6 => {
            let mut membership = state.definition.membership.clone();
            membership.revision = "2".into();
            Input::Repin {
                membership,
                base: "3".repeat(40),
                tree: "5".repeat(40),
                heads: state.definition.ordered.clone(),
            }
        }
        7..=12 => Input::MemberChanged {
            member: first.clone(),
            head: "c".repeat(40),
            unused,
        },
        13..=18 => Input::BatchHeld {
            affected: vec![first.case.subject],
            unused,
        },
        19..=23 => {
            let partition = state.partition();
            state.partition = Some(partition.clone());
            Input::ProjectDissolution(partition)
        }
        24 => {
            state.inflight = Some(attempt.clone());
            Input::PendingDissolution {
                attempt,
                authority: original("dissolution_authorized", "original scoped request"),
            }
        }
        25 | 26 => {
            state.test = Some(Verification {
                verdict: TestOutcome::Passed,
                ..expected.clone()
            });
            Input::Begin {
                candidate: state.next_member().unwrap().clone(),
                expected_base: state.expected_base.clone(),
                attempt,
                test: expected.request,
            }
        }
        27..=32 => {
            state.inflight = Some(attempt.clone());
            if matches!(number, 31 | 32) {
                state.pending_dissolution = Some(original("DissolutionAuthorized", "scope owner"));
            }
            Input::Merged(MergeReceipt {
                original: original("E201", "next actual member"),
                candidate: state.next_member().unwrap().clone(),
                target: state.definition.target.clone(),
                base: state.expected_base.clone(),
                commit: "6".repeat(40),
                attempt: Some(attempt),
            })
        }
        33..=38 => {
            state.inflight = Some(attempt.clone());
            Input::NotApplied {
                attempt,
                finality: unused,
                current_pins: number <= 36,
            }
        }
        39 => {
            state.inflight = Some(attempt.clone());
            Input::Uncertain(attempt)
        }
        40 | 41 => {
            let record = row_cases::occurrence(row);
            state.terminal = Some(record.clone());
            Input::ProjectTerminal(record)
        }
        42 | 44..=47 => Input::Dissolve {
            cause: row_cases::occurrence(row),
            unused,
            partition: state.partition(),
        },
        43 => {
            let partition = state.partition();
            let mut returned = QualifiedMap::default();
            for member in &partition.returning {
                returned.insert(member.clone(), original("M43-return", &member.issued_id));
            }
            state.partition = Some(partition);
            Input::Account { returned }
        }
        _ => panic!("missing landing fixture {operation}"),
    };
    (head, Data::Landing(Box::new(data)))
}
