// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

mod report;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::time::Duration;

use clap::{CommandFactory, Parser};
use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::check::CheckReport;
use super::evaluate::{Subject, evaluate, name_state};
use super::fsl::{Evaluator, Job, Verdict, bounded, distinct, evaluation, snapshot, witness_text};
use super::log;
use super::observe::{Escalation, Evidence, PullRequestRead, Read, cancelled_tickets, observe};
use super::pack::{FactValue, Pack, StatePattern, load_cases};
use super::replay::replay;
use super::{
    Command, FlowCode, FlowError, PackArgs, PackDir, SnapshotArgs, Unavailable,
    audit_snapshot_result, snapshot_input_classes, sources,
};
use crate::fleet::github::{ChangePullRequest, PullRequestReads, fixture};
use crate::fleet::pr_identity::tests::ticket;
use crate::review::ready::declared;
use crate::review::record::{self, Records};
use crate::review::tests::{recorded, recorded_clean_after_findings, recorded_review};
use crate::{
    Clock, Error, Issue, IssueId, ReadService, WorkflowStateType, WorkspaceSnapshot,
    WorkspaceSource,
};

/// Unix seconds of 2026-01-01T00:00:00Z.
const DAY: i64 = 1_767_225_600;

#[test]
#[trace("FR-073-AC-5")]
fn snapshot_command_records_source_error_and_returns_the_same_error() {
    let sink = tempfile::NamedTempFile::new().unwrap();
    let error = FlowError::new(FlowCode::Log, "factory log could not be parsed");
    let returned = audit_snapshot_result(
        Some("AIDLC"),
        "traces",
        Err(error.clone()),
        |program, source, error| {
            let record = log::snapshot_failure_judgement(program, source, error, DAY * 1000);
            std::fs::write(sink.path(), format!("{record}\n")).unwrap();
        },
    );
    assert_eq!(returned, Err(error));
    let record: Value =
        serde_json::from_str(std::fs::read_to_string(sink.path()).unwrap().trim()).unwrap();
    assert_eq!(record["input_provenance"]["program"], "AIDLC");
    assert_eq!(record["input_provenance"]["destination_verified"], true);
    assert_eq!(record["input_provenance"]["input_verified"], false);
    assert_eq!(record["answer"], "cannot_decide");
}

#[test]
#[trace("FR-073-AC-5")]
fn audited_snapshot_rejections_name_the_input_classes() {
    let args = |metrics: usize, traces: usize| SnapshotArgs {
        metrics: (0..metrics)
            .map(|index| format!("m{index}").into())
            .collect(),
        traces: (0..traces)
            .map(|index| format!("t{index}").into())
            .collect(),
        audit_program: Some("AIDLC".into()),
        pack: PackArgs {
            dir: PackDir::default(),
            fsl: "fsl".into(),
        },
    };
    assert_eq!(snapshot_input_classes(&args(1, 0)), "metrics");
    assert_eq!(snapshot_input_classes(&args(0, 1)), "traces");
    assert_eq!(snapshot_input_classes(&args(1, 1)), "metrics_and_traces");
}

fn example_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flow-pack")
}

fn example() -> Pack {
    Pack::load(&example_dir()).unwrap()
}

/// The `fsl` binary to test with, or `None` after saying that the test is skipped.
fn fsl(test: &str) -> Option<Evaluator> {
    let path = std::env::var_os("IX_BOARD_FSL").unwrap_or_else(|| "fsl".into());
    match Evaluator::open(Path::new(&path)) {
        Ok(evaluator) => Some(evaluator),
        Err(error) => {
            eprintln!("SKIPPED {test}: {error}");
            None
        }
    }
}

