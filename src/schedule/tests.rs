// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::fs;
use std::path::Path;

use chrono::NaiveDate;

use super::obligations;
use super::records;
use super::review::{Schedule, evaluate};

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("date")
}

fn target(id: &str) -> String {
    format!("ix://o/r/{id}")
}

fn write(dir: &Path, name: &str, text: &str) {
    fs::write(dir.join(format!("{name}.md")), text).expect("write");
}

fn plan(dir: &Path, id: &str, cadence: Option<&str>, next: &str, criteria: &[&str]) {
    let cadence = cadence.map_or_else(String::new, |c| format!("review_cadence: {c}\n"));
    let criteria: String = criteria.iter().map(|c| format!("- {c}\n")).collect();
    let text = format!(
        "---\nid: {id}\ntitle: t\ntype: review_plan\n{cadence}next_review: \"{next}\"\n---\n\n\
         ## Purpose\n\n`p`\n\n## Criteria\n\n{criteria}\n## Relationships\n\n\
         | Name | Verb | Target | Multiplicity |\n|---|---|---|---|\n\
         | a | covers_record | {} | 1..* |\n| b | reviewer_role | {} | 1 |\n",
        target("POL"),
        target("ROLE"),
    );
    write(dir, id, &text);
}

struct Result<'a> {
    id: &'a str,
    on: &'a str,
    outcome: &'a str,
    role: &'a str,
    plan: &'a str,
    reviews: &'a str,
    scores: &'a [(&'a str, &'a str)],
    findings: &'a [(&'a str, &'a str)],
}

impl<'a> Result<'a> {
    fn new(id: &'a str, on: &'a str) -> Self {
        Self {
            id,
            on,
            outcome: "meets",
            role: "ROLE",
            plan: "RP-1",
            reviews: "POL",
            scores: &[("c1", "met")],
            findings: &[],
        }
    }

    fn write(&self, dir: &Path) {
        let scores: String = self.scores.iter().map(|(c, r)| format!("| {c} | {r} |\n")).collect();
        let findings: String = self
            .findings
            .iter()
            .map(|(id, d)| format!("| {id} | low | s | {d} | {} |\n", if *d == "open" { "" } else { "why" }))
            .collect();
        let findings = if findings.is_empty() {
            String::new()
        } else {
            format!("## Findings\n\n| ID | Severity | Summary | Disposition | Reason |\n|---|---|---|---|---|\n{findings}\n")
        };
        let text = format!(
            "---\nid: {}\ntitle: t\ntype: review_result\nreviewed_on: \"{}\"\nreviewed_by: x\noutcome: {}\n---\n\n\
             ## Scores\n\n| Check | Result |\n|---|---|\n{scores}\n{findings}## Relationships\n\n\
             | Name | Verb | Target | Multiplicity |\n|---|---|---|---|\n\
             | a | reviews | {} | 1..* |\n| b | reviewer_role | {} | 1 |\n| c | follows_review_plan | {} | 0..1 |\n",
            self.id,
            self.on,
            self.outcome,
            target(self.reviews),
            target(self.role),
            target(self.plan),
        );
        write(dir, self.id, &text);
    }
}

fn action(dir: &Path, id: &str, stage: &str, source: &str, addresses: &str, checks: &[&str]) {
    let checks: String = checks.iter().map(|c| format!("| m | effective | {c} | x |\n")).collect();
    let text = format!(
        "---\nid: {id}\ntitle: t\ntype: corrective_action\nstage: {stage}\n---\n\n\
         ## Sources\n\n| Kind | Record |\n|---|---|\n| review | {source} |\n\n\
         ## Effectiveness Check\n\n| Method | Result | Checked On | Checked By |\n|---|---|---|---|\n{checks}\n\
         ## Relationships\n\n| Name | Verb | Target | Multiplicity |\n|---|---|---|---|\n\
         | a | addresses | {} | 0..* |\n",
        target(addresses)
    );
    write(dir, id, &text);
}

fn run(dir: &Path, on: &str) -> Schedule {
    evaluate(&records::load(dir).expect("load"), day(on))
}

