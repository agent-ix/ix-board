// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases,
    tests::{member_two, original, reference, revision},
};

#[test]
#[trace("FR-1688-AC-1", "FR-1688-AC-2", "FR-1688-AC-3", "FR-1688-AC-4")]
fn each_batch_binding() {
    row_cases::run(Machine::Batch, fixture);
}

fn fixture(row: &row_cases::RowCase) -> (Record, Data) {
    let open = super::super::tests::batch();
    let mut head = transition(None, &open, Vec::new()).unwrap();
    let super::super::State::Batch(state) = &mut head.next else {
        panic!("batch fixture");
    };
    let secondary = member_two();
    state
        .definition
        .designs
        .insert(secondary.case.subject.clone(), revision("design", "second"));
    state.definition.members.push(secondary.clone());
    let number = row
        .binding
        .operation
        .trim_start_matches("m43_b")
        .parse::<u8>()
        .unwrap();
    let first = state.definition.members[0].clone();
    let attempt = Attempt {
        intent: revision("intent", "original merge"),
        reservation: revision("E391", "native reservation"),
        lookup: reference("lookup", "native original"),
        attempt: reference("attempt", "native attempt"),
    };
    let receipt = |candidate: &Member| MergeReceipt {
        original: original("E201", &candidate.case.subject.issued_id),
        candidate: candidate.clone(),
        target: "refs/heads/main".into(),
        base: "2".repeat(40),
        commit: "3".repeat(40),
        attempt: Some(attempt.clone()),
    };
    let combined = Verification {
        request: reference("build", "exact combined request"),
        pin: state.definition.membership.clone(),
        scope: state.definition.scope().unwrap(),
        commands: state.definition.verification.clone(),
        verdict: TestOutcome::Live,
    };
    let mut review = ReviewEvidence {
        subject: ReviewSubject {
            reference: revision("review", "protected review"),
            membership: state.definition.membership.clone(),
            anchor: first.case.subject.clone(),
            ordered: state.definition.members.clone(),
        },
        anchor_head: first.head.clone(),
        assessment: original("E191", "review assessment"),
        coverage: QualifiedMap::default(),
        findings: QualifiedMap::default(),
        corrected: QualifiedMap::default(),
    };
    for item in &state.definition.members {
        review
            .coverage
            .insert(item.case.subject.clone(), item.head.clone());
    }
    let condition = reference("owner_hold", "exact input");
    let hold = original("E218", "original hold");
    let phase_for_resume = match number {
        45 | 50 | 67 => "Planned",
        46 | 51 | 68 => "Speccing",
        47 | 52 | 69 => "Coding",
        48 | 53 | 70 => "InReview",
        49 | 54 | 71 | 80 => "Landing",
        _ => "Testing",
    };
    if row.from == "Held" || number == 80 {
        state.held = Some(HoldState {
            phase: phase_for_resume.into(),
            original: hold.clone(),
            condition: condition.clone(),
            release: matches!(number, 67..=74 | 77)
                .then(|| original("E030", "recorded hold release")),
        });
    }
    let data = match number {
        1 | 3 => Input::DesignMissing(first.case.subject.clone()),
        2 | 4 => Input::Dispatch {
            membership: state.definition.membership.clone(),
            approved: state.definition.designs.clone(),
        },
        5..=9 => {
            let mut altered = state.definition.clone();
            altered.membership.revision = "2".into();
            altered.members.pop();
            altered.designs.remove(&secondary.case.subject);
            Input::Amend(altered)
        }
        10 => Input::Test(combined),
        11 => Input::MemberTest(first.case.subject.clone()),
        12..=14 | 78 | 79 => {
            let verdict = match number {
                12 => TestOutcome::Passed,
                13 | 78 => TestOutcome::Failed,
                _ => TestOutcome::NoVerdict,
            };
            let result = Verification {
                verdict,
                ..combined.clone()
            };
            state.test = Some(if number >= 78 {
                result.clone()
            } else {
                combined
            });
            Input::Test(result)
        }
        15 | 19 | 27 | 28 => {
            if number == 28 {
                state
                    .merged
                    .insert(secondary.case.subject.clone(), receipt(&secondary));
            }
            Input::HeadChanged {
                old: first.clone(),
                head: "c".repeat(40),
                correction_delta: false,
                no_dispatch: (number == 27)
                    .then(|| original("merge_not_dispatched", "original absence")),
            }
        }
        16 | 18 | 20 | 21 => {
            if number == 16 {
                state.test = Some(Verification {
                    verdict: TestOutcome::Passed,
                    ..combined
                });
            }
            if number == 18 || number == 20 {
                let finding = reference("finding", "original open finding");
                review.findings.insert(finding.clone(), first.clone());
                if number == 20 {
                    state.review = Some(review.clone());
                    review
                        .corrected
                        .insert(finding, original("E195", "accepted correction"));
                }
            }
            Input::Review(Box::new(review))
        }
        17 => Input::MissingPass,
        22 => {
            state.review = Some(review.clone());
            Input::BeginLanding {
                review: Box::new(review),
                admission: original("E198", "original admission"),
            }
        }
        23 | 24 => {
            let mut final_delivery = QualifiedMap::default();
            if number == 24 {
                state
                    .merged
                    .insert(secondary.case.subject.clone(), receipt(&secondary));
                for member in &state.definition.members {
                    final_delivery.insert(
                        member.case.subject.clone(),
                        original("E202", &member.case.subject.issued_id),
                    );
                }
            }
            Input::Merge {
                receipt: Box::new(receipt(&first)),
                delivery: original("E202", &first.case.subject.issued_id),
                final_delivery,
            }
        }
        25 | 55..=60 => {
            let proof = row_cases::occurrence(row);
            state.terminal = Some(proof.clone());
            Input::Terminal {
                disposition: if number == 25 { "landed" } else { "cancelled" }.into(),
                proof,
            }
        }
        26 => Input::Refusal {
            current: first.clone(),
            original: original("E200", "qualified refusal"),
        },
        29 => Input::GroupReturned {
            retained: BTreeSet::new(),
        },
        30 => {
            state
                .merged
                .insert(first.case.subject.clone(), receipt(&first));
            Input::GroupReturned {
                retained: [first.case.subject].into(),
            }
        }
        31..=44 => Input::Hold {
            condition,
            pending_merge: (number >= 43).then_some(attempt),
        },
        45..=54 | 61..=77 => {
            let mut heads = state.definition.members.clone();
            if number >= 75 {
                heads[0].head = "d".repeat(40);
            }
            let readback = match number {
                61 | 62 | 72 => Some(combined.clone()),
                63 | 64 | 73 => Some(Verification {
                    verdict: TestOutcome::Passed,
                    ..combined.clone()
                }),
                65 | 66 | 74 => Some(Verification {
                    verdict: TestOutcome::Failed,
                    ..combined.clone()
                }),
                _ => None,
            };
            state.test = Some(combined);
            Input::Resume {
                hold,
                condition,
                heads,
                readback,
            }
        }
        80 => Input::ResolveHold {
            original: hold,
            settlement: original("E009", "original final custody"),
        },
        81..=86 => {
            let mut inventory = QualifiedMap::default();
            for member in &state.definition.members {
                inventory.insert(
                    member.case.subject.clone(),
                    original("merge_not_dispatched", &member.case.subject.issued_id),
                );
            }
            Input::Cancel { inventory }
        }
        _ => panic!("missing batch fixture {}", row.binding.id),
    };
    (head, Data::Batch(Box::new(data)))
}
