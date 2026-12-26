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
    assert_eq!(events.len(), 6);
    for (entry, event) in changed.events.iter().zip(&events[3..5]) {
        let typed = Event::parse(&event.line().unwrap()).unwrap();
        let Payload::PlanMoved(moved) = &typed.payload else {
            panic!("expected plan move")
        };
        assert_eq!(moved.origin, Origin::Advance);
        assert_eq!(moved.revision, changed.revision);
        assert_eq!(entry.operation.as_ref(), Some(&moved.operation));
        assert_eq!(entry.from.as_ref(), Some(&moved.from));
        assert_eq!(entry.to.as_ref(), Some(&moved.to));
    }
    assert!(
        matches!(&events[5].payload,Payload::FactoryForecastVoided(ForecastVoided{item}) if item.as_str()=="T-1")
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
