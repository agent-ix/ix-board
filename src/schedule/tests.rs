// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::fs;
use std::path::Path;

use chrono::NaiveDate;

use ix_trace_rs::trace;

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
        let scores: String = self
            .scores
            .iter()
            .map(|(c, r)| format!("| {c} | {r} |\n"))
            .collect();
        let findings: String = self
            .findings
            .iter()
            .map(|(id, d)| {
                format!(
                    "| {id} | low | s | {d} | {} |\n",
                    if *d == "open" { "" } else { "why" }
                )
            })
            .collect();
        let findings = if findings.is_empty() {
            String::new()
        } else {
            format!(
                "## Findings\n\n| ID | Severity | Summary | Disposition | Reason |\n|---|---|---|---|---|\n{findings}\n"
            )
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
    let checks: String = checks
        .iter()
        .map(|c| format!("| m | effective | {c} | x |\n"))
        .collect();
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
#[trace("FR-079-AC-2")]
fn results_that_do_not_count_and_ties_by_id() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    Result {
        role: "OTHER",
        ..Result::new("RR-2", "2026-03-01")
    }
    .write(dir.path());
    Result {
        outcome: "not-assessed",
        ..Result::new("RR-3", "2026-03-01")
    }
    .write(dir.path());
    Result {
        reviews: "ELSE",
        ..Result::new("RR-4", "2026-03-01")
    }
    .write(dir.path());
    Result::new("RR-5", "2026-09-01").write(dir.path());
    Result::new("RR-6", "2026-02-01").write(dir.path());
    let schedule = run(dir.path(), "2026-06-01");
    let last = status(&schedule).last_review.clone().expect("last");
    assert_eq!(last.result, "RR-6");
}

#[test]
#[trace("FR-079-AC-3")]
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
#[trace("FR-079-AC-3")]
fn without_a_review_the_due_date_is_next_review() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-05-01", &["c1"]);
    let schedule = run(dir.path(), "2026-05-02");
    assert_eq!(status(&schedule).next_due, Some(day("2026-05-01")));
    assert!(status(&schedule).overdue);
    assert!(!schedule.clean());
}

#[test]
#[trace("FR-079-AC-3")]
fn no_cadence_after_a_review_uses_a_later_next_review_or_is_unknown() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", None, "2026-08-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    assert_eq!(
        status(&run(dir.path(), "2026-03-01")).next_due,
        Some(day("2026-08-01"))
    );
    plan(dir.path(), "RP-1", None, "2026-01-01", &["c1"]);
    let schedule = run(dir.path(), "2026-03-01");
    assert_eq!(status(&schedule).next_due, None);
    assert!(status(&schedule).next_due_unknown.is_some());
}

#[test]
#[trace("FR-079-AC-4")]
fn names_criteria_the_last_review_did_not_check() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1", "c2"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    let schedule = run(dir.path(), "2026-02-02");
    assert_eq!(
        status(&schedule).criteria_not_checked,
        vec!["c2".to_owned()]
    );
}

#[test]
#[trace("FR-079-AC-5")]
fn a_later_not_met_reopens_and_a_later_met_closes() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "fixed")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    assert!(
        status(&run(dir.path(), "2026-02-02"))
            .open_findings
            .is_empty()
    );
    Result {
        scores: &[("c1", "met"), ("RR-1#FND-1", "not-met")],
        ..Result::new("RR-2", "2026-03-01")
    }
    .write(dir.path());
    assert_eq!(
        status(&run(dir.path(), "2026-03-02")).open_findings.len(),
        1
    );
    Result {
        scores: &[("c1", "met"), ("RR-1#FND-1", "met")],
        ..Result::new("RR-3", "2026-04-01")
    }
    .write(dir.path());
    assert!(
        status(&run(dir.path(), "2026-04-02"))
            .open_findings
            .is_empty()
    );
}

#[test]
#[trace("FR-079-AC-5")]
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
#[trace("FR-079-AC-6")]
fn a_corrective_action_closes_only_when_closed_and_checked_after_the_review() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "open")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    action(
        dir.path(),
        "CA-1",
        "closed",
        "RR-1#FND-1",
        "RR-1",
        &["2026-02-10"],
    );
    assert!(
        status(&run(dir.path(), "2026-03-01"))
            .open_findings
            .is_empty()
    );
    action(
        dir.path(),
        "CA-1",
        "closed",
        "RR-1#FND-1",
        "RR-1",
        &["2026-02-01"],
    );
    assert_eq!(
        status(&run(dir.path(), "2026-03-01")).open_findings.len(),
        1
    );
    action(
        dir.path(),
        "CA-1",
        "implementing",
        "RR-1#FND-1",
        "RR-1",
        &[],
    );
    assert_eq!(
        status(&run(dir.path(), "2026-03-01")).open_findings.len(),
        1
    );
}

