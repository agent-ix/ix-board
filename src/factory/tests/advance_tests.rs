// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::factory::advance::run_with;
use crate::factory::cli::{AdvanceArgs, FactoryPacks};
use crate::factory::event::{ForecastIssued, ForecastVoided};
use crate::factory::model::ForecastId;
use crate::factory::view::{FactoryView, Section, derive};
use crate::plan::rules::PackDirs;
use crate::program_registry;
use crate::program_review::ProgramScope;
use crate::program_store::MemoryStore;

fn case(dir: &Path, expected: &str) {
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::write(dir.join("cases/example.json"),json!({
        "format":"flow-case/1","case":"sample-transition","title":"one checked transition",
        "source":"fixture","facts":{"merged":false,"review_recorded":false,"findings_resolved":false},
        "expect":{"MergeNeedsReview":expected}
    }).to_string()).unwrap();
}

fn fixture(enabled: bool) -> (tempfile::TempDir, AdvanceArgs, MemoryStore) {
    let dir = tempfile::tempdir().unwrap();
    let change = dir.path().join("change");
    pack(
        &change,
        "ALT",
        &["Aster", "Birch", "Cedar"],
        &[
            ("Aster", "Birch", "observe", None),
            ("Birch", "Cedar", "retire", None),
        ],
        &json!({
            "observe":{"on":["repo.pull_opened"]},
            "retire":{"on":["repo.pushed"],"cancels":true}
        }),
        &json!([]),
    );
    case(&change, "success");
    let mut scope = ProgramScope::new("p");
    scope.factory.advance = enabled;
    scope.plan = plan();
    scope.plan.landing_groups.clear();
    scope.plan.batches.clear();
    scope.plan.changes.truncate(1);
    scope.plan.changes[0].status.lifecycle = "ALT".into();
    scope.plan.changes[0].status.state = "Aster".into();
    let mut store = MemoryStore::default();
    program_registry::create(&mut store, &scope, "test").unwrap();
    let args = AdvanceArgs {
        program: "p".to_owned(),
        owner_step: None,
        subject: None,
        packs: PackDirs {
            change_pack: Some(change),
            batch_pack: None,
            landing_pack: None,
            fsl: "unused".into(),
        },
        more: FactoryPacks::default(),
    };
    (dir, args, store)
}

fn log(store: &mut MemoryStore) -> Vec<Event> {
    FactoryLog::new(store, &ProgramId::new("p").unwrap())
        .read()
        .unwrap()
}

fn append(store: &mut MemoryStore, events: Vec<Event>) {
    FactoryLog::new(store, &ProgramId::new("p").unwrap())
        .append(
            events.into_iter().map(|event| event.fact).collect(),
            secs(20),
        )
        .unwrap();
}

fn facts() -> Vec<Event> {
    vec![
        event(
            "issued",
            1,
            Subject::Forecast(ForecastId::new("f1").unwrap()),
            Payload::FactoryForecastIssued(ForecastIssued {
                items: vec![ItemId::new("T-1").unwrap()],
            }),
        ),
        opened("a", 2, 1, "T-1", "a"),
        pushed("b", 3, 1, "b"),
    ]
}

#[test]
#[trace("FR-088-AC-12", "FR-089-AC-7")]
fn advance_refuses_off_failed_cases_and_invalid_or_missing_lifecycles_before_writing() {
    let (_disabled, args, mut store) = fixture(false);
    append(&mut store, facts());
    assert_eq!(run_with(&mut store, &args, &Guards).unwrap_err().exit, 2);
    assert_eq!(log(&mut store).len(), 3);
    let (dir, mut args, mut store) = fixture(true);
    append(&mut store, facts());
    let change = dir.path().join("change");
    case(&change, "violation");
    let error = run_with(&mut store, &args, &Guards).unwrap_err();
    assert_eq!(error.exit, 2);
    assert!(
        error.error.message.contains("sample-transition"),
        "{error:?}"
    );
    case(&change, "success");
    let file = change.join("lifecycle.json");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("lifecycle/1", "lifecycle/999")).unwrap();
    assert_eq!(run_with(&mut store, &args, &Guards).unwrap_err().exit, 3);
    args.packs.change_pack = None;
    assert_eq!(run_with(&mut store, &args, &Guards).unwrap_err().exit, 3);
    assert_eq!(
        program_registry::fetch(&mut store, "p").unwrap().revision(),
        1
    );
    assert_eq!(log(&mut store).len(), 3);
}