/// A copy of the example pack with `file` rewritten by `edit`.
fn edited(file: &str, edit: impl Fn(&str) -> String) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("cases")).unwrap();
    for name in [
        "pack.json",
        "limits.json",
        "model.fsl",
        "rules.fsl",
        "cases/late.json",
    ] {
        let mut text = std::fs::read_to_string(example_dir().join(name)).unwrap();
        if name == file {
            let changed = edit(&text);
            assert_ne!(changed, text, "the edit of {name} changed nothing");
            text = changed;
        }
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[test]
#[trace("FR-071-AC-1")]
fn the_pack_and_the_binary_are_named_by_the_caller() {
    let unnamed = PackArgs {
        dir: PackDir::default(),
        fsl: "fsl".into(),
    };
    let error = unnamed.open().unwrap_err();
    assert_eq!(error.code, FlowCode::Pack);
    assert!(error.message.contains("IX_BOARD_FLOW_PACK"), "{error}");

    let Command::Check(args) = Cli::parse_from([
        "flow",
        "check",
        "--program",
        "P",
        "--pack",
        "/p",
        "--fsl",
        "/f",
    ])
    .command
    else {
        panic!("not a check");
    };
    assert_eq!(args.pack.dir.pack, Some("/p".into()));
    assert_eq!(args.pack.fsl, Path::new("/f"));
    assert_eq!(args.merged_within, 24 * 3600);

    for command in Cli::command().get_subcommands() {
        // The trace extractor reads a check-in log and the declared obligations: it names no
        // pack and runs no evaluator.
        if command.get_name() == "extract-traces" {
            continue;
        }
        // The reports read the change pack through `--change-pack`, for its lifecycle, and run no
        // evaluator.
        if ["ticket-report", "batch-report", "round"].contains(&command.get_name()) {
            continue;
        }
        for (argument, variable) in [("pack", "IX_BOARD_FLOW_PACK"), ("fsl", "IX_BOARD_FSL")] {
            // A report reads a log and runs no evaluator.
            if command.get_name() == "report" && argument == "fsl" {
                continue;
            }
            let found = command
                .get_arguments()
                .find(|found| found.get_id() == argument)
                .and_then(clap::Arg::get_env);
            assert_eq!(found, Some(variable.as_ref()), "{}", command.get_name());
        }
    }
}

#[test]
#[trace("FR-071-AC-1")]
fn a_missing_or_malformed_pack_or_binary_is_an_error_that_names_it() {
    let error = Pack::load(Path::new("/nonexistent/pack")).unwrap_err();
    assert_eq!(error.code, FlowCode::Pack);
    assert_eq!(error.code.exit(), 3);
    assert!(error.message.contains("/nonexistent/pack"), "{error}");

    let error = Evaluator::open(Path::new("/nonexistent/fsl")).unwrap_err();
    assert_eq!(error.code.exit(), 3);
    assert!(error.message.contains("/nonexistent/fsl"), "{error}");

    for (file, from, to, expected) in [
        (
            "pack.json",
            "flow-rule-pack/2",
            "flow-rule-pack/1",
            "format",
        ),
        (
            "pack.json",
            "\"domain\"",
            "\"extra\": 1, \"domain\"",
            "extra",
        ),
        (
            "pack.json",
            "\"limit\": \"scan\"",
            "\"limit\": \"x\"",
            "limit x",
        ),
        ("pack.json", "\"rules.fsl\"", "\"gone.fsl\"", "gone.fsl"),
        (
            "pack.json",
            "\"process\"",
            "\"lifecycle_file\": \"gone.json\", \"process\"",
            "gone.json",
        ),
        (
            "pack.json",
            "\"WeightWithinBound\"",
            "\"SealedBeforeSent\"",
            "twice",
        ),
        ("limits.json", "600", "\"600\"", "limits.json"),
        (
            "pack.json",
            "\"methods\"",
            "\"about_methods\": 1, \"methods\"",
            "about_methods",
        ),
        (
            "pack.json",
            "\"code-review\", \"gap-analysis\"",
            "",
            "lists no method",
        ),
        (
            "pack.json",
            "\"gap-analysis\"",
            "\"code-review\"",
            "code-review twice",
        ),
        ("pack.json", "\"gap-analysis\"", "\"  \"", "blank"),
        ("pack.json", "\"gap-analysis\"", "7", "pack.json"),
    ] {
        let dir = edited(file, |text| text.replace(from, to));
        let error = Pack::load(dir.path()).unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
}

#[test]
#[trace("FR-071-AC-4")]
fn a_malformed_case_is_an_error_and_not_a_result() {
    for (from, to, expected) in [
        ("flow-case/1", "flow-case/2", "format"),
        ("\"closed\": false", "\"colour\": false", "colour"),
        ("\"closed\": false", "\"closed\": 1", "closed"),
        ("\"2026-01-01T00:00:00Z\"", "\"yesterday\"", "last_push_at"),
        ("\"SealedBeforeSent\"", "\"Other\"", "no rule Other"),
        ("\"success\"", "\"maybe\"", "maybe"),
    ] {
        let dir = edited("cases/late.json", |text| text.replace(from, to));
        let error = load_cases(&Pack::load(dir.path()).unwrap()).unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
    let dir = edited("limits.json", |text| format!("{text}\n"));
    std::fs::remove_file(dir.path().join("cases/late.json")).unwrap();
    let error = load_cases(&Pack::load(dir.path()).unwrap()).unwrap_err();
    assert!(error.message.contains("holds no case"), "{error}");
}

fn facts(entries: &[(&str, FactValue)]) -> BTreeMap<String, FactValue> {
    entries
        .iter()
        .map(|(name, value)| ((*name).to_owned(), *value))
        .collect()
}

#[test]
#[trace("FR-071-AC-2")]
fn a_snapshot_holds_the_observed_facts_of_the_rule_and_its_limit() {
    let pack = example();
    let facts = facts(&[
        ("merged", FactValue::Boolean(false)),
        ("observed_at", FactValue::Time(Some(DAY))),
        ("last_push_at", FactValue::Time(None)),
        ("parcel_weight", FactValue::Integer(3)),
    ]);
    let job = |index: usize| Job {
        rule: &pack.rules[index],
        facts: &facts,
    };

    // A missing fact has no member; a fact the rule does not read is not given.
    let sealed = snapshot(&pack, job(0));
    assert_eq!(sealed["model"]["identity"], "example/parcel");
    assert_eq!(sealed["populations"].as_array().unwrap().len(), 1);
    let object = &sealed["populations"][0]["objects"][0];
    assert_eq!(object["type"], "ix://example/parcel/SealedBeforeSentFacts");
    assert_eq!(object["fields"], json!({ "merged": { "boolean": false } }));

    let scanned = snapshot(&pack, job(1));
    assert_eq!(
        scanned["populations"][0],
        json!({
            "population": "ix://example/parcel/bounds",
            "complete": true,
            "objects": [{
                "key": "scan",
                "type": "ix://example/parcel/Bound",
                "fields": { "most": { "integer": "600" } },
            }],
        })
    );
    assert_eq!(
        scanned["populations"][1]["objects"][0]["fields"],
        json!({
            "merged": { "boolean": false },
            "observed_at": { "integer": DAY.to_string() },
            "last_push_at": { "integer": "0" },
            "limits": { "reference": { "population": "ix://example/parcel/bounds", "key": "scan" } },
        })
    );

    let weight = snapshot(&pack, job(2));
    assert_eq!(
        weight["populations"][1]["objects"][0]["fields"]["parcel_weight"],
        json!({ "integer": "3" })
    );
}

#[test]
#[trace("FR-071-AC-8")]
fn jobs_that_ask_the_same_share_one_run_and_each_gets_its_own_answer() {
    let pack = example();
    let weighing = |weight: i64, merged: bool| {
        facts(&[
            ("parcel_weight", FactValue::Integer(weight)),
            ("merged", FactValue::Boolean(merged)),
        ])
    };
    let (heavy, light) = (weighing(25, true), weighing(5, true));
    // The weight rule does not read `merged`, so this asks it what `heavy` does.
    let heavy_open = weighing(25, false);
    let job = |rule: usize, facts| Job {
        rule: &pack.rules[rule],
        facts,
    };
    let jobs = [
        job(2, &heavy),
        job(2, &light),
        job(0, &heavy),
        job(2, &heavy_open),
        job(0, &heavy_open),
        job(2, &light),
    ];
    let (asked, runs) = distinct(&pack, &jobs);
    assert_eq!(runs, [0, 1, 2, 0, 3, 1]);
    assert_eq!(
        asked
            .iter()
            .map(|job| job.rule.clause.as_str())
            .collect::<Vec<_>>(),
        [2, 2, 0, 0].map(|rule: usize| pack.rules[rule].clause.as_str())
    );

    let Some(evaluator) = fsl("shared runs") else {
        return;
    };
    let answers = evaluator.run_all(&pack, &jobs).unwrap();
    let weighed = [0, 1, 3, 5].map(|index: usize| answers[index].verdict);
    assert_eq!(
        weighed,
        [
            Verdict::Broken,
            Verdict::Holds,
            Verdict::Broken,
            Verdict::Holds
        ]
    );
}

fn outcome(category: &str, item: &Value) -> Vec<u8> {
    let mut item = item.clone();
    item["clause"] = json!("R");
    json!({ "category": category, "items": [item], "diagnostics": [] })
        .to_string()
        .into_bytes()
}

#[test]
#[trace("FR-071-AC-3")]
fn each_exit_maps_to_one_verdict() {
    let operands = json!([{ "decimal": "700" }, { "decimal": "600" }]);
    let witness = json!({ "witness": { "operands": operands } });
    let missing = json!({
        "cause": { "code": "refused", "kind": "missing-member", "locus": { "member": "closed" } }
    });

    let holds = evaluation("R", Some(0), &outcome("success", &witness)).unwrap();
    assert_eq!((holds.verdict, holds.witness.len()), (Verdict::Holds, 0));

    let broken = evaluation("R", Some(10), &outcome("violation", &witness)).unwrap();
    assert_eq!(broken.verdict, Verdict::Broken);
    assert_eq!(broken.witness, *operands.as_array().unwrap());
    assert_eq!(witness_text(&broken.witness), "700 against 600");

    for exit in [20, 22] {
        let untold = evaluation("R", Some(exit), &outcome("refusal", &missing)).unwrap();
        assert_eq!(untold.verdict, Verdict::CannotTell);
        assert_eq!(untold.cause.unwrap().member.as_deref(), Some("closed"));
    }
}

#[test]
#[trace("FR-071-AC-3")]
fn an_exit_without_an_agreeing_outcome_is_an_error() {
    let item = json!({});
    for (exit, output) in [
        (Some(0), outcome("violation", &item)),
        (Some(0), outcome("refusal", &item)),
        (Some(10), outcome("success", &item)),
        (Some(20), outcome("success", &item)),
        (Some(1), outcome("success", &item)),
        (None, outcome("success", &item)),
        (Some(0), b"not json".to_vec()),
    ] {
        assert!(evaluation("R", exit, &output).is_err(), "{exit:?}");
    }
    // A request FSL could not read also exits 20, but has no result.
    let rejected = json!({
        "category": "refusal",
        "items": [],
        "diagnostics": [{ "code": "invalid-request", "message": "no such file" }],
    });
    let error = evaluation("R", Some(20), rejected.to_string().as_bytes()).unwrap_err();
    assert!(error.contains("invalid-request"), "{error}");
    let error = evaluation("Other", Some(0), &outcome("success", &item)).unwrap_err();
    assert!(error.contains("another clause"), "{error}");
}

#[test]
#[trace("FR-071-AC-8")]
fn concurrent_answers_come_back_in_order() {
    let answers = bounded(50, |index| {
        std::thread::sleep(Duration::from_micros((50 - index as u64) * 20));
        index
    });
    assert_eq!(answers, (0..50).collect::<Vec<_>>());
}

#[test]
#[trace("FR-071-AC-3", "FR-071-AC-4")]
fn the_example_cases_replay_as_expected_and_a_wrong_expectation_is_a_mismatch() {
    let Some(evaluator) = fsl("example pack replay") else {
        return;
    };
    let report = replay(&example(), &evaluator).unwrap();
    assert_eq!(
        (report.cases, report.matched, report.mismatched),
        (3, 8, 0),
        "{}",
        report.render_text()
    );
    let scanned = report
        .results
        .iter()
        .find(|result| result.case == "late" && result.rule == "ScannedWithinBound")
        .unwrap();
    assert_eq!(witness_text(&scanned.actual.witness), "700 against 600");

    let dir = edited("cases/late.json", |text| {
        text.replace("\"success\"", "\"violation\"")
    });
    let report = replay(&Pack::load(dir.path()).unwrap(), &evaluator).unwrap();
    assert_eq!((report.matched, report.mismatched), (2, 1));
    assert!(
        report
            .render_text()
            .contains("MISMATCH SealedBeforeSent: expected broken, got holds")
    );
}

/// Declared packs may be kept in a private repository, so they are replayed from the checkouts
/// `IX_BOARD_FLOW_PACKS` names, separated like `PATH`, and are not copied here.
#[test]
#[trace("FR-071-AC-4", "FR-071-AC-10")]
fn declared_packs_replay_as_expected() {
    let Some(dirs) = std::env::var_os("IX_BOARD_FLOW_PACKS") else {
        eprintln!("SKIPPED declared pack replay: IX_BOARD_FLOW_PACKS names no pack");
        return;
    };
    let Some(evaluator) = fsl("declared pack replay") else {
        return;
    };
    for dir in std::env::split_paths(&dirs) {
        let report = replay(&Pack::load(&dir).unwrap(), &evaluator).unwrap();
        assert_eq!(report.mismatched, 0, "{}", report.render_text());
        eprintln!("{}: {} results matched", dir.display(), report.matched);
    }
}

/// A source that is not the pull-request one: made-up facts under names only the pack knows.
#[test]
#[trace("FR-071-AC-7", "FR-071-AC-10")]
fn any_source_can_have_a_pack_evaluated_on_its_facts() {
    let Some(evaluator) = fsl("evaluation of supplied facts") else {
        return;
    };
    let mut heavy = Subject {
        subject: "parcel-1".into(),
        ..Subject::default()
    };
    heavy.observe("parcel_weight", FactValue::Integer(25), "scale", DAY);
    // Supplied, but not with the type the pack declares.
    heavy.observe("merged", FactValue::Integer(1), "scale", DAY);
    heavy.leave_out("closed", "the seal camera is off");
    let result = evaluate(&example(), &evaluator, vec![heavy]).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].subject, "parcel-1");
    assert_eq!(witness_text(&result.findings[0].witness), "25 against 20");
    assert_eq!(
        result.cannot_tell[0]
            .missing
            .iter()
            .map(|missing| (missing.fact.as_str(), missing.reason.as_str()))
            .collect::<Vec<_>>(),
        [
            ("closed", "the seal camera is off"),
            (
                "merged",
                "the source supplies it with another type than the pack declares"
            ),
        ]
    );
}

fn pull_request(number: u64) -> ChangePullRequest {
    ChangePullRequest {
        repository: "example-org/example-repo".into(),
        number,
        url: format!("https://github.com/example-org/example-repo/pull/{number}"),
        title: "PROG-1: a change".into(),
        body: String::new(),
        head_ref: "dev/x".into(),
        head: "a".repeat(40),
        head_repository: Some("example-org/example-repo".into()),
        draft: false,
        conflicting: Some(false),
        created_at: DAY,
        merged_at: None,
        draft_change: None,
        updated_at: DAY,
    }
}

fn source<T>(value: T) -> Read<T> {
    Read {
        at: DAY + 900,
        value: Ok(value),
    }
}

fn evidence(pr: ChangePullRequest, issues: Vec<Issue>) -> Evidence {
    Evidence {
        checked_at: DAY + 1000,
        pull_requests: vec![PullRequestRead {
            at: DAY + 800,
            pr,
            last_push: source(DAY + 60),
        }],
        snapshot: Ok(WorkspaceSnapshot {
            projects: Vec::new(),
            issues,
            fetched_at: DAY + 700,
        }),
        cancel_times: source(BTreeMap::new()),
        reviews: source(BTreeMap::new()),
        lanes: source(BTreeMap::new()),
        escalations: source(Vec::new()),
    }
}

fn one(evidence: &Evidence) -> Subject {
    one_requiring(evidence, &[])
}

/// The one change of `evidence` when the pack requires `methods`.
fn one_requiring(evidence: &Evidence, methods: &[&str]) -> Subject {
    let mut pack = example();
    pack.required_reviews = methods.iter().map(|method| (*method).to_owned()).collect();
    let mut changes = observe(evidence, &declared(&pack));
    assert_eq!(changes.len(), 1);
    changes.remove(0)
}

fn yes(change: &Subject, fact: &str) -> Option<bool> {
    match change.facts.get(fact)?.value {
        FactValue::Boolean(value) => Some(value),
        other => panic!("{fact} is {other:?}"),
    }
}

/// The time of a fact relative to [`DAY`]; `None` when it has not happened.
fn time(change: &Subject, fact: &str) -> Option<i64> {
    match change.facts[fact].value {
        FactValue::Time(value) => value.map(|at| at - DAY),
        other => panic!("{fact} is {other:?}"),
    }
}

fn reviews(fixed_at: Option<char>) -> Read<BTreeMap<String, Records>> {
    source(BTreeMap::from([(
        "native-1".to_owned(),
        record::read(&recorded_review(fixed_at)),
    )]))
}

#[test]
#[trace("FR-071-AC-5")]
fn github_facts_carry_their_value_source_and_read_time() {
    let mut pr = pull_request(42);
    pr.draft_change = Some((true, DAY + 30));
    let change = one(&evidence(pr.clone(), vec![ticket("PROG-1", &[])]));
    assert_eq!(change.subject, "example-org/example-repo#42");
    assert_eq!(change.tickets, ["PROG-1"]);
    assert_eq!(yes(&change, "has_pull_request"), Some(true));
    assert_eq!(yes(&change, "merged"), Some(false));
    assert_eq!(yes(&change, "conflicting"), Some(false));
    assert_eq!(time(&change, "merged_at"), None);
    assert_eq!(time(&change, "last_push_at"), Some(60));
    // The push came after it was marked ready.
    assert_eq!(time(&change, "review_requested_at"), Some(60));
    let push = &change.facts["last_push_at"];
    assert_eq!(push.source, "GitHub activity record");
    assert_eq!(push.read_at, "2026-01-01T00:15:00Z");

    pr.draft_change = Some((true, DAY + 90));
    let change = one(&evidence(pr.clone(), Vec::new()));
    assert_eq!(time(&change, "review_requested_at"), Some(90));

    pr.draft = true;
    pr.draft_change = Some((false, DAY + 95));
    let change = one(&evidence(pr.clone(), vec![ticket("PROG-1", &[])]));
    assert_eq!(time(&change, "review_requested_at"), None);
    assert_eq!(time(&change, "draft_at"), Some(95));

    pr.draft = false;
    pr.conflicting = None;
    pr.merged_at = Some(DAY + 100);
    let change = one(&evidence(pr, Vec::new()));
    assert_eq!(yes(&change, "conflicting"), Some(false));
    assert_eq!(time(&change, "merged_at"), Some(100));
    assert_eq!(time(&change, "draft_at"), None);
}

#[test]
#[trace("FR-071-AC-5")]
fn ticket_facts_come_from_the_tickets_of_the_change() {
    let mut own = ticket("PROG-1", &[]);
    own.blocked_by = vec![IssueId("PROG-2".into())];
    let mut blocker = ticket("PROG-2", &[]);
    let mut open = evidence(pull_request(42), vec![own.clone(), blocker.clone()]);
    open.lanes = source(BTreeMap::from([("lane-a".into(), vec!["PROG-1".into()])]));
    open.escalations = source(vec![escalation("PROG-1", false)]);
    let change = one(&open);
    assert_eq!(yes(&change, "closed"), Some(false));
    assert_eq!(yes(&change, "assigned"), Some(true));
    assert_eq!(yes(&change, "blocked"), Some(true));
    assert!(change.facts["blocked"].source.contains("PROG-2"));
    assert_eq!(yes(&change, "escalated"), Some(true));

    // A finished blocker does not block.
    blocker.state_type = WorkflowStateType::Completed;
    let change = one(&evidence(pull_request(42), vec![own.clone(), blocker]));
    assert_eq!(yes(&change, "blocked"), Some(false));
    assert_eq!(yes(&change, "escalated"), Some(false));
    assert!(change.missing.contains_key("assigned"));

    // One that was not read is neither open nor done, unless another is known to be open.
    own.blocked_by.push(IssueId("archived".into()));
    let change = one(&evidence(pull_request(42), vec![own.clone()]));
    for fact in ["blocked", "wait_ended_at"] {
        assert!(change.missing[fact].contains("was not read"), "{fact}");
    }
    let change = one(&evidence(
        pull_request(42),
        vec![own.clone(), ticket("PROG-2", &[])],
    ));
    assert_eq!(yes(&change, "blocked"), Some(true));

    // A finished ticket waits on nothing.
    own.state_type = WorkflowStateType::Completed;
    let change = one(&evidence(pull_request(42), vec![own]));
    assert_eq!(yes(&change, "blocked"), Some(false));
}

fn escalation(ticket: &str, resolved: bool) -> Escalation {
    Escalation {
        id: "e1".into(),
        ticket: ticket.into(),
        filed_at: DAY + 200,
        resolved,
    }
}

#[test]
#[trace("FR-071-AC-5")]
fn a_cancelled_ticket_is_cancelled_and_not_closed() {
    use WorkflowStateType::{Canceled, Completed, Duplicate, Started};
    for (states, closed, cancelled) in [
        (vec![Started], false, false),
        (vec![Canceled], false, true),
        (vec![Duplicate, Canceled], false, true),
        (vec![Completed], true, false),
        (vec![Completed, Canceled], true, false),
        (vec![Completed, Started], false, false),
        (vec![Canceled, Started], false, false),
    ] {
        let mut pr = pull_request(42);
        pr.title = "[block/parcels] move them".into();
        let issues = states
            .iter()
            .zip(["PROG-1", "PROG-2"])
            .map(|(state, id)| {
                let mut issue = ticket(id, &["block/parcels"]);
                issue.state_type = *state;
                if *state == Completed {
                    issue.completed_at = Some("2026-01-01T00:03:20Z".into());
                }
                issue
            })
            .collect::<Vec<_>>();
        let mut read = evidence(pr, issues);
        // The first was canceled at 210, the second at 220.
        let needed = cancelled_tickets(&read.pull_requests, read.snapshot.as_ref().unwrap());
        let ids = read.snapshot.as_ref().unwrap().issues.iter();
        let times = ids
            .zip([210, 220])
            .filter(|(issue, _)| needed.contains(&issue.id.0))
            .map(|(issue, at)| (issue.id.0.clone(), DAY + at))
            .collect::<BTreeMap<_, _>>();
        read.cancel_times = source(times);
        let change = one(&read);
        assert_eq!(change.tickets.len(), states.len());
        let last = if states.len() == 1 { 210 } else { 220 };
        assert_eq!(
            time(&change, "cancelled_at"),
            cancelled.then_some(last),
            "{states:?}"
        );
        if cancelled {
            read.cancel_times = source(BTreeMap::new());
            let change = one(&read);
            assert!(change.missing["cancelled_at"].contains("PROG-1"));
            assert_eq!(yes(&change, "cancelled"), Some(true));
            read.cancel_times.value = Err("linear down".into());
            assert!(one(&read).missing["cancelled_at"].contains("linear down"));
            assert_eq!(sources::unread(&read)[0].source, "Linear cancel times");
        }
        assert_eq!(yes(&change, "closed"), Some(closed), "{states:?}");
        assert_eq!(yes(&change, "cancelled"), Some(cancelled), "{states:?}");
        assert_eq!(
            time(&change, "closed_at"),
            closed.then_some(200),
            "{states:?}"
        );
    }
}

#[test]
#[trace("FR-071-AC-5", "FR-071-AC-7")]
fn the_end_of_a_wait_is_read_or_missing_and_never_assumed() {
    let mut own = ticket("PROG-1", &[]);
    own.blocked_by = vec![IssueId("PROG-2".into())];
    let waited = |edit: &dyn Fn(&mut Issue)| {
        let mut blocker = ticket("PROG-2", &[]);
        edit(&mut blocker);
        one(&evidence(pull_request(42), vec![own.clone(), blocker]))
    };
    // Still waiting: no end yet.
    assert_eq!(time(&waited(&|_| {}), "wait_ended_at"), None);
    let completed = |at: &'static str| {
        waited(&move |blocker| {
            blocker.state_type = WorkflowStateType::Completed;
            blocker.completed_at = Some(at.into());
        })
    };
    assert_eq!(
        time(&completed("2026-01-01T00:05:00Z"), "wait_ended_at"),
        Some(300)
    );
    // It ended before the pull request was opened.
    assert_eq!(
        time(&completed("2025-12-31T00:00:00Z"), "wait_ended_at"),
        None
    );
    // A canceled blocker ends the wait at its cancel time, when that is recorded.
    let mut blocker = ticket("PROG-2", &[]);
    blocker.state_type = WorkflowStateType::Canceled;
    let mut canceled = evidence(pull_request(42), vec![own.clone(), blocker]);
    assert!(one(&canceled).missing["wait_ended_at"].contains("PROG-2"));
    let needed = cancelled_tickets(&canceled.pull_requests, canceled.snapshot.as_ref().unwrap());
    assert_eq!(needed.iter().collect::<Vec<_>>(), ["PROG-2"]);
    canceled.cancel_times = source(BTreeMap::from([("PROG-2".into(), DAY + 300)]));
    assert_eq!(time(&one(&canceled), "wait_ended_at"), Some(300));
    // It was canceled before the pull request was opened.
    canceled.cancel_times = source(BTreeMap::from([("PROG-2".into(), DAY - 1)]));
    assert_eq!(time(&one(&canceled), "wait_ended_at"), None);

    // The relay does not record when an escalation was resolved.
    let mut decided = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    decided.escalations = source(vec![escalation("PROG-1", true)]);
    let change = one(&decided);
    assert_eq!(yes(&change, "escalated"), Some(false));
    assert!(change.missing["wait_ended_at"].contains("e1"));
    decided.escalations = source(vec![escalation("PROG-9", true)]);
    assert_eq!(time(&one(&decided), "wait_ended_at"), None);
}