#[test]
#[trace("FR-079-AC-7")]
fn a_reference_that_does_not_resolve_is_reported_and_keeps_findings_open() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "fixed")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    action(
        dir.path(),
        "CA-1",
        "closed",
        "RR-1#FND-9",
        "RR-1",
        &["2026-02-10"],
    );
    let schedule = run(dir.path(), "2026-03-01");
    assert_eq!(schedule.unresolved_references, vec!["CA-1".to_owned()]);
    assert_eq!(status(&schedule).open_findings.len(), 1);
}

#[test]
#[trace("FR-079-AC-8")]
fn a_follow_up_that_names_no_earlier_finding_is_reported() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result::new("RR-1", "2026-02-01").write(dir.path());
    Result {
        scores: &[("c1", "met"), ("RR-0#FND-1", "met")],
        ..Result::new("RR-2", "2026-03-01")
    }
    .write(dir.path());
    let schedule = run(dir.path(), "2026-03-02");
    assert_eq!(
        schedule.unresolved_follow_ups,
        vec!["RR-2: RR-0#FND-1".to_owned()]
    );
}

fn with_rubric(dir: &Path, id: &str, checks: &[&str], include_record: bool) {
    let rows: String = checks
        .iter()
        .map(|c| format!("| {c} | what | scale |\n"))
        .collect();
    if include_record {
        write(
            dir,
            "rubric",
            &format!(
                "---\nid: rubric-1\nversion: 1\ntype: Rubric\n---\n\n## Checks\n\n| ID | Check | Scale |\n|---|---|---|\n{rows}"
            ),
        );
    }
    let text = fs::read_to_string(dir.join(format!("{id}.md"))).expect("plan");
    fs::write(
        dir.join(format!("{id}.md")),
        format!(
            "{text}| c | assessed_against | {} | 0..* |\n",
            target("rubric-1")
        ),
    )
    .expect("write");
}

#[test]
#[trace("FR-079-AC-11")]
fn rubric_checks_are_criteria_and_a_missing_rubric_is_a_fault() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    with_rubric(
        dir.path(),
        "RP-1",
        &["rubric-1@1#owner", "rubric-1@1#measures"],
        true,
    );
    Result {
        scores: &[("c1", "met"), ("rubric-1@1#owner", "met")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    let schedule = run(dir.path(), "2026-02-02");
    assert_eq!(
        status(&schedule).criteria_not_checked,
        vec!["rubric-1@1#measures".to_owned()]
    );
    let other = tempfile::tempdir().expect("dir");
    plan(other.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    with_rubric(other.path(), "RP-1", &[], false);
    let schedule = run(other.path(), "2026-02-02");
    assert_eq!(schedule.plans[0].faults.len(), 1);
    assert!(!schedule.clean());
}

#[test]
#[trace("FR-079-AC-12")]
fn a_later_met_does_not_close_a_finding_that_a_reference_or_a_duplicate_holds_open() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "fixed"), ("FND-1", "fixed")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    Result {
        scores: &[("c1", "met"), ("RR-1#FND-1", "met")],
        ..Result::new("RR-2", "2026-03-01")
    }
    .write(dir.path());
    assert_eq!(
        status(&run(dir.path(), "2026-03-02")).open_findings.len(),
        1
    );
    let other = tempfile::tempdir().expect("dir");
    plan(other.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "fixed")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(other.path());
    action(
        other.path(),
        "CA-1",
        "closed",
        "RR-1#FND-9",
        "RR-1",
        &["2026-02-10"],
    );
    Result {
        scores: &[("c1", "met"), ("RR-1#FND-1", "met")],
        ..Result::new("RR-2", "2026-03-01")
    }
    .write(other.path());
    assert_eq!(
        status(&run(other.path(), "2026-03-02")).open_findings.len(),
        1
    );
}

#[test]
#[trace("FR-079-AC-13")]
fn an_action_that_also_addresses_an_incident_still_resolves() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    Result {
        outcome: "gaps-found",
        findings: &[("FND-1", "open")],
        ..Result::new("RR-1", "2026-02-01")
    }
    .write(dir.path());
    action(
        dir.path(),
        "CA-1",
        "closed",
        "RR-1#FND-1",
        "RR-1",
        &["2026-02-10"],
    );
    let text = fs::read_to_string(dir.path().join("CA-1.md")).expect("read");
    fs::write(
        dir.path().join("CA-1.md"),
        format!("{text}| b | addresses | {} | 0..* |\n", target("INC-1")),
    )
    .expect("write");
    let schedule = run(dir.path(), "2026-03-01");
    assert!(schedule.unresolved_references.is_empty());
    assert!(status(&schedule).open_findings.is_empty());
}

