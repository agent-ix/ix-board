// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases::{self, RowCase},
    tests::{original, reference, revision},
};

#[test]
#[trace("FR-1690-AC-1", "FR-1690-AC-2", "FR-1690-AC-3")]
fn each_merge_binding_observes_original_custody() {
    let (_, scope) = crate::plan::authority::coordination::assignment::tests::issued_fixture();
    let attempt = Attempt {
        intent: revision("intent", "qualified decision"),
        reservation: revision("E391", "first allocation"),
        lookup: reference("lookup", "original readback"),
        attempt: reference("attempt", "immutable allocation"),
    };
    let ([open, check, authorized, _, _], _) = protected_fixture(&scope, &attempt);
    let Data::Merge(authorization) = authorized.data else {
        panic!("missing accepted authorization fixture");
    };
    let Input::Authorize(authorization) = *authorization else {
        panic!("missing accepted authorization");
    };
    assert!(matches!(check.data, Data::Merge(_)));
    row_cases::run(Machine::Merge, |row| {
        let cut = authorization.cut.clone();
        let result = found(&open, &Input::Freeze(cut.candidate.clone())).unwrap();
        let super::super::State::Merge(mut state) = result.next else {
            panic!("missing M47 candidate");
        };
        let data = scenario(row, &mut state, authorization.clone(), &attempt);
        (
            Record {
                input: open.clone(),
                next: super::super::State::Merge(state),
                phase: row.from.clone(),
                row: "admit".into(),
                evidence: Vec::new(),
                effects: Vec::new(),
                pend: None,
            },
            Data::Merge(Box::new(data)),
        )
    });
}

fn scenario(row: &RowCase, state: &mut State, mut auth: Authorization, attempt: &Attempt) -> Input {
    let operation: u16 = row
        .binding
        .operation
        .strip_prefix("m47_t")
        .unwrap()
        .parse()
        .unwrap();
    let group = (130..=134).contains(&operation);
    if group {
        state.candidate.group = Some(GroupPin {
            membership: revision("group", "immutable tested membership"),
            position: 0,
            tree: "f".repeat(40),
            expected_base: "1".repeat(40),
        });
        auth.cut.candidate = state.candidate.clone();
    }
    let held_early_attempt = matches!(operation, 73 | 78 | 83 | 88 | 157);
    state.cut = Some(auth.cut.clone());
    state.authorization = matches!(
        row.from.as_str(),
        "Authorized" | "Reserved" | "Requested" | "CommitUnknown"
    )
    .then_some(auth.clone());
    state.attempt = (held_early_attempt
        || matches!(
            row.from.as_str(),
            "Reserved" | "Requested" | "CommitUnknown"
        ))
    .then_some(attempt.clone());
    state.dispatch = matches!(row.from.as_str(), "Requested" | "CommitUnknown")
        .then(|| original("E005", "original provider dispatch"));
    let unused = || match &state.attempt {
        Some(attempt) => Custody::FinalUnused {
            attempt: attempt.clone(),
            proof: original("E009", "exact unused allocation"),
        },
        None => Custody::NoAdmission(original("merge_not_dispatched", "no allocation admitted")),
    };
    let active = || Custody::Active(attempt.clone());
    let receipt = |attempt| MergeReceipt {
        original: original("E201", "original recorded merge"),
        candidate: state.candidate.member.clone(),
        target: state.candidate.target.clone(),
        base: "1".repeat(40),
        commit: "c".repeat(40),
        attempt,
    };
    let finality = || original("E009", "qualified final original effect");
    let moved = |head, base, current, custody| Input::RefMoved {
        head,
        base,
        current,
        custody,
    };
    match operation {
        1 | 5 | 61 | 63..=67 => Input::Check(auth.cut),
        2 => Input::Authorize(auth),
        3 | 4 => {
            let mut cut = auth.cut;
            cut.sources.get_mut(&Guard::Tests).unwrap().disposition = if operation == 3 {
                GuardDisposition::Refused
            } else {
                GuardDisposition::Unknown
            };
            Input::Hold {
                cut,
                duty: revision("duty", "qualified original guard remedy"),
            }
        }
        13 => Input::Reserve {
            attempt: attempt.clone(),
            observed_at: 10,
        },
        16 => Input::Admit {
            attempt: attempt.clone(),
            cut: auth.cut,
            observed_at: 10,
        },
        17 => {
            let mut changed = state.candidate.clone();
            changed.member.head = "7".repeat(40);
            Input::PinMismatch(changed)
        }
        18 => Input::Dispatched(attempt.clone()),
        20 | 24 | 160 => Input::Merged(receipt(Some(attempt.clone()))),
        21 | 25 | 150 | 151 | 164 => Input::Recovered {
            attempt: attempt.clone(),
            receipt: Some(receipt(Some(attempt.clone()))),
            finality: None,
        },
        26 | 152 | 165 => Input::Recovered {
            attempt: attempt.clone(),
            receipt: None,
            finality: Some(finality()),
        },
        27 | 153 | 166 => Input::Recovered {
            attempt: attempt.clone(),
            receipt: None,
            finality: None,
        },
        22 | 103 | 104 | 154 | 161 => Input::Uncertain(attempt.clone()),
        28 | 29 | 73 | 78 | 83 | 88 | 93 => moved("2".repeat(40), None, None, active()),
        30..=34 => moved("2".repeat(40), None, None, unused()),
        70 | 71 | 75 | 76 | 80 | 81 | 85 | 86 | 90 | 91 | 95 | 96 => {
            Input::Withdraw { custody: unused() }
        }
        72 | 77 | 82 | 87 | 92 => moved(
            state.candidate.member.head.clone(),
            Some("2".repeat(40)),
            Some(auth.cut),
            unused(),
        ),
        74 | 79 | 84 | 89 | 94 => {
            let mut no_competitor = original("no_competing_merge", "outside original intent");
            if operation == 94 {
                no_competitor.bytes = serde_json::to_vec(attempt).unwrap();
            }
            Input::Outside {
                receipt: receipt(None),
                no_competitor,
            }
        }
        97 | 100 | 162 => Input::Refused {
            attempt: attempt.clone(),
            finality: Some(finality()),
        },
        98 | 101 | 163 => Input::Refused {
            attempt: attempt.clone(),
            finality: None,
        },
        99 | 102 => Input::Withdraw { custody: active() },
        105..=108 => Input::Fence {
            custody: if matches!(operation, 105 | 107) {
                unused()
            } else {
                active()
            },
            observed_at: 12,
            source: Some(original(
                if operation <= 106 { "E149" } else { "E162" },
                "original Runtime fence",
            )),
        },
        130..=134 => moved(
            state.candidate.member.head.clone(),
            Some("2".repeat(40)),
            None,
            unused(),
        ),
        155..=158 => Input::Lapse {
            observed_at: auth.clock.expires,
            clock: auth.clock,
            custody: if matches!(operation, 155 | 156) {
                unused()
            } else {
                active()
            },
        },
        _ => panic!("missing M47 fixture for {}", row.binding.operation),
    }
}