/// The example pack with states over the facts of a pull request.
fn pull_request_states() -> Pack {
    let mut pack = example();
    let state = |state: &str, when: &[(&str, bool)], entered_from: &[&str]| StatePattern {
        state: state.into(),
        when: when
            .iter()
            .map(|(fact, value)| ((*fact).to_owned(), json!(value)))
            .collect(),
        entered_from: entered_from.iter().map(|name| (*name).to_owned()).collect(),
    };
    pack.states = vec![
        state("Held", &[("blocked", true)], &[]),
        state(
            "Rework",
            &[("review_recorded", true), ("findings_resolved", false)],
            &["findings_recorded_at", "wait_ended_at"],
        ),
        state(
            "Draft",
            &[("draft", true)],
            &["draft_at", "findings_resolved_at", "wait_ended_at"],
        ),
        state(
            "Asked",
            &[],
            &["review_requested_at", "review_passed_at", "wait_ended_at"],
        ),
    ];
    pack
}

#[test]
#[trace("FR-071-AC-13")]
fn the_start_of_a_state_is_the_one_its_entry_names() {
    let pack = pull_request_states();
    let placed = |evidence: &Evidence| {
        let mut change = one(evidence);
        // A value of the source is not used.
        change.observe("in_state_since", FactValue::Time(Some(1)), "source", 1);
        name_state(&pack, &mut change);
        change
    };
    let start = |change: &Subject| {
        (
            change.state.clone().unwrap(),
            time(change, "in_state_since").unwrap(),
        )
    };
    let mut own = ticket("PROG-1", &[]);
    own.blocked_by = vec![IssueId("PROG-2".into())];
    let mut blocker = ticket("PROG-2", &[]);
    blocker.state_type = WorkflowStateType::Completed;
    blocker.completed_at = Some("2025-12-31T00:00:00Z".into());
    let mut read = evidence(pull_request(42), vec![own.clone(), blocker.clone()]);
    assert_eq!(start(&placed(&read)), ("Asked".into(), 60));

    // A draft with open findings is in rework since the findings, not since it was a draft.
    read.pull_requests[0].pr.draft = true;
    read.pull_requests[0].pr.draft_change = Some((false, DAY + 95));
    assert_eq!(start(&placed(&read)), ("Draft".into(), 95));
    read.reviews = reviews(None);
    let change = placed(&read);
    assert_eq!(start(&change), ("Rework".into(), 60));
    assert!(
        change.facts["in_state_since"]
            .source
            .contains("findings_recorded_at")
    );

    // Resolving them starts the draft again.
    let mut resolved = evidence(pull_request(42), vec![own.clone(), blocker.clone()]);
    resolved.pull_requests[0].pr = read.pull_requests[0].pr.clone();
    resolved.pull_requests[0].pr.head = "b".repeat(40);
    resolved.reviews = reviews(Some('b'));
    assert_eq!(start(&placed(&resolved)), ("Draft".into(), 120));

    // A wait that ended later starts the state again.
    blocker.completed_at = Some("2026-01-01T00:05:00Z".into());
    read.snapshot.as_mut().unwrap().issues = vec![own.clone(), blocker.clone()];
    assert_eq!(start(&placed(&read)), ("Rework".into(), 300));
    read.escalations = source(vec![escalation("PROG-1", true)]);
    let change = placed(&read);
    assert_eq!(change.state.as_deref(), Some("Rework"));
    assert!(change.missing["in_state_since"].contains("e1"));
    assert!(!change.facts.contains_key("in_state_since"));

    // A state without a recorded start, and a state that is not known.
    blocker.state_type = WorkflowStateType::Started;
    read.snapshot.as_mut().unwrap().issues = vec![own, blocker];
    let change = placed(&read);
    assert_eq!(change.state.as_deref(), Some("Held"));
    assert_eq!(time(&change, "in_state_since"), None);
    assert!(!change.missing.contains_key("in_state_since"));
    read.snapshot = Err("linear down".into());
    let change = placed(&read);
    assert_eq!(change.state, None);
    assert!(change.missing["in_state_since"].contains("not known"));

    let dir = edited("pack.json", |text| {
        text.replace("\"entered_as\": \"in_state_since\",", "")
    });
    let error = Pack::load(dir.path()).unwrap_err();
    assert!(error.message.contains("without entered_as"), "{error}");
}

