// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exercise the real owner compare, original identity and restart sequence.

use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    machine::forecast::{ClockInstant, Issue, PopulationItem, Prediction},
};
use ix_trace_rs::trace;

use super::*;
use crate::{
    plan::authority::coordination,
    program_registry,
    program_store::{MemoryStore, ProgramStore},
};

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

fn scope(cmd: &Command, store: &mut MemoryStore, extra_clock: Option<&serde_json::Value>) {
    let ports = evidence::ports(cmd);
    coordination::ingress::witness(store, &cmd.program, ports, cmd);
    for owner in ports {
        coordination::ingress::attest_fixture(
            store,
            owner,
            &serde_json::json!({
                "record": reference("owner-proof", owner, "enrolled").subject,
                "original": cmd.original.source.subject,
                "subject": cmd.subject,
                "overdue": if *owner == "Clock" { extra_clock } else { None },
            }),
        );
    }
}

fn duty_command(
    program: &str,
    subject: &QualifiedRef,
    revision: u64,
    actor: &str,
    id: &str,
    event: obligation::Event,
) -> Command {
    let data = Data::Obligation(Box::new(event));
    Command {
        program: program.into(),
        subject: subject.clone(),
        expected_revision: revision,
        common_revision: model::COMMON_REVISION.into(),
        actor: actor.into(),
        original: OriginalEvidence {
            source: reference(data.event(), "fixture-source", id),
            bytes: id.as_bytes().to_vec(),
        },
        data,
    }
}

fn transact(store: &mut MemoryStore, cmd: &Command) -> Result<serde_json::Value, Hold> {
    let p = program_registry::fetch(store, &cmd.program).unwrap();
    let mut journal = journal::Journal::recover(store, &p)?;
    driver::apply(&mut journal, cmd.clone())?;
    let answer = driver::status(&journal.rows, cmd.data.machine(), &cmd.subject.issued_id)?;
    Ok(serde_json::from_str(&answer).unwrap())
}

#[test]
#[trace("FR-1700-AC-1", "FR-1700-AC-2", "FR-1700-AC-5")]
fn recurring_owner_checks_the_original_occurrence_and_retains_the_deadline_on_lapse() {
    use obligation::{Declaration, Event, Missed, Period, Timing};
    let (mut store, p) = coordination::enrolled();
    let clock = |milliseconds| ClockInstant {
        domain: reference("clock", "Scheduler", "runtime").subject,
        milliseconds,
    };
    let definition = one_shot_cases::request().definition;
    let declaration = Declaration {
        original: reference("E243", "M57", "weekly"),
        definition,
        timing: Timing::Interval { milliseconds: 10 },
        missed: Missed::Lapse,
        enabled: true,
    };
    let period = Period {
        identity: reference("period", "M57", "first"),
        job: reference("scheduled_job", "M57", "weekly"),
        start: clock(10),
        deadline: clock(20),
        clock: reference("deadline", "Scheduler", "first"),
        feature_check: None,
    };
    let first = driver::recurring_subject(&declaration, &period).unwrap();
    let events = [
        (
            "actor_1",
            "declare",
            Event::Declare {
                declaration: Box::new(declaration.clone()),
                period: period.clone(),
            },
            "Scheduled",
        ),
        (
            "actor_3",
            "due",
            Event::Due {
                period: period.clone(),
                at: clock(10),
            },
            "Due",
        ),
    ];
    let mut due_original = None;
    for (revision, (actor, id, event, phase)) in events.into_iter().enumerate() {
        let cmd = duty_command(p.name(), &first, revision as u64, actor, id, event);
        scope(&cmd, &mut store, None);
        assert_eq!(transact(&mut store, &cmd).unwrap()["phase"], phase);
        if id == "due" {
            due_original = Some(cmd.original.source);
        }
    }
    let miss = reference("miss", "M68", "first");
    let expiry = duty_command(
        p.name(),
        &first,
        2,
        "actor_3",
        "overdue",
        Event::Overdue {
            period: period.clone(),
            at: clock(20),
            miss: miss.clone(),
        },
    );
    scope(&expiry, &mut store, None);
    assert_eq!(
        transact(&mut store, &expiry),
        Err(Hold::Unverified(
            "original Scheduler E248 projection and due fence"
        ))
    );
    let scheduler = serde_json::json!({ "original": expiry.original, "period": period, "occurred": clock(20),
        "due_original": due_original.unwrap(), "missing_receipt": reference("artifact", "Declaration", "original").subject });
    scope(&expiry, &mut store, Some(&scheduler));
    assert_eq!(transact(&mut store, &expiry).unwrap()["phase"], "Overdue");
    let mut successor = period.clone();
    successor.identity = reference("period", "M57", "next");
    successor.start = clock(20);
    successor.deadline = clock(30);
    successor.clock = reference("deadline", "Scheduler", "next");
    let next = driver::recurring_subject(&declaration, &successor).unwrap();
    let lapse = duty_command(
        p.name(),
        &first,
        3,
        "actor_4",
        "lapse",
        Event::Lapse {
            successor: successor.clone(),
            terminal: reference("E495", "M68", "lapse"),
        },
    );
    scope(&lapse, &mut store, None);
    assert_eq!(
        transact(&mut store, &lapse),
        Err(Hold::Unverified("original newer M68 successor instance"))
    );
    for (revision, (actor, id, event)) in [
        (
            "actor_1",
            "next-declare",
            Event::Declare {
                declaration: Box::new(declaration.clone()),
                period: successor.clone(),
            },
        ),
        (
            "actor_3",
            "next-due",
            Event::Due {
                period: successor,
                at: clock(20),
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let cmd = duty_command(p.name(), &next, revision as u64, actor, id, event);
        scope(&cmd, &mut store, None);
        transact(&mut store, &cmd).unwrap();
    }
    scope(&lapse, &mut store, None);
    let closed = transact(&mut store, &lapse).unwrap();
    assert_eq!(closed["phase"], "Closed");
    assert_eq!(closed["row"], "M68_T22_E495_actor_4_36");
    assert!(closed["effects"][0].get("reuse_successor").is_some());
    assert_eq!(transact(&mut store, &lapse).unwrap(), closed);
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
    let first = {
        let mut journal = journal::Journal::recover(&mut store, &p).unwrap();
        driver::apply(&mut journal, command.clone())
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
        driver::apply(&mut journal, command.clone()).unwrap();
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
        driver::apply(&mut journal, substituted),
        Err(Hold::Conflict)
    );
    assert_eq!(store.event_lines(&command.program).unwrap().len(), count);
}
