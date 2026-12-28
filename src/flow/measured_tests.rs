// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::fsl::{Evaluator, witness_text};
use super::measured::{check, read_all, read_all_for_program, read_metrics, read_traces};
use super::pack::{FactValue, Pack};
use super::{FlowCode, Unavailable};

const AT: &str = "2026-01-01T00:00:00Z";
const AT_SECONDS: i64 = 1_767_225_600;

fn example() -> Pack {
    Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flow-pack")).unwrap()
}

fn write(dir: &tempfile::TempDir, name: &str, body: &Value) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, body.to_string()).unwrap();
    path
}

fn vector(samples: &[(&str, &str)]) -> Value {
    json!({
        "status": "success",
        "data": {
            "resultType": "vector",
            "result": samples
                .iter()
                .map(|(instance, value)| json!({
                    "metric": { "instance": instance },
                    "value": [AT_SECONDS, value],
                }))
                .collect::<Vec<_>>(),
        },
    })
}

fn metrics(queries: &[(&str, Value)]) -> Value {
    json!({
        "format": "flow-metrics/1",
        "source": "prometheus test",
        "read_at": AT,
        "queries": queries
            .iter()
            .map(|(fact, response)| json!({
                "query": format!("q_{fact}"),
                "fact": fact,
                "subject_label": "instance",
                "response": response,
            }))
            .collect::<Vec<_>>(),
    })
}

#[test]
#[trace("FR-073-AC-1")]
fn a_sample_fills_the_fact_the_pack_declares_and_never_rounds() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        &dir,
        "m.json",
        &metrics(&[
            (
                "parcel_weight",
                vector(&[("a", "25"), ("b", "2.5"), ("c", "x")]),
            ),
            ("merged", vector(&[("a", "1"), ("b", "2")])),
        ]),
    );
    let mut unavailable = Vec::new();
    let subjects = read_metrics(&example(), &path, &mut unavailable).unwrap();
    assert!(unavailable.is_empty(), "{unavailable:?}");
    let [a, b, c] = subjects.as_slice() else {
        panic!("{subjects:?}");
    };
    assert_eq!(a.facts["parcel_weight"].value, FactValue::Integer(25));
    assert_eq!(a.facts["merged"].value, FactValue::Boolean(true));
    assert_eq!(a.facts["parcel_weight"].read_at, AT);
    assert!(
        b.missing["parcel_weight"].contains("2.5"),
        "{:?}",
        b.missing
    );
    assert!(b.missing["merged"].contains('2'), "{:?}", b.missing);
    assert!(c.missing["parcel_weight"].contains("not a number"));
}

#[test]
#[trace("FR-073-AC-2")]
fn a_response_that_is_not_a_vector_fills_nothing_and_is_listed() {
    let dir = tempfile::tempdir().unwrap();
    let failed = json!({ "status": "error", "error": "query timed out" });
    let matrix = json!({ "status": "success", "data": { "resultType": "matrix", "result": [] } });
    let unlabelled = json!({
        "status": "success",
        "data": { "resultType": "vector", "result": [
            { "metric": {}, "value": [AT_SECONDS, "1"] }
        ] },
    });
    let path = write(
        &dir,
        "m.json",
        &metrics(&[
            ("parcel_weight", failed),
            ("merged", matrix),
            ("closed", unlabelled),
            ("not_a_fact", vector(&[("a", "1")])),
        ]),
    );
    let mut unavailable: Vec<Unavailable> = Vec::new();
    let subjects = read_metrics(&example(), &path, &mut unavailable).unwrap();
    assert!(subjects.is_empty());
    let reasons = unavailable
        .iter()
        .map(|entry| entry.reason.as_str())
        .collect::<Vec<_>>();
    assert_eq!(reasons.len(), 4, "{reasons:?}");
    assert_eq!(reasons[0], "query timed out");
    assert!(reasons[1].contains("matrix"), "{reasons:?}");
    assert!(reasons[2].contains("no label instance"), "{reasons:?}");
    assert!(reasons[3].contains("not_a_fact"), "{reasons:?}");
}

#[test]
#[trace("FR-073-AC-3")]
fn a_trace_extract_gives_one_subject_per_trace_typed_by_the_pack() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        &dir,
        "t.json",
        &json!({
            "format": "flow-traces/1",
            "source": "nightly extract",
            "extracted_at": AT,
            "traces": [
                { "trace": "t1", "facts": { "parcel_weight": 3, "merged": "yes", "mystery": 1 } },
                { "trace": "t2", "title": "Second", "facts": { "last_push_at": null } },
            ],
        }),
    );
    let subjects = read_traces(&example(), &path).unwrap();
    assert_eq!(subjects.len(), 2);
    assert_eq!(
        subjects[0].facts["parcel_weight"].value,
        FactValue::Integer(3)
    );
    assert_eq!(subjects[0].facts["parcel_weight"].source, "nightly extract");
    assert!(subjects[0].missing.contains_key("merged"));
    assert!(subjects[0].missing["mystery"].contains("no rule of the pack"));
    assert_eq!(subjects[1].title, "Second");
    assert_eq!(
        subjects[1].facts["last_push_at"].value,
        FactValue::Time(None)
    );

    let other = write(
        &dir,
        "x.json",
        &json!({
            "format": "flow-traces/2",
            "source": "s",
            "extracted_at": AT,
            "traces": [],
        }),
    );
    let error = read_traces(&example(), &other).unwrap_err();
    assert_eq!(error.code, FlowCode::Source);
    assert!(error.message.contains("flow-traces/2"), "{error}");

    let mut wrong = metrics(&[]);
    wrong["format"] = json!("flow-metrics/2");
    let other = write(&dir, "y.json", &wrong);
    let error = read_metrics(&example(), &other, &mut Vec::new()).unwrap_err();
    assert!(error.message.contains("flow-metrics/2"), "{error}");
}

