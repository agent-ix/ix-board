// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases,
    tests::{member_two, original, reference, revision},
};

#[test]
#[trace("FR-1691-AC-1", "FR-1691-AC-2", "FR-1691-AC-3", "FR-1691-AC-4")]
fn each_closure_binding() {
    row_cases::run(Machine::Closure, fixture);
}

fn fixture(row: &row_cases::RowCase) -> (Record, Data) {
    let open = opening_fixture();
    let mut head = transition(None, &open, Vec::new()).unwrap();
    let super::super::State::Closure(state) = &mut head.next else {
        panic!("closure fixture");
    };
    let (first, first_part) = state.parts.iter().next().unwrap();
    let first = first.clone();
    let first_part = first_part.clone();
    let good = state.proofs.get(&first).unwrap().clone();
    let member = member_two();
    let second = member.pull.clone();
    state.parts.insert(
        second.clone(),
        Part {
            member,
            ..first_part
        },
    );
    state.proofs = QualifiedMap::default();
    let missing = PartProof::Missing(original("unmerged", "second part"));
    let exception = PartProof::Exception {
        approval: original("approved_exception", "second part"),
        part: second.clone(),
        ticket: state.ticket.issue.clone(),
    };
    let clock = merge::Clock {
        instance: revision("clock", "closing"),
        owner: reference("closure_clock", "board"),
        armed_at: 1,
        expires: 40,
    };
    let attempt = |id| Attempt {
        intent: revision("intent", id),
        reservation: revision("E391", id),
        lookup: reference("lookup", id),
        attempt: reference("attempt", id),
    };
    let old = attempt("original");
    let delivered = original("M48-EvaluateDelivery", "proof of both parts");
    let authorize = CloseAuthorization {
        attempt: old.clone(),
        revision: revision("tracker_revision", "open"),
        authority: original("E203", "case owner"),
        delivery: delivered.clone(),
        deadline: clock.clone(),
    };
    let authorize = CloseAuthorization {
        revision: SubjectRevision {
            subject: state.ticket.issue.clone(),
            revision: "open".to_owned(),
        },
        ..authorize
    };
    let closed = CloseReceipt {
        original: if row.binding.event.ends_with("/E205") {
            row_cases::occurrence(row)
        } else {
            original("E205", "original close")
        },
        ticket: state.ticket.clone(),
        tracker_revision: SubjectRevision {
            subject: state.ticket.issue.clone(),
            revision: "completed".into(),
        },
        attempt: Some(old.clone()),
    };
    let early = CloseReceipt {
        attempt: None,
        ..closed.clone()
    };
    let no_effect = original("E009", "original unused attempt");
    if matches!(
        row.from.as_str(),
        "Delivered"
            | "CloseAuthorized"
            | "CloseRequested"
            | "CloseUnconfirmed"
            | "ReconciliationRequired"
    ) {
        state.delivered = Some(delivered.clone());
    }
    if matches!(
        row.from.as_str(),
        "CloseAuthorized" | "CloseRequested" | "CloseUnconfirmed" | "ReconciliationRequired"
    ) {
        state.authorization = Some(authorize.clone());
    }
    let evaluate = |proofs| Input::Evaluate {
        proofs,
        arm: Some(clock.clone()),
    };
    let data = match row.binding.operation.as_str() {
        "m48_t03" | "m48_t09_merge" | "m48_t23_latermerge" => {
            if row.binding.operation == "m48_t23_latermerge" {
                state.premature = Some(early.clone());
            }
            let PartProof::Merge {
                mut receipt,
                ancestry,
            } = good
            else {
                panic!("merged proof");
            };
            receipt.original = row_cases::occurrence(row);
            Input::ObservePart {
                part: first,
                proof: PartProof::Merge { receipt, ancestry },
            }
        }
        "m48_t04" => Input::Superseded(row_cases::occurrence(row)),
        "m48_t05" => Input::Cancelled(original("E048", "original unused cancellation")),
        "m48_t06" | "m48_t10" | "m48_t23_provedelivery" => {
            state.delivered = None;
            if row.binding.operation == "m48_t23_provedelivery" {
                state.premature = Some(early);
            }
            evaluate([(first, good), (second, exception)].into())
        }
        "m48_t07" => evaluate([(first, good), (second, missing)].into()),
        "m48_t08" => evaluate(QualifiedMap::default()),
        "m48_t09_evidence" => evaluate([(first, good)].into()),
        "m48_t11" => Input::PrematureRequest(first),
        "m48_t12" => Input::Authorize(authorize.clone()),
        "m48_t13" => Input::RemainingDuty(revision("duty", "still open")),
        "m48_t14" => Input::Request {
            authorization: authorize.clone(),
            observed_at: 12,
        },
        "m48_t14_dispatch" => Input::Dispatched(old.clone()),
        "m48_t15" | "m48_t18_linear" => Input::ProviderClosed(closed.clone()),
        "m48_t16" | "m48_t27" => Input::Uncertain {
            attempt: old.clone(),
            arm: Some(clock.clone()),
        },
        "m48_t17" => Input::NoEffect {
            attempt: old.clone(),
            original: no_effect.clone(),
        },
        "m48_t18_reconcile" | "m48_t22" => Input::Recovered {
            attempt: old.clone(),
            closed: Some(Box::new(closed)),
            final_no_effect: None,
        },
        "m48_t19" => Input::Recovered {
            attempt: old.clone(),
            closed: None,
            final_no_effect: Some(no_effect.clone()),
        },
        "m48_t20" => Input::Recovered {
            attempt: old.clone(),
            closed: None,
            final_no_effect: None,
        },
        "m48_t21" => {
            state.final_no_effect = Some(no_effect.clone());
            Input::Authorize(CloseAuthorization {
                attempt: attempt("new"),
                ..authorize.clone()
            })
        }
        "m48_t23_1" | "m48_t23_2" | "m48_t23_3" | "m48_t23_4" | "m48_t23_5" => {
            Input::EarlyClosed(early.clone())
        }
        "m48_t24" => {
            state.premature = Some(early.clone());
            Input::Reopened {
                prior: early,
                revision: authorize.revision.clone(),
            }
        }
        "m48_t25" => {
            state.premature = Some(early.clone());
            Input::AcceptEarly(early)
        }
        "m48_t26" => Input::Rebind {
            attempt: old,
            original: no_effect,
        },
        "m48_t28" => Input::Deadline {
            clock: clock.clone(),
            observed_at: clock.expires,
            unused: Some(no_effect),
        },
        "m48_t31_clock_1" | "m48_t31_clock_2" | "m48_t31_clock_3" | "m48_t31_clock_4" => {
            state.clock = Some(clock.clone());
            Input::Deadline {
                clock: clock.clone(),
                observed_at: clock.expires,
                unused: None,
            }
        }
        operation => panic!("missing M48 fixture {operation}"),
    };
    (head, Data::Closure(Box::new(data)))
}