#[test]
#[trace("FR-079-AC-14")]
fn an_escaped_pipe_and_windows_line_ends_do_not_hide_a_finding() {
    let dir = tempfile::tempdir().expect("dir");
    plan(dir.path(), "RP-1", Some("P1M"), "2026-01-01", &["c1"]);
    let text = "---\r\nid: RR-1\r\ntitle: t\r\ntype: review_result\r\nreviewed_on: \"2026-02-01\"\r\nreviewed_by: x\r\noutcome: gaps-found\r\n---\r\n\r\n\
        ## Scores\r\n\r\n| Check | Result |\r\n|---|---|\r\n| c1 | met |\r\n\r\n\
        ## Findings\r\n\r\n| ID | Severity | Summary | Disposition | Reason |\r\n|---|---|---|---|---|\r\n\
        | FND-1 | low | One of `a \\| b` is open | open | |\r\n\r\n\
        ## Relationships\r\n\r\n| Name | Verb | Target | Multiplicity |\r\n|---|---|---|---|\r\n\
        | a | reviews | ix://o/r/POL | 1..* |\r\n| b | reviewer_role | ix://o/r/ROLE | 1 |\r\n| c | follows_review_plan | ix://o/r/RP-1 | 0..1 |\r\n";
    write(dir.path(), "RR-1", text);
    assert_eq!(
        status(&run(dir.path(), "2026-02-02")).open_findings.len(),
        1
    );
}

#[test]
#[trace("FR-079-AC-15")]
fn an_unreadable_record_a_bad_plan_or_no_plan_is_not_clean() {
    let dir = tempfile::tempdir().expect("dir");
    assert!(!run(dir.path(), "2026-02-02").clean());
    plan(dir.path(), "RP-1", Some("P1M"), "2026-12-01", &["c1"]);
    assert!(run(dir.path(), "2026-02-02").clean());
    write(
        dir.path(),
        "RR-1",
        "---\nid: RR-1\ntype: review_result\nreviewed_on: \"2026-06-31\"\noutcome: meets\n---\n",
    );
    let schedule = run(dir.path(), "2026-02-02");
    assert_eq!(schedule.unread.len(), 1);
    assert!(!schedule.clean());
    write(
        dir.path(),
        "RP-2",
        "---\nid: RP-2\ntype: review_plan\nnext_review: [2026-01-01]\n---\n",
    );
    assert_eq!(run(dir.path(), "2026-02-02").unread.len(), 2);
}

fn note(dir: &Path, rows: &str) -> std::path::PathBuf {
    let path = dir.join("obligations.md");
    fs::write(
        &path,
        format!(
            "---\nowner: x\n---\n\n# Obligations\n\n## Obligations\n\n\
             | Id | Title | Role | Every | At | Zone | Window |\n|---|---|---|---|---|---|---|\n{rows}\n"
        ),
    )
    .expect("write");
    path
}

const ROWS: &str = "| wake | Wake | coordinator | PT30M | | | |\n\
    | report | Report | coordinator | | 07:00,17:00 | -08:00 | PT30M |\n";

fn at(text: &str) -> i64 {
    crate::flow::pack::time_seconds(text).expect("time")
}

fn actions(dir: &Path, lines: &[(&str, &str)]) -> std::path::PathBuf {
    let path = dir.join("actions.jsonl");
    let text: String = lines
        .iter()
        .map(|(id, time)| format!("{{\"obligation\":\"{id}\",\"at\":\"{time}\"}}\n"))
        .collect();
    fs::write(&path, text).expect("write");
    path
}

fn done(report: &obligations::ObligationReport, id: &str) -> bool {
    report
        .obligations
        .iter()
        .find(|o| o.id == id)
        .expect("row")
        .done
}

#[test]
#[trace("FR-079-AC-9")]
fn an_interval_obligation_is_done_within_its_interval() {
    let dir = tempfile::tempdir().expect("dir");
    let declared = note(dir.path(), ROWS);
    let list = actions(
        dir.path(),
        &[
            ("wake", "2026-12-24T09:00:00Z"),
            ("wake", "2026-12-24T10:00:00Z"),
            ("ghost", "2026-12-24T10:00:00Z"),
        ],
    );
    let report = obligations::check(&declared, Some(&list), at("2026-12-24T10:20:00Z"), None)
        .expect("check");
    assert!(done(&report, "wake"));
    assert_eq!(report.unknown_actions, vec!["ghost".to_owned()]);
    let late = obligations::check(&declared, Some(&list), at("2026-12-24T10:31:00Z"), None)
        .expect("check");
    assert!(!done(&late, "wake"));
}