#[test]
#[trace("FR-073-AC-5")]
fn audited_trace_inputs_require_matching_structured_program_provenance() {
    let dir = tempfile::tempdir().unwrap();
    let body = |program: Option<&str>| {
        let mut value = json!({
            "format": "flow-traces/1",
            "source": "nightly extract",
            "extracted_at": AT,
            "provenance": {"checkins_program":"AIDLC","actions_program":"AIDLC"},
            "traces": [{ "trace": "t1", "facts": { "merged": true } }],
        });
        if let Some(program) = program {
            value["program"] = json!(program);
        }
        value
    };
    let matching = write(&dir, "matching.json", &body(Some("AIDLC")));
    assert_eq!(
        read_all_for_program(&example(), &[], &[matching], &mut Vec::new(), Some("aidlc"))
            .unwrap()
            .len(),
        1
    );

    for (name, program, expected) in [
        ("missing.json", None, "no program provenance"),
        ("different.json", Some("OTHER"), "belongs to program OTHER"),
    ] {
        let path = write(&dir, name, &body(program));
        let error = read_all_for_program(&example(), &[], &[path], &mut Vec::new(), Some("AIDLC"))
            .unwrap_err();
        assert!(error.message.contains(expected), "{error}");
        assert_eq!(error.code, FlowCode::Source);
    }

    let mut mismatched_source = body(Some("AIDLC"));
    mismatched_source["provenance"]["checkins_program"] = json!("OTHER");
    let path = write(&dir, "mismatched-source.json", &mismatched_source);
    let error =
        read_all_for_program(&example(), &[], &[path], &mut Vec::new(), Some("AIDLC")).unwrap_err();
    assert!(
        error
            .message
            .contains("trace check-in source belongs to program OTHER")
    );
}

#[test]
#[trace("FR-073-AC-1", "FR-073-AC-3")]
fn merged_subjects_keep_the_trace_name_and_ambiguous_samples_are_missing() {
    let dir = tempfile::tempdir().unwrap();
    let metric = write(
        &dir,
        "m.json",
        &metrics(&[("parcel_weight", vector(&[("p1", "5"), ("p1", "6")]))]),
    );
    let trace_file = write(
        &dir,
        "t.json",
        &json!({
            "format": "flow-traces/1",
            "source": "nightly extract",
            "extracted_at": AT,
            "traces": [{ "trace": "p1", "title": "Parcel one", "url": "https://x/p1",
                         "facts": { "merged": false } }],
        }),
    );
    let merged = read_all(&example(), &[metric], &[trace_file], &mut Vec::new()).unwrap();
    let [subject] = merged.as_slice() else {
        panic!("{merged:?}");
    };
    assert_eq!(subject.title, "Parcel one");
    assert_eq!(subject.url.as_deref(), Some("https://x/p1"));
    assert!(!subject.facts.contains_key("parcel_weight"));
    assert!(subject.missing["parcel_weight"].contains("more than one sample"));
}

#[test]
#[trace("FR-073-AC-4")]
fn metric_and_trace_facts_of_one_subject_are_evaluated_together() {
    let dir = tempfile::tempdir().unwrap();
    let metric = write(
        &dir,
        "m.json",
        &metrics(&[("parcel_weight", vector(&[("p1", "25")]))]),
    );
    let trace_file = write(
        &dir,
        "t.json",
        &json!({
            "format": "flow-traces/1",
            "source": "nightly extract",
            "extracted_at": AT,
            "traces": [{ "trace": "p1", "facts": { "merged": false } }],
        }),
    );
    let mut unavailable = Vec::new();
    let merged = read_all(
        &example(),
        std::slice::from_ref(&metric),
        std::slice::from_ref(&trace_file),
        &mut unavailable,
    )
    .unwrap();
    let [subject] = merged.as_slice() else {
        panic!("{merged:?}");
    };
    assert_eq!(subject.facts.len(), 2);

    let path = std::env::var_os("IX_BOARD_FSL").unwrap_or_else(|| "fsl".into());
    let Ok(evaluator) = Evaluator::open(Path::new(&path)) else {
        eprintln!("SKIPPED metric and trace evaluation: no fsl binary");
        return;
    };
    let report = check(&example(), evaluator, &[metric], &[trace_file], AT_SECONDS).unwrap();
    assert_eq!(report.assessment.findings.len(), 1);
    let finding = &report.assessment.findings[0];
    assert_eq!(
        (finding.subject.as_str(), finding.rule.as_str()),
        ("p1", "WeightWithinBound")
    );
    assert_eq!(witness_text(&finding.witness), "25 against 20");
    assert_eq!(finding.facts["parcel_weight"].value, FactValue::Integer(25));
    assert!(!report.clean());
}