#[test]
#[trace(
    "FR-088-AC-12",
    "FR-088-AC-18",
    "FR-088-AC-21",
    "FR-089-AC-6",
    "FR-089-AC-7"
)]
fn advance_records_the_fold_once_through_the_plan_and_uses_the_shared_contracts() {
    let (_dir, args, mut store) = fixture(true);
    append(&mut store, facts());
    let changed = run_with(&mut store, &args, &Guards).unwrap().unwrap();
    assert_eq!(changed.events.len(), 2);
    assert_eq!(changed.events[0].source.as_deref(), Some("repo:a"));
    assert_eq!(changed.events[1].source.as_deref(), Some("repo:b"));
    let definition = program_registry::fetch(&mut store, "p").unwrap();
    let plan = &definition.scope().plan;
    let status = plan.status("T-1").unwrap();
    assert_eq!(status.state, "Cedar");
    assert!(status.ended);
    assert!(status.lane.is_none());
    let events = log(&mut store);
    assert_eq!(events.len(), 8);
    let moved = events
        .iter()
        .filter_map(|event| match &event.payload {
            Payload::PlanMoved(moved) => Some(moved),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(moved.len(), 2);
    for (entry, moved) in changed.events.iter().zip(moved) {
        assert_eq!(moved.origin, Origin::Advance);
        assert_eq!(moved.revision, changed.revision);
        assert_eq!(entry.operation.as_ref(), Some(&moved.operation));
        assert_eq!(entry.from.as_ref(), Some(&moved.from));
        assert_eq!(entry.to.as_ref(), Some(&moved.to));
    }
    assert!(
        matches!(events.last().map(|event| &event.payload),Some(Payload::FactoryForecastVoided(ForecastVoided{item})) if item.as_str()=="T-1")
    );
    let rules = crate::factory::cli::rules_of(&args.packs, &args.more, true).unwrap();
    let input = Replay {
        rules: &rules,
        plan,
        program: "p",
        plan_revision: changed.revision,
        runner: &Guards,
    };
    let report = replay(&input, &events, Cut::default());
    assert_eq!(report.moves.len(), 2);
    assert_eq!(
        ReplayReport::parse(&serde_json::to_string(&report).unwrap()).unwrap(),
        report
    );
    let view = derive(&input, &events, Cut::default(), &[Section::Timeline]);
    assert_eq!(
        FactoryView::parse(&serde_json::to_string(&view).unwrap()).unwrap(),
        view
    );
    assert!(run_with(&mut store, &args, &Guards).unwrap().is_none());
    assert_eq!(log(&mut store), events);
    assert_eq!(
        program_registry::fetch(&mut store, "p").unwrap().revision(),
        changed.revision
    );
}

#[test]
#[trace("FR-088-AC-12", "FR-088-AC-18", "FR-091-AC-10")]
fn advance_off_still_voids_on_fold_cancellation_and_never_reacts_to_advance() {
    let (dir, args, mut store) = fixture(false);
    append(&mut store, facts());
    let mut rules = crate::factory::cli::rules_of(&args.packs, &args.more, true).unwrap();
    let forecasts = pack(
        &dir.path().join("forecast"),
        "T-FORECAST",
        &["Open", "Settled", "Retracted"],
        &[
            ("Open", "Settled", "settle", None),
            ("Open", "Retracted", "retract", None),
        ],
        &json!({"settle":{"on":["plan.moved","repo.pushed"]},"retract":{"on":["factory.forecast_voided"]}}),
        &json!([]),
    );
    rules = rules.with(FoldKind::Forecast, forecasts);
    let program = program_registry::fetch(&mut store, "p").unwrap();
    let input = Replay {
        rules: &rules,
        plan: &program.scope().plan,
        program: "p",
        plan_revision: 1,
        runner: &Guards,
    };
    let mut events = log(&mut store);
    let mut echo = plan_move("plan:p:1:0", 1, "T-1", "retire", "Birch", "Cedar");
    if let Payload::PlanMoved(moved) = &mut echo.fact.payload {
        moved.origin = Origin::Advance;
        moved.r#final = true;
    }
    echo.fact.event_time = Some(secs(2));
    events.push(echo);
    let report = replay(&input, &events, Cut::default());
    assert_eq!(state(&report, FoldKind::Forecast, "f1"), "Retracted");
    let step = report
        .moves
        .iter()
        .find(|step| step.item.kind == FoldKind::Forecast)
        .unwrap();
    assert_eq!(step.event, events[2].id);
    assert_eq!(log(&mut store).len(), 3);
}

#[test]
#[trace("FR-088-AC-12", "FR-088-AC-18")]
fn advance_refuses_a_late_event_that_replaces_the_trigger_of_a_recorded_move() {
    let (_dir, args, mut store) = fixture(true);
    append(&mut store, facts());
    let first = run_with(&mut store, &args, &Guards).unwrap().unwrap();
    assert_eq!(first.events[0].source.as_deref(), Some("repo:a"));

    // The new fact has the identical operation, source state and destination, but a
    // different event id. It sorts before the fact named in the plan's evidence.
    append(&mut store, vec![opened("earlier", 1, 1, "T-1", "a")]);
    let before = log(&mut store);
    let failure = run_with(&mut store, &args, &Guards).unwrap_err();
    assert_eq!(failure.exit, 2);
    assert!(failure.error.message.contains(before[3].id.as_str()));
    let stored = program_registry::fetch(&mut store, "p").unwrap();
    assert_eq!(stored.revision(), first.revision);
    assert!(stored.scope().plan.history.is_empty());
    assert_eq!(log(&mut store), before);
}

mod race {
    use super::*;
    use crate::factory::stream::{Answer, Candidate, EventBatch};
    use crate::program_store::{Listing, ProgramRecord, ProgramStore, StoreError};

    #[derive(Clone, Copy, Debug)]
    enum Winner {
        Ingest,
        ProgramEdit,
    }

    /// Return the actual replay snapshot, then let another relay client win before write-back.
    struct Contended {
        relay: MemoryStore,
        winner: Option<Winner>,
    }

    impl ProgramStore for Contended {
        fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
            let snapshot = self.relay.event_lines(program)?;
            match self.winner.take() {
                Some(Winner::Ingest) => {
                    append(&mut self.relay, vec![pushed("concurrent", 4, 1, "c")])
                }
                Some(Winner::ProgramEdit) => {
                    program_registry::edit(&mut self.relay, program, "planner", |scope| {
                        scope.factory.advance = false;
                        Ok(())
                    })
                    .unwrap();
                }
                None => {}
            }
            Ok(snapshot)
        }

        fn put_flow_round(
            &mut self,
            program: &str,
            number: u64,
            at: &str,
            body: &str,
        ) -> Result<(), StoreError> {
            self.relay.put_flow_round(program, number, at, body)
        }

        fn get_flow_round(
            &mut self,
            program: &str,
            number: u64,
            at: &str,
        ) -> Result<Option<String>, StoreError> {
            self.relay.get_flow_round(program, number, at)
        }

        fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
            self.relay.get(name)
        }
        fn list(&mut self) -> Result<Listing, StoreError> {
            self.relay.list()
        }
        fn put(
            &mut self,
            name: &str,
            expected: Option<u64>,
            body: &Value,
            by: &str,
        ) -> Result<ProgramRecord, StoreError> {
            self.relay.put(name, expected, body, by)
        }
        fn put_with_events(
            &mut self,
            name: &str,
            expected: Option<u64>,
            body: &Value,
            by: &str,
            events: &EventBatch,
        ) -> Result<ProgramRecord, StoreError> {
            self.relay.put_with_events(name, expected, body, by, events)
        }
        fn append_events(
            &mut self,
            name: &str,
            events: &[Candidate],
            read_len: Option<usize>,
        ) -> Result<Vec<Answer>, StoreError> {
            self.relay.append_events(name, events, read_len)
        }
        fn delete(&mut self, name: &str, revision: u64) -> Result<bool, StoreError> {
            self.relay.delete(name, revision)
        }
        fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
            self.relay.delete_undecodable(name)
        }
    }

    #[test]
    #[trace("FR-088-AC-12", "FR-088-AC-20", "FR-075-AC-13")]
    fn advance_discards_pending_moves_when_ingest_or_a_program_edit_wins_during_replay() {
        for winner in [Winner::Ingest, Winner::ProgramEdit] {
            let (_dir, args, mut relay) = fixture(true);
            append(&mut relay, facts());
            let before = program_registry::fetch(&mut relay, "p").unwrap();
            let mut expected = log(&mut relay);
            let mut store = Contended {
                relay,
                winner: Some(winner),
            };
            let error = run_with(&mut store, &args, &Guards).unwrap_err();
            assert_eq!(error.exit, 2, "{winner:?}: {}", error.error.message);
            let after = program_registry::fetch(&mut store.relay, "p").unwrap();
            assert_eq!(after.scope().plan, before.scope().plan);
            match winner {
                Winner::Ingest => {
                    assert_eq!(after.revision(), before.revision());
                    assert!(after.scope().factory.advance);
                    let mut extra = pushed("concurrent", 4, 1, "c");
                    extra.observed_time = secs(20);
                    expected.push(extra);
                }
                Winner::ProgramEdit => {
                    assert_eq!(after.revision(), before.revision() + 1);
                    assert!(!after.scope().factory.advance);
                }
            }
            assert_eq!(log(&mut store.relay), expected);
        }
    }
}

#[test]
#[trace("FR-088-AC-12", "FR-088-AC-18")]
fn isolated_advance_replay_rejects_changed_facts_under_a_reused_identity() {
    use crate::factory::advance::replay::verify_identities;
    let mut events = facts();
    let mut repeated = events[1].clone();
    events.push(repeated.clone());
    assert!(verify_identities(&events).is_ok());
    repeated.fact.payload = events[2].fact.payload.clone();
    events.push(repeated);
    assert!(verify_identities(&events).is_err());
    let fixture = world();
    let input = Replay {
        rules: &fixture.rules,
        plan: &fixture.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    assert!(crate::factory::cli::replay_checked(&input, &events, Cut::default()).is_err());
}