/// A tracker that answers with a scripted result and a clock that can be moved.
#[derive(Clone, Default)]
struct Scripted {
    now: Arc<AtomicI64>,
    fails: Arc<AtomicBool>,
}

impl Clock for Scripted {
    fn now_epoch_seconds(&self) -> i64 {
        self.now.load(Ordering::Relaxed)
    }
}

impl WorkspaceSource for Scripted {
    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, Error> {
        if self.fails.load(Ordering::Relaxed) {
            return Err(Error::LinearRateLimited {
                retry_after: Duration::from_secs(600),
            });
        }
        Ok(WorkspaceSnapshot {
            projects: Vec::new(),
            issues: vec![ticket("PROG-1", &[])],
            fetched_at: self.now_epoch_seconds(),
        })
    }
}

#[test]
#[trace("FR-071-AC-7", "FR-071-AC-9")]
fn tickets_from_an_expired_cache_after_a_failed_read_are_not_read() {
    let tracker = Scripted::default();
    tracker.now.store(DAY, Ordering::Relaxed);
    let dir = tempfile::tempdir().unwrap();
    let mut service = ReadService::with_clock(
        tracker.clone(),
        &dir.path().join("cache.sqlite3"),
        tracker.clone(),
    )
    .unwrap();
    assert_eq!(
        sources::current_snapshot(&mut service)
            .unwrap()
            .issues
            .len(),
        1
    );

    // Within its age the cache is a reading, and Linear is not asked.
    tracker.fails.store(true, Ordering::Relaxed);
    assert!(sources::current_snapshot(&mut service).is_ok());

    tracker.now.store(DAY + 86_000, Ordering::Relaxed);
    assert_eq!(service.workspace_snapshot().unwrap().issues.len(), 1);
    let mut stale = evidence(pull_request(42), Vec::new());
    stale.snapshot = sources::current_snapshot(&mut service);
    let reason = stale.snapshot.as_ref().unwrap_err();
    assert!(reason.contains("2026-01-01T00:00:00Z"), "{reason}");
    let change = one(&stale);
    for fact in [
        "closed",
        "closed_at",
        "cancelled",
        "cancelled_at",
        "blocked",
        "wait_ended_at",
        "assigned",
        "escalated",
    ] {
        assert!(change.missing[fact].contains(reason.as_str()), "{fact}");
    }
    let unread = sources::unread(&stale);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].source, "Linear tickets");
    assert_eq!(&unread[0].reason, reason);
}

