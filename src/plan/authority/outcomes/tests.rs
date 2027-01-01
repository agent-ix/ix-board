// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exercise the real owner compare, original identity and restart sequence.

use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    machine::forecast::{ClockInstant, Issue, PopulationItem, Prediction},
};
use ix_trace_rs::trace;

use super::*;
use crate::{plan::authority::coordination, program_registry, program_store::ProgramStore};

pub(super) fn reference(kind: &str, issuer: &str, id: &str) -> SubjectRevision {
    SubjectRevision {
        subject: QualifiedRef {
            kind: kind.into(),
            issuer: issuer.into(),
            issued_id: id.into(),
        },
        revision: "1".into(),
    }
}

#[test]
#[trace("FR-1696-AC-4", "FR-1698-AC-4")]
fn recovers_each_owner_and_journal_commit_under_the_same_original() {
    let (mut store, p) = coordination::enrolled();
    let subject = reference("forecast", "M63", "forecast-1");
    let clock = ClockInstant {
        domain: reference("clock", "Clock", "main").subject,
        milliseconds: 10_000,
    };
    let command = Command {
        program: p.name().into(),
        subject: subject.subject.clone(),
        expected_revision: 0,
        common_revision: model::COMMON_REVISION.into(),
        actor: "actor_1".into(),
        original: OriginalEvidence {
            source: reference("E257", "forecast-source", "issue-1"),
            bytes: b"original E257".to_vec(),
        },
        data: Data::Forecast(Box::new(forecast::Event::Issue(Box::new(Issue {
            profile: reference("profile", "Declaration", "Profile"),
            population: reference("population", "Declaration", "Population"),
            kind: reference("forecast-kind", "Declaration", "operation").subject,
            plan: None,
            baseline: reference("baseline", "Journal", "Baseline"),
            horizon: clock,
            items: vec![PopulationItem {
                member: reference("member", "Declaration", "Member").subject,
                case: reference("case", "Case", "Case"),
                kind: reference("kind", "Declaration", "Kind"),
                prediction: Prediction::Range {
                    earliest_ms: 5,
                    latest_ms: 8,
                },
            }],
        })))),
    };
    let operation = journal::key("M63", &command.original).unwrap();
    let first = {
        let mut journal = journal::Journal::recover(&mut store, &p).unwrap();
        driver::apply(&mut journal, &operation, command.clone())
    };
    assert_eq!(first, Err(Hold::Unverified("Planner")));
    coordination::ingress::witness(&mut store, p.name(), &["Planner", "Declaration"], &command);
    for owner in ["Planner", "Declaration"] {
        coordination::ingress::attest_fixture(
            &mut store,
            owner,
            &serde_json::json!({
                "record": reference("owner-proof", owner, "answer").subject,
                "original": command.original.source.subject,
                "subject": subject.subject,
            }),
        );
    }
    let expected = [
        "prepared",
        "appended",
        "committed",
        "checkpointed",
        "cursor",
        "cursor",
    ];
    for (index, stage) in expected.iter().enumerate() {
        let p = program_registry::fetch(&mut store, &command.program).unwrap();
        store.lose_owner_reply = matches!(index, 1 | 2);
        let mut journal = journal::Journal::recover(&mut store, &p).unwrap();
        driver::apply(&mut journal, &operation, command.clone()).unwrap();
        let status = driver::status(&journal.rows, Machine::Forecast, "forecast-1").unwrap();
        let answer: serde_json::Value = serde_json::from_str(&status).unwrap();
        let recorded = &answer["stage"];
        assert!(
            recorded.as_str() == Some(*stage) || recorded.get(*stage).is_some(),
            "{answer}"
        );
        assert_eq!(answer["revision"].as_u64(), Some(u64::from(index >= 2)));
    }
    let count = store.event_lines(&command.program).unwrap().len();
    let mut substituted = command.clone();
    substituted.original.bytes.push(0);
    let p = program_registry::fetch(&mut store, &command.program).unwrap();
    let mut journal = journal::Journal::recover(&mut store, &p).unwrap();
    assert_eq!(
        driver::apply(&mut journal, &operation, substituted),
        Err(Hold::Conflict)
    );
    assert_eq!(store.event_lines(&command.program).unwrap().len(), count);
}