#[test]
#[trace("FR-079-AC-9")]
fn a_clock_obligation_is_judged_by_its_latest_deadline() {
    let dir = tempfile::tempdir().expect("dir");
    let declared = note(dir.path(), ROWS);
    // 17:00 at -08:00 is 01:00Z the next day; 07:00 is 15:00Z.
    let list = actions(dir.path(), &[("report", "2026-12-24T14:45:00Z")]);
    let check = |now: &str| {
        done(
            &obligations::check(&declared, Some(&list), at(now), None).expect("check"),
            "report",
        )
    };
    assert!(
        check("2026-12-24T15:10:00Z"),
        "written in the window before 07:00"
    );
    assert!(
        check("2026-12-24T23:00:00Z"),
        "still the morning report until the evening window opens"
    );
    assert!(
        !check("2026-12-25T01:10:00Z"),
        "the evening deadline has passed with no report"
    );
    let both = actions(
        dir.path(),
        &[
            ("report", "2026-12-24T14:45:00Z"),
            ("report", "2026-12-25T00:40:00Z"),
        ],
    );
    let report = obligations::check(&declared, Some(&both), at("2026-12-25T01:10:00Z"), None)
        .expect("check");
    assert!(done(&report, "report"));
    let early = actions(dir.path(), &[("report", "2026-12-24T10:00:00Z")]);
    let report = obligations::check(&declared, Some(&early), at("2026-12-24T15:10:00Z"), None)
        .expect("check");
    assert!(
        !done(&report, "report"),
        "an action long before the window does not count"
    );
}

#[test]
#[trace("FR-079-AC-10")]
fn a_bad_declaration_is_refused() {
    let dir = tempfile::tempdir().expect("dir");
    for rows in [
        "| a | A | r | P1M | | | |\n",
        "| a | A | r | PT1H | 07:00 | -08:00 | PT30M |\n",
        "| a | A | r | | | | |\n",
        "| a | A | r | | 7:00 | -08:00 | PT30M |\n",
        "| a | A | r | | 07:00 | Pacific | PT30M |\n",
        "| a | A | r | half an hour | | | |\n",
    ] {
        let declared = note(dir.path(), rows);
        assert!(
            obligations::check(&declared, None, 0, None).is_err(),
            "{rows}"
        );
    }
    fs::write(dir.path().join("other.md"), "# no table\n").expect("write");
    assert!(obligations::check(&dir.path().join("other.md"), None, 0, None).is_err());
}

#[test]
#[trace("FR-079-AC-16")]
fn record_appends_an_action_for_a_declared_obligation_only() {
    let dir = tempfile::tempdir().expect("dir");
    let declared = note(dir.path(), ROWS);
    let list = dir.path().join("actions.jsonl");
    obligations::record(&declared, &list, "wake", at("2026-12-24T10:00:00Z")).expect("record");
    assert!(obligations::record(&declared, &list, "ghost", 0).is_err());
    let report = obligations::check(&declared, Some(&list), at("2026-12-24T10:10:00Z"), None)
        .expect("check");
    assert!(done(&report, "wake"));
}

#[test]
#[trace("FR-079-AC-1")]
fn a_date_must_be_a_day() {
    assert!(super::today(Some("2026-13-40")).is_err());
    assert!(super::today(Some("2026-1-1")).is_err());
    assert_eq!(
        super::today(Some("2026-06-01")).expect("date"),
        day("2026-06-01")
    );
}

#[test]
#[trace("FR-079-AC-18")]
fn a_program_has_its_own_actions_file_in_the_state_directory() {
    let state = Path::new("/state/ix-board");
    assert_eq!(
        super::actions_in(state, "FPC").expect("path"),
        Path::new("/state/ix-board/obligations/FPC.jsonl")
    );
    for bad in ["", ".hidden", "a/b", "..", "a b"] {
        assert!(super::actions_in(state, bad).is_err(), "{bad}");
    }
}

#[test]
#[trace("FR-079-AC-18")]
fn record_creates_the_directory_of_the_actions_file() {
    let dir = tempfile::tempdir().expect("dir");
    let declared = note(dir.path(), ROWS);
    let list = dir.path().join("a").join("b").join("actions.jsonl");
    obligations::record(&declared, &list, "wake", at("2026-12-24T10:00:00Z")).expect("record");
    let report = obligations::check(&declared, Some(&list), at("2026-12-24T10:10:00Z"), None)
        .expect("check");
    assert!(done(&report, "wake"));
}