#[test]
#[trace("FR-071-AC-5")]
fn a_block_pull_request_has_the_tickets_of_its_block() {
    let mut pr = pull_request(42);
    pr.title = "[block/parcels] move them".into();
    let change = one(&evidence(
        pr,
        vec![
            ticket("PROG-3", &["block/parcels"]),
            ticket("PROG-1", &["block/parcels"]),
            ticket("PROG-2", &[]),
        ],
    ));
    assert_eq!(change.tickets, ["PROG-1", "PROG-3"]);
}

#[test]
#[trace("FR-071-AC-6")]
fn review_facts_are_for_the_current_head() {
    let issues = || vec![ticket("PROG-1", &[])];
    let none = one(&evidence(pull_request(42), issues()));
    assert_eq!(yes(&none, "review_recorded"), Some(false));
    assert_eq!(yes(&none, "findings_resolved"), Some(false));
    assert_eq!(none.facts["review_rounds"].value, FactValue::Integer(0));
    assert_eq!(time(&none, "findings_recorded_at"), None);

    let mut open = evidence(pull_request(42), issues());
    open.reviews = reviews(None);
    let change = one(&open);
    assert_eq!(yes(&change, "review_recorded"), Some(true));
    assert_eq!(yes(&change, "findings_resolved"), Some(false));
    assert_eq!(time(&change, "review_passed_at"), None);
    assert_eq!(change.facts["review_rounds"].value, FactValue::Integer(1));
    assert_eq!(time(&change, "findings_recorded_at"), Some(60));
    assert_eq!(time(&change, "findings_resolved_at"), None);

    // A later clean review neither records the open findings again nor resolves them.
    let later = record::read(&recorded_clean_after_findings());
    assert_eq!(later.reviews.len(), 2);
    let mut both = evidence(pull_request(42), issues());
    both.reviews = source(BTreeMap::from([("native-1".to_owned(), later)]));
    let change = one(&both);
    assert_eq!(yes(&change, "findings_resolved"), Some(false));
    assert_eq!(time(&change, "findings_recorded_at"), Some(60));
    assert_eq!(time(&change, "findings_resolved_at"), None);

    // The head moved past the review.
    open.pull_requests[0].pr.head = "b".repeat(40);
    let change = one(&open);
    assert_eq!(yes(&change, "review_recorded"), Some(false));
    assert_eq!(change.facts["review_rounds"].value, FactValue::Integer(1));

    // The fix round covers the new head.
    open.reviews = reviews(Some('b'));
    let change = one(&open);
    assert_eq!(yes(&change, "review_recorded"), Some(true));
    assert_eq!(yes(&change, "findings_resolved"), Some(true));
    assert_eq!(time(&change, "review_passed_at"), Some(120));
    assert_eq!(change.facts["review_rounds"].value, FactValue::Integer(2));
    assert_eq!(time(&change, "findings_recorded_at"), None);
    assert_eq!(time(&change, "findings_resolved_at"), Some(120));

    // Another pull request's record says nothing about this one.
    open.pull_requests[0].pr.number = 43;
    assert_eq!(yes(&one(&open), "review_recorded"), Some(false));
}

/// The change of pull request 42 at `head` with one ticket per list of review comments.
fn reviewed_on(head: char, tickets: Vec<Vec<crate::MarkerComment>>) -> Evidence {
    let mut evidence = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    evidence.pull_requests[0].pr.head = head.to_string().repeat(40);
    evidence.reviews = source(
        tickets
            .iter()
            .enumerate()
            .map(|(at, comments)| (format!("native-{at}"), record::read(comments)))
            .collect(),
    );
    evidence
}