fn status(schedule: &Schedule) -> &super::review::RecordStatus {
    &schedule.plans[0].records[0]
}

#[test]
// FR-076-AC-2
fn results_that_do_not_count_and_ties_by_id() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    Result { role: "OTHER", ..Result::new("RR-2", "2026-03-01") }.write(dir.path());
    Result { outcome: "not-assessed", ..Result::new("RR-3", "2026-03-01") }.write(dir.path());
    Result { reviews: "ELSE", ..Result::new("RR-4", "2026-03-01") }.write(dir.path());
    Result::new("RR-5", "2026-09-01").write(dir.path());
    Result::new("RR-6", "2026-02-01").write(dir.path());
    let schedule = run(dir.path(), "2026-06-01");
    let last = status(&schedule).last_review.clone().expect("last");
    assert_eq!(last.result, "RR-6");
}

#[test]
// FR-076-AC-3
fn due_date_follows_the_cadence_not_next_review() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2030-01-01", &["c1"]);
    Result::new("RR-1", "2026-01-31").write(dir.path());
    let schedule = run(dir.path(), "2026-02-28");
    assert_eq!(status(&schedule).next_due, Some(day("2026-02-28")));
    assert!(!status(&schedule).overdue);
    assert!(run(dir.path(), "2026-03-01").plans[0].records[0].overdue);
}

#[test]
// FR-076-AC-3
fn without_a_review_the_due_date_is_next_review() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-05-01", &["c1"]);
    let schedule = run(dir.path(), "2026-05-02");
    assert_eq!(status(&schedule).next_due, Some(day("2026-05-01")));
    assert!(status(&schedule).overdue);
    assert!(!schedule.clean());
}

#[test]
// FR-076-AC-3
fn no_cadence_after_a_review_uses_a_later_next_review_or_is_unknown() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", None, "2026-08-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    assert_eq!(status(&run(dir.path(), "2026-03-01")).next_due, Some(day("2026-08-01")));
    plan(dir.path(), "RP-1", None, "2026-01-01", &["c1"]);
    let schedule = run(dir.path(), "2026-03-01");
    assert_eq!(status(&schedule).next_due, None);
    assert!(status(&schedule).next_due_unknown.is_some());
}

#[test]
// FR-076-AC-4
fn names_criteria_the_last_review_did_not_check() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1", "c2"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    let schedule = run(dir.path(), "2026-02-02");
    assert_eq!(status(&schedule).criteria_not_checked, vec!["c2".to_owned()]);
}

#[test]
// FR-076-AC-5
fn a_later_not_met_reopens_and_a_later_met_closes() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result { outcome: "gaps-found", findings: &[("FND-1", "fixed")], ..Result::new("RR-1", "2026-02-01") }
        .write(dir.path());
    assert!(status(&run(dir.path(), "2026-02-02")).open_findings.is_empty());
    Result { scores: &[("c1", "met"), ("RR-1#FND-1", "not-met")], ..Result::new("RR-2", "2026-03-01") }
        .write(dir.path());
    assert_eq!(status(&run(dir.path(), "2026-03-02")).open_findings.len(), 1);
    Result { scores: &[("c1", "met"), ("RR-1#FND-1", "met")], ..Result::new("RR-3", "2026-04-01") }
        .write(dir.path());
    assert!(status(&run(dir.path(), "2026-04-02")).open_findings.is_empty());
}

#[test]
// FR-076-AC-5
fn a_finding_of_a_result_that_does_not_count_is_marked() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "not-assessed",
        role: "OTHER",
        findings: &[("FND-1", "open")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    let open = status(&run(dir.path(), "2026-02-02")).open_findings.clone();
    assert_eq!(open.len(), 1);
    assert!(!open[0].result_counts);
}