#[test]
#[trace("FR-071-AC-14")]
fn a_review_is_recorded_only_when_every_required_method_has_a_record_for_the_head() {
    let both = ["code-review", "gap-analysis"];
    let detail = |change: &Subject| change.facts["review_recorded"].detail.clone();

    // One of the two methods has no record.
    let half = reviewed_on('a', vec![recorded(&[("code-review", 'a')])]);
    let change = one_requiring(&half, &both);
    assert_eq!(yes(&change, "review_recorded"), Some(false));
    assert_eq!(yes(&change, "findings_resolved"), Some(false));
    assert_eq!(time(&change, "review_passed_at"), None);
    assert_eq!(
        detail(&change).as_deref(),
        Some("no review record for the current head by gap-analysis")
    );
    let change = one_requiring(&half, &both[..1]);
    assert_eq!(yes(&change, "review_recorded"), Some(true));
    assert_eq!(detail(&change), None);
    assert_eq!(yes(&one(&half), "review_recorded"), Some(true));

    // Both have one, on one ticket or on two.
    for tickets in [
        vec![recorded(&[("code-review", 'a'), ("gap-analysis", 'a')])],
        vec![
            recorded(&[("code-review", 'a')]),
            recorded(&[("gap-analysis", 'a')]),
        ],
    ] {
        let change = one_requiring(&reviewed_on('a', tickets), &both);
        assert_eq!(yes(&change, "review_recorded"), Some(true));
        assert_eq!(yes(&change, "findings_resolved"), Some(true));
        assert_eq!(detail(&change), None);
    }

    // The record of one is for an older head.
    let older = reviewed_on(
        'b',
        vec![recorded(&[("code-review", 'a'), ("gap-analysis", 'b')])],
    );
    let change = one_requiring(&older, &both);
    assert_eq!(yes(&change, "review_recorded"), Some(false));
    assert!(detail(&change).unwrap().ends_with("by code-review"));

    // Without any record both are missing.
    let change = one_requiring(&reviewed_on('a', Vec::new()), &both);
    assert_eq!(yes(&change, "review_recorded"), Some(false));
    assert!(
        detail(&change)
            .unwrap()
            .ends_with("by code-review, gap-analysis")
    );
}

#[test]
#[trace("FR-071-AC-14")]
fn a_required_method_that_rests_on_an_unmeasured_final_fix_is_not_told() {
    let lead = |method: &str| {
        let mut comments = recorded(&[(method, 'a'), ("gap-analysis", 'b')]);
        let mut fix = comments[0].clone();
        fix.id = Some("lead".into());
        fix.created_at = Some("2026-01-01T00:05:00Z".into());
        fix.body = format!(
            "<!-- lead-record repo=example-org/example-repo pr=example-repo#42 kind=final-fix from={} head={} fnd=SR-001/FND-001 -->",
            "a".repeat(40),
            "b".repeat(40)
        );
        comments.push(fix);
        one_requiring(&reviewed_on('b', vec![comments]), &["code-review"])
    };
    assert!(lead("code-review").missing["review_recorded"].contains("final fix"));
    // A method without any record is missing whatever the fix holds.
    assert_eq!(yes(&lead("rust-review"), "review_recorded"), Some(false));
}

#[test]
#[trace("FR-071-AC-14")]
fn the_report_names_the_missing_method_with_the_finding() {
    let Some(evaluator) = fsl("missing method report") else {
        return;
    };
    // A pack whose rule reads the review fact under the name the source gives it.
    let dir = edited("pack.json", |text| {
        text.replace(
            "\"merged\": \"boolean\", \"closed\": \"boolean\"",
            "\"merged\": \"boolean\", \"review_recorded\": \"boolean\"",
        )
    });
    for file in ["model.fsl", "rules.fsl"] {
        let path = dir.path().join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(path, text.replace("closed", "review_recorded")).unwrap();
    }
    let pack = Pack::load(dir.path()).unwrap();
    let mut evidence = reviewed_on('a', vec![recorded(&[("code-review", 'a')])]);
    evidence.pull_requests[0].pr.merged_at = Some(DAY + 100);
    let checked = CheckReport {
        format: "flow-check/1",
        program: "P".into(),
        observed_at: super::pack::time_text(evidence.checked_at),
        merged_within_seconds: 86_400,
        repositories: Vec::new(),
        pack: (&pack).into(),
        evaluator: evaluator.clone(),
        assessment: evaluate(&pack, &evaluator, observe(&evidence, &declared(&pack))).unwrap(),
        unavailable: Vec::new(),
    };
    let text = checked.render_text();
    assert!(
        text.contains("review_recorded: no review record for the current head by gap-analysis"),
        "{text}"
    );
}

#[test]
#[trace("FR-071-AC-6")]
fn an_ambiguous_review_record_leaves_the_review_facts_missing() {
    let mut comments = recorded_review(None);
    comments[0].body = comments[0].body.replace("clean:", "cleaned:");
    let mut broken = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    broken.reviews = source(BTreeMap::from([("n".into(), record::read(&comments))]));
    let change = one(&broken);
    for fact in [
        "review_recorded",
        "findings_resolved",
        "review_passed_at",
        "review_rounds",
        "findings_recorded_at",
        "findings_resolved_at",
    ] {
        assert!(change.missing[fact].contains("incomplete"), "{fact}");
    }

    // Coverage that rests on an unmeasured final fix is not claimed either way.
    let mut comments = recorded_review(None);
    let mut fix = comments[0].clone();
    fix.id = Some("lead".into());
    fix.created_at = Some("2026-01-01T00:05:00Z".into());
    fix.body = format!(
        "<!-- lead-record repo=example-org/example-repo pr=example-repo#42 kind=final-fix from={} head={} fnd=SR-001/FND-001,SR-001/FND-002 -->",
        "a".repeat(40),
        "b".repeat(40)
    );
    comments.push(fix);
    let mut unmeasured = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    unmeasured.pull_requests[0].pr.head = "b".repeat(40);
    unmeasured.reviews = source(BTreeMap::from([("n".into(), record::read(&comments))]));
    let change = one(&unmeasured);
    assert!(change.missing["review_recorded"].contains("final fix"));
}

#[test]
#[trace("FR-071-AC-7")]
fn an_unread_source_leaves_its_facts_missing_with_the_reason() {
    let mut pr = pull_request(42);
    pr.conflicting = None;
    let mut unread = evidence(pr, Vec::new());
    unread.pull_requests[0].last_push.value = Err("activity down".into());
    unread.snapshot = Err("linear down".into());
    unread.reviews.value = Err("linear down".into());
    unread.lanes.value = Err("relay down".into());
    unread.escalations.value = Err("relay down".into());
    let change = one(&unread);
    for (fact, reason) in [
        ("conflicting", "not computed"),
        ("last_push_at", "activity down"),
        ("review_requested_at", "activity down"),
        ("closed", "linear down"),
        ("blocked", "linear down"),
        ("review_recorded", "linear down"),
        ("review_rounds", "linear down"),
        ("wait_ended_at", "linear down"),
        ("ticket_ready", "no source"),
    ] {
        let missing = &change.missing[fact];
        assert!(missing.contains(reason), "{fact}: {missing}");
        assert!(!change.facts.contains_key(fact), "{fact}");
    }

    // The relay alone down, and a change without a ticket.
    let mut relay = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    relay.lanes.value = Err("relay down".into());
    relay.escalations.value = Err("relay down".into());
    let change = one(&relay);
    assert!(change.missing["assigned"].contains("relay down"));
    assert!(change.missing["escalated"].contains("relay down"));
    assert_eq!(yes(&change, "blocked"), Some(false));
    let change = one(&evidence(pull_request(42), Vec::new()));
    assert!(change.missing["closed"].contains("no ticket"));
    assert!(change.missing["escalated"].contains("no ticket"));
}

#[test]
#[trace("FR-071-AC-7", "FR-071-AC-8")]
fn a_check_lists_findings_and_what_it_could_not_tell_in_a_fixed_order() {
    let Some(evaluator) = fsl("check report") else {
        return;
    };
    let pack = example();
    let mut merged = pull_request(7);
    merged.merged_at = Some(DAY + 100);
    let mut evidence = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    let mut second = evidence.pull_requests[0].clone();
    second.pr = merged;
    evidence.pull_requests.push(second);
    let run = || CheckReport {
        format: "flow-check/1",
        program: "P".into(),
        observed_at: super::pack::time_text(evidence.checked_at),
        merged_within_seconds: 86_400,
        repositories: vec!["example-org/example-repo".into()],
        pack: (&pack).into(),
        evaluator: evaluator.clone(),
        assessment: evaluate(&pack, &evaluator, observe(&evidence, &[])).unwrap(),
        unavailable: Vec::new(),
    };
    let checked = run();
    assert!(!checked.clean());
    let report = &checked.assessment;
    assert_eq!(
        report
            .findings
            .iter()
            .map(|finding| (finding.subject.as_str(), finding.title.as_str()))
            .collect::<Vec<_>>(),
        [
            ("example-org/example-repo#7", "A sent parcel is sealed"),
            (
                "example-org/example-repo#42",
                "A waiting parcel is scanned within the bound"
            ),
        ]
    );
    let late = &report.findings[1];
    assert_eq!(late.limit.as_ref().unwrap().amount, 600);
    assert_eq!(witness_text(&late.witness), "940 against 600");
    assert_eq!(
        late.facts.keys().collect::<Vec<_>>(),
        ["last_push_at", "merged", "observed_at"]
    );
    assert_eq!(report.cannot_tell.len(), 2);
    assert_eq!(report.cannot_tell[0].missing[0].fact, "parcel_weight");
    assert_eq!(
        report.cannot_tell[0].missing[0].reason,
        "the fact source does not supply it"
    );
    let weight = &report.rules[2];
    assert_eq!((weight.holds, weight.broken, weight.cannot_tell), (0, 0, 2));
    assert_eq!(
        serde_json::to_string(&checked).unwrap(),
        serde_json::to_string(&run()).unwrap()
    );
    let text = checked.render_text();
    assert!(text.contains("witness: 940 against 600"), "{text}");
    assert!(
        text.contains("2  WeightWithinBound: parcel_weight"),
        "{text}"
    );
}