#[test]
// FR-076-AC-6
fn a_corrective_action_closes_only_when_closed_and_checked_after_the_review() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result { outcome: "gaps-found", findings: &[("FND-1", "open")], ..Result::new("RR-1", "2026-02-01") }
        .write(dir.path());
    action(dir.path(), "CA-1", "closed", "RR-1#FND-1", "RR-1", &["2026-02-10"]);
    assert!(status(&run(dir.path(), "2026-03-01")).open_findings.is_empty());
    action(dir.path(), "CA-1", "closed", "RR-1#FND-1", "RR-1", &["2026-02-01"]);
    assert_eq!(status(&run(dir.path(), "2026-03-01")).open_findings.len(), 1);
    action(dir.path(), "CA-1", "implementing", "RR-1#FND-1", "RR-1", &[]);
    assert_eq!(status(&run(dir.path(), "2026-03-01")).open_findings.len(), 1);
}

#[test]
// FR-076-AC-7
fn a_reference_that_does_not_resolve_is_reported_and_keeps_findings_open() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result { outcome: "gaps-found", findings: &[("FND-1", "fixed")], ..Result::new("RR-1", "2026-02-01") }
        .write(dir.path());
    action(dir.path(), "CA-1", "closed", "RR-1#FND-9", "RR-1", &["2026-02-10"]);
    let schedule = run(dir.path(), "2026-03-01");
    assert_eq!(schedule.unresolved_references, vec!["CA-1".to_owned()]);
    assert_eq!(status(&schedule).open_findings.len(), 1);
}

#[test]
// FR-076-AC-8
fn a_follow_up_that_names_no_earlier_finding_is_reported() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    Result { scores: &[("c1", "met"), ("RR-0#FND-1", "met")], ..Result::new("RR-2", "2026-03-01") }
        .write(dir.path());
    let schedule = run(dir.path(), "2026-03-02");
    assert_eq!(schedule.unresolved_follow_ups, vec!["RR-2: RR-0#FND-1".to_owned()]);
}

fn declare(dir: &Path, every: &str, format: &str) -> std::path::PathBuf {
    let path = dir.join("declared.json");
    fs::write(
        &path,
        format!(
            r#"{{"format":"{format}","role":"r","obligations":[{{"id":"tick","title":"Tick","every":"{every}"}},{{"id":"report","title":"Report","every":"PT12H"}}]}}"#
        ),
    )
    .expect("write");
    path
}

fn at(text: &str) -> i64 {
    crate::flow::pack::time_seconds(text).expect("time")
}

#[test]
// FR-076-AC-9
fn obligations_are_done_within_their_interval() {
    let dir = tempfile::tempdir().expect("dir");
    let declared = declare(dir.path(), "PT30M", "coordinator-obligations/1");
    let actions = dir.path().join("actions.jsonl");
    fs::write(
        &actions,
        "{\"obligation\":\"tick\",\"at\":\"2026-12-24T10:00:00Z\"}\n\
         {\"obligation\":\"tick\",\"at\":\"2026-12-24T09:00:00Z\"}\n\
         {\"obligation\":\"ghost\",\"at\":\"2026-12-24T10:00:00Z\"}\n",
    )
    .expect("write");
    let report = obligations::check(&declared, Some(&actions), at("2026-12-24T10:20:00Z")).expect("check");
    assert!(report.obligations[0].done);
    assert!(!report.obligations[1].done);
    assert_eq!(report.unknown_actions, vec!["ghost".to_owned()]);
    let late = obligations::check(&declared, Some(&actions), at("2026-12-24T10:31:00Z")).expect("check");
    assert!(!late.obligations[0].done);
    assert!(!late.clean());
}

#[test]
// FR-076-AC-10
fn a_bad_declaration_is_refused() {
    let dir = tempfile::tempdir().expect("dir");
    let other = declare(dir.path(), "PT30M", "other/1");
    assert!(obligations::check(&other, None, 0).is_err());
    let bad = declare(dir.path(), "half an hour", "coordinator-obligations/1");
    assert!(obligations::check(&bad, None, 0).is_err());
}

#[test]
// FR-076-AC-1
fn a_date_must_be_a_day() {
    assert!(super::today(Some("2026-13-40")).is_err());
    assert_eq!(super::today(Some("2026-06-01")).expect("date"), day("2026-06-01"));
}