#[test]
#[trace("FR-071-AC-9")]
fn one_unreadable_repository_is_listed_and_all_unreadable_is_an_error() {
    let reads = |address| {
        PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        )
    };
    let empty = r#"{"data":{"repository":{"pullRequests":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}"#;
    let (address, server) = fixture::serve(vec![empty.to_owned(), empty.to_owned()]);
    let mut unavailable = Vec::new();
    let read = sources::pull_requests(
        &reads(address),
        &["not-a-repository".into(), "example-org/example".into()],
        DAY,
        &mut unavailable,
    )
    .unwrap();
    server.join().unwrap();
    assert!(read.is_empty());
    assert_eq!(
        unavailable,
        [Unavailable {
            source: "GitHub pull requests of not-a-repository".into(),
            reason: "not-a-repository is not owner/name".into(),
        }]
    );

    let error = sources::pull_requests(
        &reads(address),
        &["not-a-repository".into()],
        DAY,
        &mut Vec::new(),
    )
    .unwrap_err();
    assert_eq!((error.code, error.code.exit()), (FlowCode::Source, 4));
}

/// Answers each call with the next response and keeps the variables it was given.
struct Canned {
    responses: RefCell<Vec<Value>>,
    calls: RefCell<Vec<Value>>,
}

impl crate::tracker::GraphQl for Canned {
    fn call(&self, _: &str, variables: Value) -> Result<Value, String> {
        self.calls.borrow_mut().push(variables);
        if self.responses.borrow().is_empty() {
            return Err("no more responses".into());
        }
        Ok(self.responses.borrow_mut().remove(0))
    }
}

#[test]
#[trace("FR-071-AC-6")]
fn every_record_of_a_ticket_that_names_the_pull_request_is_read() {
    let page = |nodes: Value, next: Option<&str>| json!({ "comments": { "nodes": nodes, "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next } } });
    let comments = recorded_review(Some('b'))
        .into_iter()
        .map(|comment| {
            json!({ "id": comment.id, "createdAt": comment.created_at, "body": comment.body, "issue": { "id": "n1" } })
        })
        .collect::<Vec<_>>();
    let linear = Canned {
        responses: RefCell::new(vec![
            page(
                json!([{ "issue": { "id": "n1" } }, { "issue": null }, { "issue": { "id": "n1" } }]),
                None,
            ),
            page(json!([comments[0]]), Some("next")),
            page(json!([comments[1]]), None),
        ]),
        calls: RefCell::default(),
    };
    let records = sources::review_records(&linear, &[pull_request(42)]).unwrap();
    assert_eq!(records.keys().collect::<Vec<_>>(), ["n1"]);
    assert_eq!(records["n1"].reviews.len(), 1);
    assert_eq!(records["n1"].dispositions.len(), 1);
    let calls = linear.calls.borrow();
    assert!(calls[0].to_string().contains("example-repo#42"));
    assert_eq!(
        calls[0]["filter"]["createdAt"]["gte"],
        "2026-01-01T00:00:00Z"
    );
    assert_eq!(calls[1]["filter"]["issue"]["id"]["in"], json!(["n1"]));
    assert_eq!(calls[2]["after"], "next");

    let error = sources::review_records(
        &Canned {
            responses: RefCell::default(),
            calls: RefCell::default(),
        },
        &[pull_request(42)],
    )
    .unwrap_err();
    assert!(error.contains("no more responses"), "{error}");
}

#[test]
#[trace("FR-071-AC-5")]
fn cancel_times_are_read_for_the_tickets_asked_for() {
    let page = |nodes: Value, next: Option<&str>| json!({ "issues": { "nodes": nodes, "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next } } });
    let linear = Canned {
        responses: RefCell::new(vec![
            page(
                json!([{ "id": "n1", "canceledAt": "2026-01-01T00:05:00.250Z" }]),
                Some("next"),
            ),
            page(json!([{ "id": "n2", "canceledAt": null }]), None),
        ]),
        calls: RefCell::default(),
    };
    let asked = ["n1".to_owned(), "n2".to_owned()].into();
    assert_eq!(
        sources::cancel_times(&linear, &asked).unwrap(),
        BTreeMap::from([("n1".to_owned(), DAY + 300)])
    );
    let calls = linear.calls.borrow();
    assert_eq!(calls[0]["filter"]["id"]["in"], json!(["n1", "n2"]));
    assert_eq!(calls[1]["after"], "next");
    drop(calls);
    let error = sources::cancel_times(&linear, &asked).unwrap_err();
    assert!(error.contains("no more responses"), "{error}");
}

#[test]
#[trace("FR-071-AC-11")]
fn each_run_appends_one_line_per_subject_to_the_log() {
    let Some(evaluator) = fsl("observation log") else {
        return;
    };
    let pack = example();
    let evidence = evidence(pull_request(42), vec![ticket("PROG-1", &[])]);
    let assessment = evaluate(&pack, &evaluator, observe(&evidence, &[])).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("log.jsonl");
    for run in 0..2 {
        log::append(&path, &log::observations(&pack, &assessment, DAY + run)).unwrap();
    }
    let lines = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1]["at"], "2026-01-01T00:00:01Z");
    let line = &lines[0];
    assert_eq!(line["format"], "flow-observation/1");
    assert_eq!(line["lifecycle"], "example lifecycle");
    assert_eq!(line["item"], "example-org/example-repo#42");
    // The weight decides the second entry and was not read.
    assert_eq!(line["state"], Value::Null);
    assert_eq!(line["facts"]["merged"], json!(false));
    assert_eq!(line["facts"]["merged_at"], Value::Null);
    assert_eq!(line["facts"]["last_push_at"], "2026-01-01T00:01:00Z");
    assert!(line["facts"].get("assigned").is_none());
    assert_eq!(
        line["findings"],
        json!([
            {
                "rule": "ScannedWithinBound",
                "title": "A waiting parcel is scanned within the bound",
                "result": "violation",
            },
            {
                "rule": "WeightWithinBound",
                "title": "A parcel is not heavier than the bound",
                "result": "refusal",
                "missing": "parcel_weight",
            },
        ])
    );

    let error = log::append(dir.path(), &[]).unwrap_err();
    assert_eq!((error.code, error.code.exit()), (FlowCode::Log, 4));
}

fn named<'a>(pack: &'a Pack, given: &[(&str, FactValue)]) -> Option<&'a str> {
    pack.state(&facts(given)).map(|entry| entry.state.as_str())
}

#[test]
#[trace("FR-071-AC-12")]
fn the_pack_names_the_state_from_the_facts() {
    let pack = example();
    let merged = |value| ("merged", FactValue::Boolean(value));
    let weight = |value| ("parcel_weight", FactValue::Integer(value));
    let scanned = |value| ("last_push_at", FactValue::Time(value));
    for (given, state) in [
        (vec![merged(true)], Some("Sent")),
        (vec![merged(false), weight(21)], Some("Heavy")),
        (
            vec![merged(false), weight(3), scanned(None)],
            Some("Unscanned"),
        ),
        (
            vec![merged(false), weight(3), scanned(Some(DAY))],
            Some("Waiting"),
        ),
        // An unread fact that decides an entry before a match leaves the state unknown.
        (vec![weight(21), scanned(None)], None),
        (vec![merged(false), scanned(None)], None),
        (vec![merged(false), weight(3)], None),
    ] {
        assert_eq!(named(&pack, &given), state, "{given:?}");
    }

    // A read fact that differs settles an entry although another of its facts is unread.
    let mut unsent = pack.clone();
    unsent.states.remove(0);
    assert_eq!(
        named(&unsent, &[merged(true), scanned(None)]),
        Some("Unscanned")
    );
    unsent.states.clear();
    assert_eq!(named(&unsent, &[merged(true)]), None);

    let dir = edited("pack.json", |text| text.replace("\"when\"", "\"if\""));
    assert_eq!(Pack::load(dir.path()).unwrap_err().code, FlowCode::Pack);
}

#[test]
#[trace("FR-067-AC-13")]
fn the_pack_comes_from_the_flag_else_the_configuration_file() {
    let config: toml::Value = toml::from_str("[flow]\npack = \"/declared\"\n").unwrap();
    let unnamed = PackDir::default();
    assert_eq!(
        unnamed.resolved(Some(&config)).unwrap(),
        Some("/declared".into())
    );
    assert_eq!(unnamed.resolved(None).unwrap(), None);
    let other: toml::Value = toml::from_str("[cache]\nttl = 1\n").unwrap();
    assert_eq!(unnamed.resolved(Some(&other)).unwrap(), None);
    let named = PackDir {
        pack: Some("/flag".into()),
    };
    assert_eq!(named.resolved(Some(&config)).unwrap(), Some("/flag".into()));
    let wrong: toml::Value = toml::from_str("[flow]\npack = 3\n").unwrap();
    assert_eq!(
        unnamed.resolved(Some(&wrong)).unwrap_err().code,
        FlowCode::Pack
    );
}

#[test]
#[trace("FR-067-AC-13")]
fn a_pack_the_configuration_file_declares_is_loaded_and_the_file_is_read_only_without_a_flag() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
    let config =
        toml::from_str::<toml::Value>(&format!("[flow]\npack = {:?}\n", dir.to_str().unwrap()))
            .unwrap();
    let pack = PackDir::default()
        .load_with(|| Ok(Some(config.clone())))
        .unwrap()
        .unwrap();
    assert_eq!(pack.lifecycle, "EXAMPLE-JOB");
    // A flag is read without the file.
    let named = PackDir { pack: Some(dir) };
    let unread =
        || -> Result<Option<toml::Value>, super::FlowError> { panic!("the file was read") };
    assert!(named.load_with(unread).unwrap().is_some());
}

#[test]
#[trace("FR-071-AC-1")]
fn a_pack_reads_triggers_late_discovery_and_returns_to_previous() {
    let dir = edited("pack.json", |text| {
        text.replacen(
            "\"rules\": [",
            r#""operations": {
    "pass": {"on": ["build.queued", {"event": "build.ended", "payload": {"outcome": ["failed", "timed_out"]}}]},
    "unblock": {"returns_to_previous": true, "on": ["tracker.blocker_removed"]}
  },
  "late_discovery": [
    {"operation": "observe_merge", "from": ["Planned", "Ready"], "to": "Merged",
     "when": {"all_members_merged": true}, "on": ["repo.pull_merged"], "sets": {"merged": true}}
  ],
  "rules": ["#,
            1,
        )
    });
    let pack = Pack::load(dir.path()).unwrap();
    let pass = &pack.operations["pass"];
    assert!(pass.on[0].matches("build.queued", &json!({})));
    assert!(!pass.on[0].matches("build.started", &json!({})));
    assert!(pass.on[1].matches("build.ended", &json!({"outcome": "timed_out", "ran": true})));
    assert!(!pass.on[1].matches("build.ended", &json!({"outcome": "succeeded"})));
    assert!(!pass.on[1].matches("build.ended", &json!({})));
    assert!(pack.operations["unblock"].returns_to_previous);
    assert!(pack.operations["pass"].on.len() == 2 && !pack.operations["pass"].returns_to_previous);
    let late = &pack.late_discovery[0];
    assert_eq!(
        (late.operation.as_str(), late.to.as_str()),
        ("observe_merge", "Merged")
    );
    assert_eq!(late.from, ["Planned", "Ready"]);
    assert!(late.when["all_members_merged"]);
    assert_eq!(late.on[0].event(), "repo.pull_merged");
}

#[test]
#[trace("FR-071-AC-1")]
fn a_malformed_trigger_or_late_discovery_is_a_pack_error() {
    for (operations, expected) in [
        (
            r#""operations": {"a": {"on": ["merged"]}},"#,
            "<source>.<kind>",
        ),
        (
            r#""operations": {"a": {"on": [{"event": "x.y", "payload": {}}]}},"#,
            "no payload",
        ),
        (
            r#""operations": {"a": {"on": [{"event": "x.y", "payload": {"k": []}}]}},"#,
            "no value",
        ),
        (
            r#""operations": {"a": {"on": [{"event": "x.y"}]}},"#,
            "untagged enum Trigger",
        ),
        (
            r#""operations": {"a": {"on": [{"event": "x.y", "payload": {"k": 1}, "extra": 1}]}},"#,
            "untagged enum Trigger",
        ),
        (r#""operations": {"a": {"on": [".x"]}},"#, "<source>.<kind>"),
        (r#""operations": {"a": {"on": ["x."]}},"#, "<source>.<kind>"),
        (
            r#""operations": {"a": {"colour": 1}},"#,
            "unknown field `colour`",
        ),
        (
            r#""late_discovery": [{"operation": "o", "from": ["A"], "to": "S", "on": ["x.y"], "colour": 1}],"#,
            "unknown field `colour`",
        ),
        (
            r#""late_discovery": [{"operation": "o", "from": ["A"], "to": "S", "on": []}],"#,
            "needs from states and on events",
        ),
        (
            r#""operations": {"o": {}},
               "late_discovery": [{"operation": "o", "from": ["A"], "to": "S", "on": ["x.y"]}],"#,
            "repeats an operation name",
        ),
        (
            r#""late_discovery": [{"operation": "o", "from": [], "to": "S", "on": ["x.y"]}],"#,
            "needs from",
        ),
        (
            r#""late_discovery": [{"operation": "o", "from": ["A"], "to": "S", "on": ["x.y"]},
                                 {"operation": "o", "from": ["A"], "to": "S", "on": ["x.y"]}],"#,
            "repeats",
        ),
    ] {
        let dir = edited("pack.json", |text| {
            text.replacen("\"rules\": [", &format!("{operations} \"rules\": ["), 1)
        });
        let error = Pack::load(dir.path()).unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
}

#[test]
#[trace("FR-071-AC-1")]
fn a_pack_of_a_lifecycle_and_triggers_needs_no_model_rules_limits_or_cases() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("pack.json"),
        r#"{"format": "flow-rule-pack/2", "lifecycle": "L", "process": "P", "domain": "d/l",
            "rules": [], "operations": {"a": {"on": ["x.y"]}}}"#,
    )
    .unwrap();
    let pack = Pack::load(dir.path()).unwrap();
    assert!(pack.rules.is_empty() && pack.operations.contains_key("a"));
    assert!(load_cases(&pack).unwrap().is_empty());
}

#[test]
#[trace("FR-071-AC-1")]
fn a_pack_with_a_rule_needs_its_model_and_the_limits_a_rule_names() {
    for (from, expected) in [
        ("\"model\": \"model.fsl\",", "no model or rules file"),
        ("\"limits_file\": \"limits.json\",", "names no limits file"),
        (
            "\"limit_field\": \"most\",",
            "limit_type, limit_population or limit_field",
        ),
    ] {
        let dir = edited("pack.json", |text| text.replacen(from, "", 1));
        let error = Pack::load(dir.path()).unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
}

#[test]
#[trace("FR-071-AC-1")]
fn a_pack_with_a_rule_that_names_no_limit_needs_no_limits() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["model.fsl", "rules.fsl"] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    std::fs::write(
        dir.path().join("pack.json"),
        r#"{"format": "flow-rule-pack/2", "lifecycle": "L", "process": "P", "domain": "d/l",
            "model": "model.fsl", "rules_file": "rules.fsl",
            "rules": [{"clause": "Within", "title": "t", "type": "WithinFacts",
                       "population": "within", "facts": {"items": "integer"}}]}"#,
    )
    .unwrap();
    let pack = Pack::load(dir.path()).unwrap();
    assert_eq!(pack.rules.len(), 1);
    assert!(pack.limits.is_empty() && pack.limit(&pack.rules[0]).is_none());
}
