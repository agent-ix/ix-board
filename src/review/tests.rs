// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{cell::RefCell, collections::BTreeMap};

use chrono::{DateTime, Utc};
use clap::{CommandFactory, Parser};
use ix_trace_rs::trace;

use super::{
    Code, Command,
    diff::Diff,
    post::{Batch, PostRequest, check_ticket_key, plan, post_all},
    ready::{ReadyRequest, Reason, Required, RequiredBy, Requirements, evaluate, merge_ready},
    record::{
        self, Binding, Check, Confidence, Disposition, DispositionData, Finding, Outcome,
        Provenance, ReviewData, Role, ScopeUnit, Severity, TraceBinding,
    },
    sr_file::SrFile,
};
use crate::MarkerComment;
use crate::fleet::github::MarkdownFile;
use crate::plan::document::{Change, Plan, Radius, Risk, Status};
use crate::program_registry::Programs;
use crate::program_review::ProgramScope;
use crate::program_store::BrokenRecord;
use crate::tracker::{GraphQl, LabelChange, LinearTracker, ReviewCommentBinding, Ticket, Tracker};

#[path = "post_reads_tests.rs"]
mod post_reads;

fn head(c: char) -> String {
    c.to_string().repeat(40)
}

fn provenance() -> Provenance {
    Provenance {
        repo: "example-org/example-repo".into(),
        visibility: "private".into(),
        quoin: "1.2.3".into(),
        module: "spec-artifacts-process@v1.0.0".into(),
        model: "model-x".into(),
        run: "run-1".into(),
    }
}

fn review_request(method: &str, at: char) -> PostRequest {
    PostRequest {
        ticket: "EX-7".into(),
        pr: "example-repo#42".into(),
        method: method.into(),
        head: head(at),
        lang: Some("rust".into()),
        provenance: provenance(),
        first_id: None,
        round: None,
        mergeable: None,
    }
}

fn round_request(method: &str, at: char, round: u64, mergeable: bool) -> PostRequest {
    PostRequest {
        lang: None,
        round: Some(round),
        mergeable: Some(mergeable),
        ..review_request(method, at)
    }
}

fn finding(fnd: &str, severity: Severity) -> Finding {
    Finding {
        fnd: fnd.into(),
        severity,
        confidence: Confidence::High,
        method: "code-review".into(),
        check: Check::CodeBug,
        artifact_id: "FR-001-AC-1".into(),
        related_ids: vec![],
        path: "src/lib.rs".into(),
        lines: "10-12".into(),
        excerpt: "The widget is counted once.".into(),
        finding: format!("{fnd}: the counter is incremented twice when the cache is cold."),
        outside_diff_failure: None,
        test_id: None,
        claimed_ac: None,
        correct_ac: None,
    }
}

fn data(findings: Vec<Finding>) -> ReviewData {
    ReviewData {
        clean: findings.is_empty(),
        scope: vec![ScopeUnit {
            id: "FR-001-AC-1".into(),
            path: "spec/functional/FR-001-widgets.md".into(),
            role: Role::Examined,
            excerpt: "The widget is counted once.".into(),
        }],
        findings,
        bindings: vec![],
    }
}

fn yaml_block<T: serde::Serialize>(value: &T) -> String {
    format!("```yaml\n{}```\n", serde_yaml::to_string(value).unwrap())
}

fn table(rows: &[(&str, &str)]) -> String {
    let mut text = String::from("| ID | Severity | Summary | Refs |\n| --- | --- | --- | --- |\n");
    for (fnd, severity) in rows {
        text.push_str(&format!(
            "| {fnd} | {severity} | {fnd} summary | src/lib.rs:10 |\n"
        ));
    }
    text
}

fn placeholder() -> String {
    table(&[]) + "| FND-001 | low | No findings (placeholder) | - |\n"
}

fn sr(id: &str, findings_table: &str, review: &ReviewData, extra: &str) -> SrFile {
    SrFile::parse(&format!(
        "---\nid: {id}\ntitle: \"code review\"\ntype: SpecReview\nanalysis: code-review\n---\n\n## Summary\n\nTicket: EX-7. Methods: code-review, because the change is local.\n\n## Findings\n\n{findings_table}\n## Review data\n\n{}\n{extra}",
        yaml_block(review)
    ))
    .unwrap()
}

fn with_findings(id: &str, findings: Vec<Finding>) -> SrFile {
    let rows: Vec<(&str, &str)> = findings
        .iter()
        .map(|f| (f.fnd.as_str(), f.severity.as_str()))
        .collect();
    sr(id, &table(&rows), &data(findings.clone()), "")
}

fn clean(id: &str) -> SrFile {
    sr(id, &placeholder(), &data(vec![]), "")
}

fn comment(id: &str, minute: u32, body: &str) -> MarkerComment {
    MarkerComment {
        id: Some(id.into()),
        created_at: Some(format!("2026-01-01T00:{minute:02}:00Z")),
        body: body.into(),
    }
}

/// An in-memory tracker that records every call.
#[derive(Default)]
struct Fake {
    comments: RefCell<Vec<MarkerComment>>,
    labels: RefCell<Vec<String>>,
    calls: RefCell<Vec<&'static str>>,
    mangle: bool,
    /// A comment another reviewer posts while this one posts: (minute, body).
    race: RefCell<Option<(u32, String)>>,
    /// The identifier the tracker resolves every key to.
    identifier: Option<String>,
    /// Make every ticket read fail.
    down: bool,
    /// The Markdown files of the repository's `spec/`.
    files: Vec<MarkdownFile>,
    /// Make every read of them fail.
    github_down: bool,
    /// The repository and commit of each read of them.
    reads: RefCell<Vec<String>>,
    /// The program documents the relay holds.
    programs: Programs,
    /// Make every read of them fail.
    relay_down: bool,
    /// How many times they were read.
    program_reads: RefCell<usize>,
    /// The issue and comment ids the local evidence was given.
    kept: RefCell<Vec<(String, Vec<String>)>>,
}

impl Tracker for Fake {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        self.calls.borrow_mut().push("ticket");
        if self.down {
            return Err("tracker unavailable".into());
        }
        Ok(Ticket {
            id: "issue-1".into(),
            identifier: self
                .identifier
                .clone()
                .unwrap_or_else(|| key.to_ascii_uppercase()),
            team_id: "team-1".into(),
            labels: self.labels.borrow().clone(),
            comments: self.comments.borrow().clone(),
        })
    }
    fn post_comment(&self, _: &str, body: &str) -> Result<String, String> {
        self.calls.borrow_mut().push("post");
        let mut comments = self.comments.borrow_mut();
        if let Some((minute, body)) = self.race.borrow_mut().take() {
            comments.push(comment("race", minute, &body));
        }
        let id = format!("c{}", comments.len() + 1);
        let minute = u32::try_from(comments.len()).unwrap() + 1;
        comments.push(comment(&id, minute, body));
        Ok(id)
    }
    fn review_changes(
        &self,
        _: &str,
        _: Option<DateTime<Utc>>,
    ) -> Result<Vec<MarkerComment>, String> {
        self.calls.borrow_mut().push("changes");
        let mut comments = self.comments.borrow().clone();
        if self.mangle {
            for comment in &mut comments {
                comment.body = comment.body.replacen("+++ [reviewer data]", "---", 1);
            }
        }
        Ok(comments)
    }
    fn comment_body(&self, id: &str) -> Result<String, String> {
        Err(format!(
            "comment {id} is listed and needs no read of its own"
        ))
    }
    fn ensure_label(&self, _: &Ticket, name: &str) -> Result<LabelChange, String> {
        self.calls.borrow_mut().push("label");
        let mut labels = self.labels.borrow_mut();
        if labels.iter().any(|l| l == name) {
            Ok(LabelChange::Present)
        } else {
            labels.push(name.into());
            Ok(LabelChange::Added)
        }
    }
    fn remove_label(&self, _: &Ticket, name: &str) -> Result<(), String> {
        self.calls.borrow_mut().push("unlabel");
        self.labels.borrow_mut().retain(|label| label != name);
        Ok(())
    }
}

struct Lines(BTreeMap<(String, String), Result<(u64, u64), String>>);

impl Diff for Lines {
    fn numstat(&self, from: &str, to: &str) -> Result<(u64, u64), String> {
        self.0
            .get(&(from.to_owned(), to.to_owned()))
            .cloned()
            .unwrap_or_else(|| Err("unknown commits".into()))
    }
}

fn no_diff() -> Lines {
    Lines(BTreeMap::new())
}

fn refused(result: Result<impl std::fmt::Debug, super::ReviewError>, code: Code, text: &str) {
    let error = result.expect_err("refused");
    assert_eq!(error.code, code, "{}", error.message);
    assert!(
        error.message.contains(text),
        "{:?} does not contain {text:?}",
        error.message
    );
}

/// Post one record.
fn post(
    request: &PostRequest,
    file: &SrFile,
    tracker: &dyn Tracker,
) -> Result<super::Posted, super::ReviewError> {
    let Batch { mut results, .. } = post_all(&[(request, file)], tracker)?;
    assert_eq!(results.len(), 1);
    results.remove(0)
}

/// Post a review into the fake through the real command path.
fn posted(fake: &Fake, request: &PostRequest, file: &SrFile) -> super::Posted {
    post(request, file, fake).expect("posted")
}

fn dispositions_sr(id: &str, round: u64, data: &DispositionData, new_table: &str) -> SrFile {
    let base = with_findings(
        id,
        vec![
            finding("FND-001", Severity::High),
            finding("FND-002", Severity::Medium),
        ],
    );
    let mut text = base.text.clone();
    text.push_str(&format!(
        "\n## Dispositions (round {round})\n\n{}\n",
        yaml_block(data)
    ));
    if !new_table.is_empty() {
        text.push_str(&format!(
            "\n## New findings (disposition pass {round})\n\n{new_table}\n"
        ));
    }
    SrFile::parse(&text).unwrap()
}

fn fixed(fnd: &str) -> Disposition {
    Disposition {
        fnd: fnd.into(),
        outcome: Outcome::Fixed,
        after_excerpt: Some("The widget is counted once, on the warm path too.".into()),
        reason: None,
    }
}

fn open(fnd: &str) -> Disposition {
    Disposition {
        fnd: fnd.into(),
        outcome: Outcome::StillOpen,
        after_excerpt: None,
        reason: Some("the cold path still increments twice".into()),
    }
}

fn two_findings() -> Vec<Finding> {
    vec![
        finding("FND-001", Severity::High),
        finding("FND-002", Severity::Medium),
    ]
}

#[test]
#[trace("FR-066-AC-1")]
fn review_data_that_breaks_a_record_rule_is_refused() {
    let mut clean_lie = data(two_findings());
    clean_lie.clean = true;
    let file = sr(
        "SR-001",
        &table(&[("FND-001", "high"), ("FND-002", "medium")]),
        &clean_lie,
        "",
    );
    refused(
        plan(&review_request("code-review", 'a'), &file, &[]),
        Code::Invalid,
        "clean",
    );

    let file = sr(
        "SR-001",
        &table(&[("FND-001", "high")]),
        &data(two_findings()),
        "",
    );
    refused(
        plan(&review_request("code-review", 'a'), &file, &[]),
        Code::Invalid,
        "lists",
    );

    let file = sr(
        "SR-001",
        &table(&[("FND-001", "medium"), ("FND-002", "medium")]),
        &data(two_findings()),
        "",
    );
    refused(
        plan(&review_request("code-review", 'a'), &file, &[]),
        Code::Invalid,
        "FND-001 is medium",
    );

    let low = vec![finding("FND-001", Severity::Low)];
    refused(
        plan(
            &review_request("code-review", 'a'),
            &with_findings("SR-001", low),
            &[],
        ),
        Code::Invalid,
        "high or medium",
    );

    let mut trace = finding("FND-001", Severity::Medium);
    trace.check = Check::Trace;
    trace.test_id = Some("tc_1".into());
    refused(
        plan(
            &review_request("code-review", 'a'),
            &with_findings("SR-001", vec![trace]),
            &[],
        ),
        Code::Invalid,
        "claimed_ac",
    );

    let mut long = finding("FND-001", Severity::High);
    long.excerpt = "x".repeat(601);
    refused(
        plan(
            &review_request("code-review", 'a'),
            &with_findings("SR-001", vec![long]),
            &[],
        ),
        Code::Invalid,
        "600",
    );

    let mut empty = finding("FND-001", Severity::High);
    empty.path = " ".into();
    refused(
        plan(
            &review_request("code-review", 'a'),
            &with_findings("SR-001", vec![empty]),
            &[],
        ),
        Code::Invalid,
        "path is empty",
    );

    let mut bound = data(vec![]);
    bound.bindings = vec![Binding {
        test_id: "tc_2".into(),
        ac_id: "FR-001-AC-1".into(),
        trace: TraceBinding::Wrong,
    }];
    refused(
        plan(
            &review_request("code-review", 'a'),
            &sr("SR-001", &placeholder(), &bound, ""),
            &[],
        ),
        Code::Invalid,
        "no trace finding",
    );

    let mut no_data = clean("SR-001").text;
    no_data = no_data.replace("## Review data", "## Other");
    refused(
        plan(
            &review_request("code-review", 'a'),
            &SrFile::parse(&no_data).unwrap(),
            &[],
        ),
        Code::Invalid,
        "## Review data",
    );

    let unknown = clean("SR-001")
        .text
        .replace("bindings: []", "bindings: []\nverdict: ok");
    refused(
        plan(
            &review_request("code-review", 'a'),
            &SrFile::parse(&unknown).unwrap(),
            &[],
        ),
        Code::Invalid,
        "verdict",
    );

    assert!(SrFile::parse("---\nid: SR-001\ntype: FR\n---\n").is_err());
}

#[test]
#[trace("FR-066-AC-2")]
fn review_id_is_the_highest_on_the_ticket_plus_one_and_gaps_stay() {
    let fake = Fake::default();
    let first = posted(&fake, &review_request("code-review", 'a'), &clean("SR-999"));
    assert_eq!(first.sr_id, "SR-001");
    assert!(first.sr_file_text.is_some());
    let text = first.sr_file_text.unwrap();
    assert!(text.starts_with("---\nid: SR-001\ntitle:"), "{text}");
    assert_eq!(SrFile::parse(&text).unwrap().id, "SR-001");

    // A gap: another PR's records hold SR-002 and a dispositions record SR-007.
    let other = |id: &str, kind: &str| {
        format!(
            "<!-- {kind} repo=example-org/other id={id} method=code-review pr=other#1 head={} run=r -->",
            head('b')
        )
    };
    fake.comments.borrow_mut().extend([
        comment("x1", 30, &other("SR-002", "reviewer")),
        comment("x2", 31, &other("SR-007", "reviewer-dispositions")),
    ]);
    let next = posted(
        &fake,
        &review_request("gap-analysis", 'a'),
        &clean("SR-008"),
    );
    assert_eq!(next.sr_id, "SR-008");
    assert!(next.sr_file_text.is_none());

    let mut ranged = review_request("spec-review/integrity", 'a');
    ranged.first_id = Some(40);
    assert_eq!(posted(&fake, &ranged, &clean("SR-040")).sr_id, "SR-040");
    assert_eq!(
        posted(&fake, &review_request("rust-review", 'a'), &clean("SR-1")).sr_id,
        "SR-041"
    );
}

#[test]
#[trace("FR-066-AC-3")]
fn review_comment_has_the_reviewer_layout_and_reads_back_as_sent() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    let body = fake.comments.borrow()[0].body.clone();
    let mut lines = body.lines();
    let marker = lines.next().unwrap();
    assert_eq!(
        marker,
        format!(
            "<!-- reviewer repo=example-org/example-repo visibility=private quoin=1.2.3 module=spec-artifacts-process@v1.0.0 id=SR-001 method=code-review lang=rust pr=example-repo#42 head={} model=model-x run=run-1 -->",
            head('a')
        )
    );
    let (kind, fields) = crate::retro::metrics::marker_fields(marker).unwrap();
    assert_eq!(kind, "reviewer");
    assert_eq!(fields.len(), 11);
    assert_eq!(
        lines.find(|l| !l.trim().is_empty()),
        Some("**SR-001 · #42 · FAIL**")
    );
    assert!(body.contains("| FND | Severity | Check | Summary |\n| --- | --- | --- | --- |\n| FND-001 | high | code-bug | FND-001 summary |"));
    assert!(body.contains("Ticket: EX-7. Methods: code-review"));
    assert!(body.contains("+++ [reviewer data]\n\n```yaml\n"));
    assert!(body.ends_with("```\n\n+++"));
    assert!(!body.lines().any(|l| l.trim() == "---"));
    let read: ReviewData = record::data_block(&body).unwrap();
    assert_eq!(read, data(two_findings()));
    let records = record::read(&fake.comments.borrow());
    assert_eq!(records.reviews.len(), 1);
    assert!(records.invalid.is_empty());

    let clean_fake = Fake::default();
    posted(
        &clean_fake,
        &review_request("code-review", 'a'),
        &clean("SR-001"),
    );
    let body = clean_fake.comments.borrow()[0].body.clone();
    assert!(body.contains("**SR-001 · #42 · PASS**"));
    assert!(!body.contains("| FND |"));
    assert!(body.contains("clean: true") && body.contains("findings: []"));

    let mut ticks = finding("FND-001", Severity::High);
    ticks.excerpt = "```yaml\nkey: value\n```".into();
    let p = plan(
        &review_request("code-review", 'a'),
        &with_findings("SR-001", vec![ticks.clone()]),
        &[],
    )
    .unwrap();
    assert!(p.body.contains("````yaml\n"));
    let read: ReviewData = record::data_block(&p.body).unwrap();
    assert_eq!(read.findings[0].excerpt, ticks.excerpt);

    for prose in ["a\n---\nb", "+++ [more]", "```yaml\nx: 1\n```"] {
        let text = clean("SR-001").text.replace("Ticket: EX-7.", prose);
        refused(
            plan(
                &review_request("code-review", 'a'),
                &SrFile::parse(&text).unwrap(),
                &[],
            ),
            Code::Invalid,
            "reserves",
        );
    }
    let mut short = review_request("code-review", 'a');
    short.head = "abc123".into();
    refused(plan(&short, &clean("SR-001"), &[]), Code::Invalid, "full");
    let mut spaced = review_request("code-review", 'a');
    spaced.provenance.model = "model x".into();
    refused(plan(&spaced, &clean("SR-001"), &[]), Code::Invalid, "model");
}

#[test]
#[trace("FR-066-AC-3")]
fn records_in_the_hand_written_layout_read_with_the_same_types() {
    let body = format!(
        "<!-- reviewer repo=example-org/example-repo visibility=private quoin=1 module=m@1 id=SR-014 method=code-review lang=py pr=example-repo#42 head={} model=m run=r -->\n\n**SR-014 · #42 · FAIL**\n\n| FND | Severity | Check | Summary |\n| --- | --- | --- | --- |\n| FND-001 | high | soundness | Case-sensitive match |\n\n+++ [reviewer data]\n\n```yaml\nclean: false\nscope:\n  - {{id: FR-001-AC-1, path: \"spec/a.md\", role: examined, excerpt: \"x\"}}\nfindings:\n  - fnd: FND-001\n    severity: high\n    confidence: high\n    method: code-review\n    check: soundness\n    artifact_id: FR-001-AC-1\n    related_ids: []\n    path: src/a.py\n    lines: \"32\"\n    excerpt: |-\n      x\n    finding: \"A lowercase name never matches.\"\nbindings: []\n```\n\n+++",
        head('a')
    );
    let records = record::read(&[comment("c1", 1, &body)]);
    assert!(records.invalid.is_empty(), "{:?}", records.invalid);
    assert_eq!(records.reviews[0].data.findings[0].check, Check::Soundness);
    assert_eq!(records.max_sr, Some(14));
}

#[test]
#[trace("FR-066-AC-4")]
fn a_second_record_for_the_same_method_or_round_is_refused_and_nothing_is_posted() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    let before = fake.calls.borrow().iter().filter(|c| **c == "post").count();

    let error = post(&review_request("code-review", 'a'), &clean("SR-001"), &fake).unwrap_err();
    assert_eq!(
        (error.code, error.sr_id.as_deref()),
        (Code::Duplicate, Some("SR-001"))
    );
    let error = post(&review_request("code-review", 'b'), &clean("SR-001"), &fake).unwrap_err();
    assert_eq!(
        (error.code, error.sr_id.as_deref()),
        (Code::AlreadyReviewed, Some("SR-001"))
    );

    let round1 = DispositionData {
        dispositions: vec![fixed("FND-001"), open("FND-002")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("code-review", 'b', 1, false),
        &dispositions_sr("SR-001", 1, &round1, ""),
    );
    let error = post(
        &round_request("code-review", 'b', 1, false),
        &dispositions_sr("SR-001", 1, &round1, ""),
        &fake,
    )
    .unwrap_err();
    assert_eq!(error.code, Code::Duplicate);
    let skipped = DispositionData {
        dispositions: vec![fixed("FND-002")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("code-review", 'c', 3, true),
        &dispositions_sr("SR-001", 3, &skipped, ""),
    );
    refused(
        post(
            &round_request("code-review", 'c', 2, true),
            &dispositions_sr("SR-001", 2, &skipped, ""),
            &fake,
        ),
        Code::Round,
        "not above",
    );
    let after = fake.calls.borrow().iter().filter(|c| **c == "post").count();
    assert_eq!(after, before + 2);
}

#[test]
#[trace("FR-066-AC-5")]
fn a_disposition_round_disposes_exactly_the_open_findings() {
    let fake = Fake::default();
    let none = DispositionData {
        dispositions: vec![],
        new_findings: vec![],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, true),
            &dispositions_sr("SR-001", 1, &none, ""),
            &fake,
        ),
        Code::NoReview,
        "no reviewer record",
    );
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );

    refused(
        post(
            &round_request("code-review", 'b', 1, true),
            &dispositions_sr("SR-002", 1, &none, ""),
            &fake,
        ),
        Code::Invalid,
        "SR file id",
    );
    let partial = DispositionData {
        dispositions: vec![fixed("FND-001")],
        new_findings: vec![],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, true),
            &dispositions_sr("SR-001", 1, &partial, ""),
            &fake,
        ),
        Code::Invalid,
        "open findings",
    );
    let mut bare = fixed("FND-002");
    bare.after_excerpt = None;
    let unexcerpted = DispositionData {
        dispositions: vec![fixed("FND-001"), bare],
        new_findings: vec![],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, true),
            &dispositions_sr("SR-001", 1, &unexcerpted, ""),
            &fake,
        ),
        Code::Invalid,
        "after_excerpt",
    );
    let mut reasonless = open("FND-002");
    reasonless.reason = None;
    let unreasoned = DispositionData {
        dispositions: vec![fixed("FND-001"), reasonless],
        new_findings: vec![],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, false),
            &dispositions_sr("SR-001", 1, &unreasoned, ""),
            &fake,
        ),
        Code::Invalid,
        "reason",
    );
    let still = DispositionData {
        dispositions: vec![fixed("FND-001"), open("FND-002")],
        new_findings: vec![finding("FND-003", Severity::Medium)],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, true),
            &dispositions_sr("SR-001", 1, &still, &table(&[("FND-003", "medium")])),
            &fake,
        ),
        Code::Invalid,
        "--mergeable yes",
    );
    refused(
        post(
            &round_request("code-review", 'b', 1, false),
            &dispositions_sr("SR-001", 1, &still, &table(&[("FND-004", "medium")])),
            &fake,
        ),
        Code::Invalid,
        "lists",
    );
    let reused = DispositionData {
        dispositions: vec![fixed("FND-001"), open("FND-002")],
        new_findings: vec![finding("FND-001", Severity::Medium)],
    };
    refused(
        post(
            &round_request("code-review", 'b', 1, false),
            &dispositions_sr("SR-001", 1, &reused, &table(&[("FND-001", "medium")])),
            &fake,
        ),
        Code::Invalid,
        "repeats",
    );

    let round1 = posted(
        &fake,
        &round_request("code-review", 'b', 1, false),
        &dispositions_sr("SR-001", 1, &still, &table(&[("FND-003", "medium")])),
    );
    assert_eq!((round1.sr_id.as_str(), round1.round), ("SR-001", Some(1)));
    let body = fake.comments.borrow().last().unwrap().body.clone();
    assert!(body.starts_with(&format!(
        "<!-- reviewer-dispositions repo=example-org/example-repo visibility=private quoin=1.2.3 module=spec-artifacts-process@v1.0.0 id=SR-001 pr=example-repo#42 round=1 head={} mergeable=no model=model-x run=run-1 -->\n\n**SR-001 · #42 · FAIL**",
        head('b')
    )));
    assert!(body.contains("| FND-001 | fixed | - |"));
    assert!(body.contains("| FND-002 | still-open | the cold path still increments twice |"));
    assert!(body.contains("new_findings:"));

    // Round 2 needs FND-002 (still-open) and FND-003 (no outcome), nothing else.
    let round2 = DispositionData {
        dispositions: vec![fixed("FND-002"), fixed("FND-003")],
        new_findings: vec![],
    };
    let done = posted(
        &fake,
        &round_request("code-review", 'c', 2, true),
        &dispositions_sr("SR-001", 2, &round2, ""),
    );
    assert_eq!(done.kind, super::Kind::ReviewerDispositions);
    assert!(
        fake.comments
            .borrow()
            .last()
            .unwrap()
            .body
            .contains("· PASS**")
    );
}

#[test]
#[trace("FR-066-AC-6")]
fn github_targets_are_refused_before_any_tracker_call() {
    for key in [
        "https://github.com/example-org/example-repo/issues/3",
        "example-org/example-repo#3",
        "example-repo#3",
        "github:EX-7",
    ] {
        let fake = Fake::default();
        let mut request = review_request("code-review", 'a');
        request.ticket = key.into();
        refused(
            post(&request, &clean("SR-001"), &fake),
            Code::GithubTarget,
            "GitHub",
        );
        let ready = ReadyRequest {
            ticket: key.into(),
            pr: "example-repo#42".into(),
            head: head('a'),
            requirements: Requirements::default(),
        };
        refused(
            merge_ready(&ready, &fake, &no_diff()),
            Code::GithubTarget,
            "GitHub",
        );
        assert!(fake.calls.borrow().is_empty());
    }
    refused(check_ticket_key("EX7"), Code::Invalid, "TEAM-n");
    assert!(check_ticket_key("EX-7").is_ok());
}

#[test]
#[trace("FR-066-AC-7")]
fn a_post_labels_the_ticket_reads_back_and_reports_json() {
    let fake = Fake::default();
    let result = posted(&fake, &review_request("code-review", 'a'), &clean("SR-001"));
    assert_eq!(*fake.calls.borrow(), ["ticket", "post", "changes", "label"]);
    let json = serde_json::to_value(&result).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "ticket": "EX-7", "kind": "reviewer", "sr_id": "SR-001", "comment_id": "c1",
            "pr": "example-repo#42", "head": head('a'), "label": "added",
            "read_back": "passed", "sr_file_id_updated": false, "outcome": "posted"
        })
    );
    let again = posted(
        &fake,
        &review_request("gap-analysis", 'a'),
        &clean("SR-002"),
    );
    assert_eq!(again.label, LabelChange::Present);

    let mangled = Fake {
        mangle: true,
        ..Fake::default()
    };
    let error = post(
        &review_request("code-review", 'a'),
        &clean("SR-001"),
        &mangled,
    )
    .unwrap_err();
    assert_eq!(error.code, Code::ReadBack);
    assert_eq!(error.comment_id.as_deref(), Some("c1"));
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

fn help(name: &str) -> String {
    Cli::command()
        .find_subcommand_mut(name)
        .unwrap()
        .render_long_help()
        .to_string()
}

#[test]
#[trace("FR-066-AC-8")]
fn post_help_names_inputs_sections_refusals_and_output() {
    let text = help("post");
    for word in [
        "--ticket",
        "--pr",
        "--method",
        "--head",
        "--file",
        "--repo",
        "--lang",
        "--model",
        "--run",
        "--round",
        "--mergeable",
        "--first-id",
        "## Review data",
        "## Dispositions (round N)",
        "## New findings (disposition pass N)",
        "duplicate",
        "GitHub",
        "sr_id",
        "comment_id",
        "read_back",
        "earliest reviewer record",
        "6  post: posted, SR id collision",
        "7  post: posted, SR file id not written",
        "3  post: invalid input, nothing posted",
    ] {
        assert!(text.contains(word), "post help lacks {word}");
    }
}

#[test]
#[trace("FR-067-AC-6")]
fn merge_ready_help_names_inputs_rule_reasons_and_exits() {
    let text = help("merge-ready");
    for word in [
        "--ticket",
        "--pr",
        "--head",
        "--method",
        "--repo-dir",
        "no_review_record",
        "method_not_reviewed",
        "invalid_record",
        "artifact_without_dispositions",
        "finding_open",
        "head_not_covered",
        "collision loser",
        "sr_id_lost",
        "unbound_dispositions",
        "step of the chain that covers --head",
        "exit=0",
        "--pack",
        "IX_BOARD_FLOW_PACK",
        "required_from",
        "assurance_profile",
        "1  post: -                                   merge-ready: not ready",
    ] {
        assert!(text.contains(word), "merge-ready help lacks {word}");
    }
}

fn ready_request(at: char, methods: &[&str]) -> ReadyRequest {
    ReadyRequest {
        ticket: "EX-7".into(),
        pr: "example-repo#42".into(),
        head: head(at),
        requirements: Requirements {
            methods: methods
                .iter()
                .map(|method| Required {
                    method: (*method).to_owned(),
                    from: RequiredBy::Flag,
                })
                .collect(),
            ..Requirements::default()
        },
    }
}

fn judge(fake: &Fake, request: &ReadyRequest, diff: &dyn Diff) -> super::Readiness {
    evaluate(
        request,
        "EX-7",
        &record::read(&fake.comments.borrow()),
        diff,
    )
    .unwrap()
}

fn lead(fake: &Fake, kind: &str, from: char, to: char, extra: &str) {
    let mut comments = fake.comments.borrow_mut();
    let n = comments.len() + 1;
    comments.push(comment(
        &format!("l{n}"),
        u32::try_from(n).unwrap() + 20,
        &format!(
            "<!-- lead-record repo=example-org/example-repo pr=example-repo#42 kind={kind} from={} head={} {extra} -->",
            head(from),
            head(to)
        ),
    ));
}

#[test]
#[trace("FR-067-AC-1")]
fn missing_methods_invalid_records_and_other_prs_are_judged_per_pr() {
    let fake = Fake::default();
    let none = judge(&fake, &ready_request('a', &[]), &no_diff());
    assert!(!none.ready);
    assert_eq!(none.reasons, [Reason::NoReviewRecord]);

    let mut other = review_request("code-review", 'a');
    other.pr = "example-repo#43".into();
    posted(&fake, &other, &with_findings("SR-001", two_findings()));
    posted(&fake, &review_request("code-review", 'a'), &clean("SR-002"));
    let result = judge(
        &fake,
        &ready_request('a', &["code-review", "gap-analysis"]),
        &no_diff(),
    );
    assert_eq!(
        result.reasons,
        [Reason::MethodNotReviewed {
            method: "gap-analysis".into(),
            reviewed_head: None,
        }]
    );
    let broken = format!(
        "<!-- reviewer repo=example-org/example-repo id=SR-003 method=gap-analysis pr=example-repo#42 head={} run=r -->\n\nno data",
        head('a')
    );
    fake.comments.borrow_mut().push(comment("bad", 50, &broken));
    let result = judge(&fake, &ready_request('a', &["code-review"]), &no_diff());
    assert!(matches!(
        result.reasons.as_slice(),
        [Reason::InvalidRecord { comment_id, .. }] if comment_id == "bad"
    ));
}

#[test]
#[trace("FR-067-AC-2")]
fn an_artifact_with_findings_needs_a_dispositions_record() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    posted(
        &fake,
        &review_request("gap-analysis", 'a'),
        &clean("SR-002"),
    );
    let result = judge(&fake, &ready_request('a', &[]), &no_diff());
    assert!(
        result
            .reasons
            .contains(&Reason::ArtifactWithoutDispositions {
                sr: "SR-001".into()
            })
    );
    assert!(
        !result
            .reasons
            .iter()
            .any(|r| matches!(r, Reason::ArtifactWithoutDispositions { sr } if sr == "SR-002"))
    );
}

#[test]
#[trace("FR-1685-AC-7")]
fn historical_latest_round_retains_findings_despite_a_lead_final_fix_record() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    let round1 = DispositionData {
        dispositions: vec![fixed("FND-001"), open("FND-002")],
        new_findings: vec![finding("FND-003", Severity::Medium)],
    };
    posted(
        &fake,
        &round_request("code-review", 'b', 1, false),
        &dispositions_sr("SR-001", 1, &round1, &table(&[("FND-003", "medium")])),
    );
    let result = judge(&fake, &ready_request('b', &[]), &no_diff());
    assert_eq!(
        result.reasons,
        [
            Reason::FindingOpen {
                sr: "SR-001".into(),
                fnd: "FND-002".into(),
                latest: Some(Outcome::StillOpen)
            },
            Reason::FindingOpen {
                sr: "SR-001".into(),
                fnd: "FND-003".into(),
                latest: None
            },
        ]
    );
    let round2 = DispositionData {
        dispositions: vec![fixed("FND-002"), open("FND-003")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("code-review", 'c', 2, false),
        &dispositions_sr("SR-001", 2, &round2, ""),
    );
    lead(&fake, "final-fix", 'c', 'd', "fnd=SR-001/FND-003");
    let diff = Lines(BTreeMap::from([((head('c'), head('d')), Ok((1, 1)))]));
    let result = judge(&fake, &ready_request('d', &[]), &diff);
    assert!(!result.ready, "{:?}", result.reasons);
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r,Reason::FindingOpen{fnd,..} if fnd=="FND-003"))
    );
    assert_eq!(result.reviewed_head.as_deref(), Some(head('c').as_str()));
    assert_eq!(result.artifacts[0].rounds, [1, 2]);
}

#[test]
#[trace("FR-1685-AC-7")]
fn historical_rebases_and_one_line_fixes_cannot_authorize_another_head() {
    let fake = Fake::default();
    posted(&fake, &review_request("code-review", 'a'), &clean("SR-001"));
    let diff = Lines(BTreeMap::from([
        ((head('b'), head('c')), Ok((1, 1))),
        ((head('a'), head('e')), Ok((2, 0))),
    ]));
    assert!(judge(&fake, &ready_request('a', &[]), &diff).ready);
    lead(&fake, "rebase", 'a', 'b', "exit=0");
    lead(&fake, "final-fix", 'b', 'c', "fnd=SR-001/FND-001");
    lead(&fake, "rebase", 'a', 'd', "exit=1");
    lead(&fake, "final-fix", 'a', 'e', "fnd=SR-001/FND-001");
    lead(&fake, "final-fix", 'a', 'f', "fnd=SR-001/FND-001");
    assert!(!judge(&fake, &ready_request('c', &[]), &diff).ready);
    for (at, detail) in [
        ('d', "owner readback"),
        ('e', "owner readback"),
        ('f', "owner readback"),
        ('9', "owner readback"),
    ] {
        let result = judge(&fake, &ready_request(at, &[]), &diff);
        let [
            Reason::HeadNotCovered {
                reviewed_head,
                detail: why,
                ..
            },
        ] = result.reasons.as_slice()
        else {
            panic!("{at}: {:?}", result.reasons);
        };
        assert_eq!(reviewed_head, &head('a'));
        assert!(why.iter().any(|w| w.contains(detail)), "{at}: {why:?}");
    }
    // A later dispositions record moves the reviewed head; the old chain no longer starts there.
    let empty = DispositionData {
        dispositions: vec![],
        new_findings: vec![],
    };
    let mut text = clean("SR-001").text;
    text.push_str(&format!(
        "\n## Dispositions (round 1)\n\n{}\n",
        yaml_block(&empty)
    ));
    posted(
        &fake,
        &round_request("code-review", '7', 1, true),
        &SrFile::parse(&text).unwrap(),
    );
    let result = judge(&fake, &ready_request('c', &[]), &diff);
    assert!(
        matches!(result.reasons.as_slice(), [Reason::HeadNotCovered { reviewed_head, .. }] if *reviewed_head == head('7'))
    );
}

#[test]
#[trace("FR-067-AC-5")]
fn merge_ready_reports_json_and_the_ready_flag() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    let not_ready = merge_ready(&ready_request('a', &["code-review"]), &fake, &no_diff()).unwrap();
    let json = serde_json::to_value(&not_ready).unwrap();
    assert_eq!(json["ready"], false);
    assert_eq!(json["pr"], "example-repo#42");
    assert_eq!(
        json["reasons"][0],
        serde_json::json!({"reason": "artifact_without_dispositions", "sr": "SR-001"})
    );
    assert_eq!(
        json["reasons"][1],
        serde_json::json!({"reason": "finding_open", "sr": "SR-001", "fnd": "FND-001", "latest": null})
    );
    let round = DispositionData {
        dispositions: vec![fixed("FND-001"), fixed("FND-002")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("code-review", 'b', 1, true),
        &dispositions_sr("SR-001", 1, &round, ""),
    );
    let ready = merge_ready(&ready_request('b', &["code-review"]), &fake, &no_diff()).unwrap();
    let json = serde_json::to_value(&ready).unwrap();
    assert_eq!(json["ready"], true);
    assert_eq!(json["reasons"], serde_json::json!([]));
    assert_eq!(json["artifacts"][0]["mergeable"], true);
    let mut bad = ready_request('b', &[]);
    bad.head = "short".into();
    refused(merge_ready(&bad, &fake, &no_diff()), Code::Invalid, "full");
}

fn other_pr_review(method: &str) -> String {
    let mut request = review_request(method, 'a');
    request.pr = "example-repo#43".into();
    plan(&request, &with_findings("SR-001", two_findings()), &[])
        .unwrap()
        .body
}

#[test]
#[trace("FR-066-AC-9", "FR-067-AC-7")]
fn design_note_keeps_sr_ownership_without_binding_pr_evidence() {
    let marker = "<!-- reviewer repo=example-org/example-repo id=SR-001 method=design-note pr=none head=none model=test run=note-1 -->\n\nDesign prose.";
    let mut comments = recorded_review(Some('b'));
    let review_id = comments[0].id.clone().unwrap();
    comments.push(comment("later-note", 3, marker));
    let parsed = record::read(&comments);
    assert_eq!(parsed.losers["later-note"], review_id);
    assert_eq!(parsed.reviews.len(), 1);
    comments.pop();
    comments.push(comment("earlier-note", 0, marker));
    comments.push(comment(
        "higher-note",
        4,
        &marker.replace("SR-001", "SR-005"),
    ));
    let parsed = record::read(&comments);
    assert_eq!(parsed.max_sr, Some(5));
    assert_eq!(parsed.losers[&review_id], "earlier-note");
    assert!(parsed.reviews.is_empty());
    assert!(parsed.invalid.is_empty());
    assert_eq!(parsed.dispositions.len(), 1);
    assert!(record::candidates(&parsed, &parsed.dispositions[0]).is_empty());

    for (field, bad) in [
        (" pr=none", ""),
        ("pr=none", "pr=invalid"),
        ("pr=none", "pr=example-repo#42 pr=none"),
        (" head=none", ""),
        ("head=none", "head=wrong"),
        ("repo=example-org/example-repo", "repo=bad"),
        ("id=SR-001", "id=bad"),
        (" run=note-1", ""),
    ] {
        let parsed = record::read(&[comment("bad-note", 0, &marker.replace(field, bad))]);
        assert_eq!(parsed.invalid.len(), 1, "{field}");
        assert_eq!(parsed.invalid[0].missing_run, field.starts_with(" run="));
        assert!(parsed.reviews.is_empty());
    }
}

#[test]
#[trace("FR-066-AC-9", "FR-067-AC-7")]
fn the_first_record_owns_an_sr_id_and_a_same_method_loser_is_ignored() {
    let fake = Fake::default();
    // The same PR and method, posted concurrently at the same head, took SR-001 first.
    let winner = plan(
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
        &[],
    )
    .unwrap()
    .body;
    *fake.race.borrow_mut() = Some((0, winner));
    let lost = posted(&fake, &review_request("code-review", 'a'), &clean("SR-999"));
    assert_eq!(lost.outcome, super::PostOutcome::SrIdCollision);
    assert_eq!(lost.sr_id, "SR-001");
    assert_eq!(
        lost.collision,
        Some(super::Collision {
            winner_comment_id: "race".into(),
            loser_comment_id: lost.comment_id.clone(),
        })
    );
    assert!(
        lost.sr_file_text.is_none(),
        "a loser keeps the SR file's old id"
    );
    let records = record::read(&fake.comments.borrow());
    assert_eq!(records.reviews.len(), 1);
    assert_eq!(records.reviews[0].stamp.comment_id, "race");
    assert_eq!(
        records.losers.get(&lost.comment_id).map(String::as_str),
        Some("race")
    );
    // Running the post again meets the winner: that review already exists.
    refused(
        post(&review_request("code-review", 'a'), &clean("SR-001"), &fake),
        Code::Duplicate,
        "SR-001 already records code-review",
    );
    // merge-ready reads the winner (with findings), not the clean loser.
    let result = judge(&fake, &ready_request('a', &["code-review"]), &no_diff());
    assert_eq!(result.artifacts.len(), 1);
    assert_eq!(result.artifacts[0].comment_id, "race");
    assert_eq!(
        result.reasons[0],
        Reason::ArtifactWithoutDispositions {
            sr: "SR-001".into()
        }
    );
    assert_eq!(result.reasons.len(), 3, "FND-001 and FND-002 open");

    // The earlier record is told nothing: a later record with its id is the loser.
    let first = Fake::default();
    *first.race.borrow_mut() = Some((59, other_pr_review("code-review")));
    let kept = posted(
        &first,
        &review_request("code-review", 'a'),
        &clean("SR-999"),
    );
    assert_eq!(kept.outcome, super::PostOutcome::Posted);
    assert!(kept.collision.is_none());
    assert!(kept.sr_file_text.is_some());
}

#[test]
#[trace("FR-066-AC-9", "FR-067-AC-7")]
fn a_loser_of_another_pr_reposts_under_the_next_id_and_each_pr_binds_its_own() {
    let fake = Fake::default();
    *fake.race.borrow_mut() = Some((0, other_pr_review("code-review")));
    let file = with_findings("SR-001", two_findings());
    let lost = posted(&fake, &review_request("code-review", 'a'), &file);
    assert_eq!(lost.outcome, super::PostOutcome::SrIdCollision);
    // Until the re-post, PR 42 is not reviewed and its lost record is named.
    let result = judge(&fake, &ready_request('a', &["code-review"]), &no_diff());
    assert_eq!(
        result.reasons,
        [
            Reason::NoReviewRecord,
            Reason::MethodNotReviewed {
                method: "code-review".into(),
                reviewed_head: None,
            },
            Reason::SrIdLost {
                sr: "SR-001".into(),
                comment_id: lost.comment_id.clone(),
                winner_comment_id: "race".into(),
            },
        ]
    );
    let again = posted(&fake, &review_request("code-review", 'a'), &file);
    assert_eq!(
        (again.outcome, again.sr_id.as_str()),
        (super::PostOutcome::Posted, "SR-002")
    );
    let round = DispositionData {
        dispositions: vec![fixed("FND-001"), fixed("FND-002")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("code-review", 'b', 1, true),
        &dispositions_sr("SR-002", 1, &round, ""),
    );
    let mut theirs = round_request("code-review", 'b', 1, true);
    theirs.pr = "example-repo#43".into();
    posted(&fake, &theirs, &dispositions_sr("SR-001", 1, &round, ""));
    for pr in ["example-repo#42", "example-repo#43"] {
        let mut request = ready_request('b', &["code-review"]);
        request.pr = pr.into();
        let result = judge(&fake, &request, &no_diff());
        assert!(result.ready, "{pr}: {:?}", result.reasons);
        assert_eq!(result.artifacts[0].rounds, [1]);
    }
}

fn handwritten_dispositions(id: &str, pr: &str, minute: u32) -> MarkerComment {
    comment(
        id,
        minute,
        &format!(
            "<!-- reviewer-dispositions repo=example-org/example-repo id=SR-001 {pr}round=1 head={} mergeable=yes run=r -->\n\n```yaml\ndispositions:\n- fnd: FND-001\n  outcome: fixed\n  after_excerpt: x\n- fnd: FND-002\n  outcome: fixed\n  after_excerpt: x\n```",
            head('b')
        ),
    )
}

#[test]
#[trace("FR-067-AC-7", "FR-067-AC-8")]
fn a_dispositions_record_without_pr_on_a_shared_id_binds_to_nothing() {
    let fake = Fake::default();
    // The winner: PR 42's review with open findings, posted by the tool.
    let winner = posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    // A loser for PR 43, posted by hand with the same id, and its pr-less dispositions.
    fake.comments
        .borrow_mut()
        .push(comment("lost", 5, &other_pr_review("code-review")));
    fake.comments
        .borrow_mut()
        .push(handwritten_dispositions("plain", "", 10));
    let records = record::read(&fake.comments.borrow());
    let plain = records
        .dispositions
        .iter()
        .find(|d| d.stamp.comment_id == "plain")
        .unwrap();
    assert!(record::candidates(&records, plain).is_empty());
    let ours = judge(&fake, &ready_request('a', &[]), &no_diff());
    assert!(!ours.ready);
    assert_eq!(
        ours.reasons[0],
        Reason::ArtifactWithoutDispositions {
            sr: "SR-001".into()
        }
    );
    assert_eq!(ours.reasons.len(), 3, "FND-001 and FND-002 stay open");
    let mut theirs = ready_request('a', &[]);
    theirs.pr = "example-repo#43".into();
    assert!(
        judge(&fake, &theirs, &no_diff())
            .reasons
            .contains(&Reason::SrIdLost {
                sr: "SR-001".into(),
                comment_id: "lost".into(),
                winner_comment_id: winner.comment_id.clone(),
            })
    );
    // A dispositions record naming PR 43, which has no live review with that id, is unbound.
    fake.comments
        .borrow_mut()
        .push(handwritten_dispositions("stray", "pr=example-repo#43 ", 40));
    let theirs = judge(&fake, &theirs, &no_diff());
    assert!(theirs.reasons.contains(&Reason::UnboundDispositions {
        sr: "SR-001".into(),
        comment_id: "stray".into(),
    }));
}

#[test]
#[trace("FR-067-AC-8")]
fn a_lost_review_blocks_merge_ready_until_it_is_posted_again() {
    let fake = Fake::default();
    *fake.race.borrow_mut() = Some((0, review_body_for_42()));
    let for_43 = |method: &str, at: char| {
        let mut request = review_request(method, at);
        request.pr = "example-repo#43".into();
        request
    };
    let file = with_findings("SR-001", vec![finding("FND-001", Severity::High)]);
    let lost = posted(&fake, &for_43("code-review", 'a'), &file);
    assert_eq!(lost.outcome, super::PostOutcome::SrIdCollision);
    let gap = posted(&fake, &for_43("gap-analysis", 'a'), &clean("SR-999"));
    assert_eq!(gap.outcome, super::PostOutcome::Posted);
    let mut request = ready_request('a', &[]);
    request.pr = "example-repo#43".into();
    let result = judge(&fake, &request, &no_diff());
    assert_eq!(
        result.reasons,
        [Reason::SrIdLost {
            sr: "SR-001".into(),
            comment_id: lost.comment_id.clone(),
            winner_comment_id: "race".into(),
        }]
    );
    let again = posted(&fake, &for_43("code-review", 'a'), &file);
    assert_eq!(again.outcome, super::PostOutcome::Posted);
    let round = DispositionData {
        dispositions: vec![fixed("FND-001")],
        new_findings: vec![],
    };
    let mut disposed = round_request("code-review", 'b', 1, true);
    disposed.pr = "example-repo#43".into();
    posted(
        &fake,
        &disposed,
        &dispositions_sr(&again.sr_id, 1, &round, ""),
    );
    request.head = head('b');
    let result = judge(&fake, &request, &no_diff());
    assert!(result.ready, "{:?}", result.reasons);
}

fn review_body_for_42() -> String {
    plan(
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
        &[],
    )
    .unwrap()
    .body
}

struct Refuse;

impl Diff for Refuse {
    fn numstat(&self, from: &str, to: &str) -> Result<(u64, u64), String> {
        assert!(
            record::is_full_hash(from) && record::is_full_hash(to),
            "{from} {to}"
        );
        Err("not in this repository".into())
    }
}

#[test]
#[trace("FR-067-AC-4")]
fn option_shaped_commit_values_never_reach_git() {
    let fake = Fake::default();
    posted(&fake, &review_request("code-review", 'a'), &clean("SR-001"));
    fake.comments.borrow_mut().push(comment(
        "evil",
        40,
        &format!(
            "<!-- lead-record repo=example-org/example-repo pr=example-repo#42 kind=final-fix from={} head=--output=/x fnd=SR-001/FND-001 -->",
            head('a')
        ),
    ));
    let result = judge(&fake, &ready_request('b', &[]), &Refuse);
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r, Reason::InvalidRecord { comment_id, .. } if comment_id == "evil"))
    );
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r, Reason::HeadNotCovered { .. }))
    );
    let git = super::GitDiff(std::path::PathBuf::from("."));
    assert!(
        git.numstat("--output=/x", &head('a'))
            .unwrap_err()
            .contains("full commit")
    );
    assert!(
        git.numstat(&head('a'), "-p")
            .unwrap_err()
            .contains("full commit")
    );
}

#[test]
#[trace("FR-1685-AC-7")]
fn a_lead_final_fix_never_closes_a_finding() {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", vec![finding("FND-001", Severity::High)]),
    );
    let round = DispositionData {
        dispositions: vec![open("FND-001")],
        new_findings: vec![],
    };
    let mut text = with_findings("SR-001", vec![finding("FND-001", Severity::High)]).text;
    text.push_str(&format!(
        "\n## Dispositions (round 1)\n\n{}\n",
        yaml_block(&round)
    ));
    posted(
        &fake,
        &round_request("code-review", 'b', 1, false),
        &SrFile::parse(&text).unwrap(),
    );
    lead(&fake, "final-fix", 'b', 'c', "fnd=SR-001/FND-001");
    let diff = Lines(BTreeMap::from([((head('b'), head('c')), Ok((1, 1)))]));
    let at_reviewed = judge(&fake, &ready_request('b', &[]), &diff);
    assert_eq!(
        at_reviewed.reasons,
        [Reason::FindingOpen {
            sr: "SR-001".into(),
            fnd: "FND-001".into(),
            latest: Some(Outcome::StillOpen)
        }]
    );
    let moved = judge(&fake, &ready_request('c', &[]), &diff);
    assert!(!moved.ready);
    assert!(
        moved
            .reasons
            .iter()
            .any(|r| matches!(r, Reason::FindingOpen { .. }))
    );
}

/// A tracker handle the run tests lend to `run_with`.
struct Lent<'a>(&'a Fake);

impl Tracker for Lent<'_> {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        self.0.ticket(key)
    }
    fn post_comment(&self, issue: &str, body: &str) -> Result<String, String> {
        self.0.post_comment(issue, body)
    }
    fn review_changes(
        &self,
        issue: &str,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<MarkerComment>, String> {
        self.0.review_changes(issue, since)
    }
    fn comment_body(&self, id: &str) -> Result<String, String> {
        self.0.comment_body(id)
    }
    fn ensure_label(&self, ticket: &Ticket, name: &str) -> Result<LabelChange, String> {
        self.0.ensure_label(ticket, name)
    }
    fn remove_label(&self, ticket: &Ticket, name: &str) -> Result<(), String> {
        self.0.remove_label(ticket, name)
    }
}

fn run(fake: &Fake, args: &[&str]) -> (u8, serde_json::Value) {
    let tracker =
        || -> Result<Box<dyn Tracker + '_>, super::ReviewError> { Ok(Box::new(Lent(fake))) };
    let diff = |_: &std::path::Path| -> Box<dyn Diff> { Box::new(no_diff()) };
    let env = super::Env {
        tracker: &tracker,
        keep: &|issue, comments| {
            let ids = comments.iter().filter_map(|c| c.id.clone()).collect();
            fake.kept.borrow_mut().push((issue.to_owned(), ids));
            Ok(())
        },
        diff: &diff,
        records: &|repository, commit| {
            fake.reads
                .borrow_mut()
                .push(format!("{repository} {commit}"));
            if fake.github_down {
                Err("HTTP 502".to_owned())
            } else {
                Ok(fake.files.clone())
            }
        },
        programs: &|| {
            *fake.program_reads.borrow_mut() += 1;
            if fake.relay_down {
                Err("the relay cannot be reached".to_owned())
            } else {
                Ok(fake.programs.clone())
            }
        },
        gate: &|_, _| panic!("not a gate test"),
        clock: &|| panic!("not an approval test"),
    };
    let cli = Cli::try_parse_from(std::iter::once("review").chain(args.iter().copied())).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = super::run_with(cli.command, &env, &mut out, &mut err);
    let json = serde_json::from_slice(&out).unwrap_or(serde_json::Value::Null);
    (code, json)
}

fn post_args<'a>(file: &'a str, head: &'a str, ticket: &'a str) -> Vec<&'a str> {
    vec![
        "post",
        "--ticket",
        ticket,
        "--pr",
        "example-repo#42",
        "--repo",
        "example-org/example-repo",
        "--method",
        "code-review",
        "--lang",
        "rust",
        "--head",
        head,
        "--model",
        "m",
        "--run",
        "r",
        "--visibility",
        "private",
        "--quoin",
        "1",
        "--module",
        "m@1",
        "--file",
        file,
    ]
}

#[test]
#[trace("FR-066-AC-13", "FR-031-AC-10")]
fn review_post_attributes_verified_and_explicit_program_and_lane_without_guessing() {
    use crate::{program_registry::Caller, quota::RequestCaller};

    let head = head('a');
    let args = post_args("review.md", &head, "EX-7");
    let parse = |more: &[&str]| {
        let cli = Cli::try_parse_from(
            std::iter::once("review")
                .chain(args.iter().copied())
                .chain(more.iter().copied()),
        )
        .unwrap();
        let Command::Post(args) = cli.command else {
            panic!("post command expected")
        };
        args
    };
    let identity = || RequestCaller {
        command: "review.post".into(),
        program: None,
        lane: None,
    };
    let caller = || Ok(Caller::Lead("host:example:review".into()));
    let mut scope = ProgramScope::new("EXAMPLE");
    scope.herdr_workspace = Some("example".into());
    let programs = Programs::of([scope.clone()]);
    let inferred = super::post_caller(&parse(&[]), identity(), caller(), Ok(programs));
    assert_eq!(inferred.command, "review.post");
    assert_eq!(inferred.program.as_deref(), Some("EXAMPLE"));
    assert_eq!(inferred.lane.as_deref(), Some("host:example:review"));

    // The environment comes before the inferred identity, and a flag before both.
    let from_environment = || RequestCaller {
        program: Some("ENV".into()),
        lane: Some("host:env:review".into()),
        ..identity()
    };
    let post = |more: &[&str]| {
        let programs = Ok(Programs::of([scope.clone()]));
        super::post_caller(&parse(more), from_environment(), caller(), programs)
    };
    assert_eq!(post(&[]), from_environment());
    let flags = post(&["--program", "NAMED", "--lane", "other:space:lane"]);
    assert_eq!(flags.program.as_deref(), Some("NAMED"));
    assert_eq!(flags.lane.as_deref(), Some("other:space:lane"));

    let mut other = scope.clone();
    other.program = "OTHER".into();
    let ambiguous = super::post_caller(
        &parse(&[]),
        identity(),
        caller(),
        Ok(Programs::of([scope, other])),
    );
    assert_eq!(ambiguous.program, None);
    assert_eq!(ambiguous.lane.as_deref(), Some("host:example:review"));
    let unknown = super::post_caller(
        &parse(&[]),
        identity(),
        Ok(Caller::NotALead),
        Err("unavailable registry".into()),
    );
    assert_eq!(unknown.program, None);
    assert_eq!(unknown.lane, None);

    let mut launcher = identity();
    launcher.command = "cadence.run.review-audit".into();
    let explicit = super::post_caller(
        &parse(&["--program", "NAMED", "--lane", "other:space:lane"]),
        launcher,
        Err("unavailable identity".into()),
        Err("unavailable registry".into()),
    );
    assert_eq!(explicit.command, "cadence.run.review-audit");
    assert_eq!(explicit.program.as_deref(), Some("NAMED"));
    assert_eq!(explicit.lane.as_deref(), Some("other:space:lane"));
    assert!(super::request_lane("alias").is_err());
    assert!(super::request_label("secret\nvalue").is_err());
}

#[test]
#[trace("FR-066-AC-13")]
fn review_post_explicit_lane_preserves_label_spaces_and_refuses_invalid_addresses() {
    let head = head('a');
    let args = post_args("review.md", &head, "EX-7");
    let parse = |lane: &str| {
        Cli::try_parse_from(
            std::iter::once("review")
                .chain(args.iter().copied())
                .chain(["--program", "NAMED", "--lane", lane]),
        )
    };
    let longest = format!("draco:{}:review", "w".repeat(147));
    assert_eq!(longest.len(), 160);
    for lane in [
        "draco:my workspace:review",
        "draco:workspace:review tab",
        "draco:my workspace:review tab",
        longest.as_str(),
    ] {
        let Command::Post(args) = parse(lane).expect("valid full lane must parse").command else {
            panic!("post command expected")
        };
        let caller = super::post_caller(
            &args,
            crate::quota::RequestCaller {
                command: "review.post".into(),
                program: None,
                lane: None,
            },
            Err("identity unavailable".into()),
            Err("registry unavailable".into()),
        );
        assert_eq!(
            caller.lane.as_deref(),
            Some(lane),
            "retain the exact lane label spaces"
        );
        assert_eq!(caller.program.as_deref(), Some("NAMED"));
    }
    let too_long = format!("draco:{}:review", "w".repeat(148));
    for lane in [
        "",
        "alias",
        "draco:workspace",
        "draco:workspace:review:extra",
        "draco::review",
        "draco: :review",
        "draco:workspace:review\n",
        "draco:workspace:review\t",
        "draco:workspace:review\0",
        too_long.as_str(),
    ] {
        assert!(
            parse(lane).is_err(),
            "malformed or unbounded lane parsed: {lane:?}"
        );
    }
    assert!(super::request_label("program name").is_err());
}

#[test]
#[trace("FR-066-AC-7", "FR-066-AC-10", "FR-067-AC-5")]
fn exit_statuses_follow_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sr.md");
    std::fs::write(&path, clean("SR-999").text).unwrap();
    let file = path.to_str().unwrap();
    let (a, b) = (head('a'), head('b'));

    let fake = Fake::default();
    let (code, json) = run(&fake, &post_args(file, &a, "EX-7"));
    assert_eq!((code, json["outcome"].as_str()), (0, Some("posted")));
    assert_eq!(json["sr_file_id_updated"], true);
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("id: SR-001")
    );
    assert_eq!(run(&fake, &post_args(file, &a, "EX-7")).0, 2);
    assert_eq!(
        run(&fake, &post_args(file, &a, "example-org/example-repo#7")).0,
        2
    );
    assert_eq!(run(&Fake::default(), &post_args(file, "abc", "EX-7")).0, 3);
    let down = Fake {
        down: true,
        ..Fake::default()
    };
    assert_eq!(run(&down, &post_args(file, &a, "EX-7")).0, 4);
    let mangled = Fake {
        mangle: true,
        ..Fake::default()
    };
    let (code, json) = run(&mangled, &post_args(file, &a, "EX-7"));
    assert_eq!((code, json["comment_id"].as_str()), (4, Some("c1")));

    let race = Fake::default();
    *race.race.borrow_mut() = Some((0, other_pr_review("code-review")));
    let (code, json) = run(&race, &post_args(file, &a, "EX-7"));
    assert_eq!(
        (code, json["outcome"].as_str()),
        (6, Some("sr_id_collision"))
    );

    std::fs::write(&path, clean("SR-999").text).unwrap();
    let mut readonly = std::fs::metadata(&path).unwrap().permissions();
    readonly.set_readonly(true);
    std::fs::set_permissions(&path, readonly).unwrap();
    let (code, json) = run(&Fake::default(), &post_args(file, &a, "EX-7"));
    assert_eq!(
        (code, json["outcome"].as_str(), json["comment_id"].as_str()),
        (7, Some("sr_file_not_updated"), Some("c1"))
    );
    assert!(json["sr_file_error"].is_string());

    let ready = |head: &str, ticket: &str| -> Vec<String> {
        [
            "merge-ready",
            "--ticket",
            ticket,
            "--pr",
            "example-repo#42",
            "--head",
            head,
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
    };
    let call = |fake: &Fake, args: Vec<String>| {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        run(fake, &args)
    };
    let (code, json) = call(&fake, ready(&a, "EX-7"));
    assert_eq!((code, json["ready"].as_bool()), (0, Some(true)));
    let (code, json) = call(&fake, ready(&b, "EX-7"));
    assert_eq!((code, json["ready"].as_bool()), (1, Some(false)));
    assert_eq!(
        call(&fake, ready(&a, "https://github.com/x/y/issues/1")).0,
        2
    );
    assert_eq!(call(&fake, ready("short", "EX-7")).0, 3);
    assert_eq!(call(&down, ready(&a, "EX-7")).0, 4);
}

/// The arguments of [`post_args`] for a review by each method with its file.
fn batch_args<'a>(records: &[(&'a str, &'a str)], head: &'a str) -> Vec<&'a str> {
    let mut args = post_args("", head, "EX-7");
    for name in ["--method", "--file"] {
        let at = args.iter().position(|arg| *arg == name).unwrap();
        args.drain(at..at + 2);
    }
    for (method, file) in records {
        args.extend(["--method", method, "--file", file]);
    }
    args
}

#[test]
#[trace("FR-066-AC-8", "FR-066-AC-16", "FR-066-AC-18")]
fn several_records_in_one_call_are_reported_in_order_and_a_rerun_posts_only_what_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let (one, two, three) = (path("one.md"), path("two.md"), path("three.md"));
    for file in [&one, &two, &three] {
        std::fs::write(file, clean("SR-999").text).unwrap();
    }
    let id_in = |file: &str| {
        let text = std::fs::read_to_string(file).unwrap();
        SrFile::parse(&text).unwrap().id
    };
    let a = head('a');
    let records = [
        ("code-review", one.as_str()),
        ("rust-review", &two),
        ("gap-analysis", &three),
    ];

    // The second record loses its id to a concurrent review of another pull request.
    let fake = Fake::default();
    let (code, json) = run(&fake, &batch_args(&records[..1], &a));
    assert_eq!((code, json["sr_id"].as_str()), (0, Some("SR-001")));
    let mut theirs = review_request("code-review", 'a');
    theirs.pr = "example-repo#43".into();
    theirs.first_id = Some(3);
    let race = plan(&theirs, &clean("SR-001"), &[]).unwrap().body;
    *fake.race.borrow_mut() = Some((0, race));
    let (code, json) = run(&fake, &batch_args(&records, &a));
    assert_eq!(code, 6, "{json}");
    let results = json["records"].as_array().unwrap();
    let field = |index: usize, name: &str| results[index][name].as_str().unwrap();
    assert_eq!(
        [0, 1, 2].map(|index| field(index, "method")),
        ["code-review", "rust-review", "gap-analysis"]
    );
    assert_eq!(field(2, "file"), three);
    assert_eq!(field(0, "error"), "duplicate");
    assert_eq!(field(1, "outcome"), "posted");
    assert_eq!(field(2, "outcome"), "sr_id_collision");
    assert_eq!(
        [&one, &two, &three].map(|file| id_in(file)),
        ["SR-001", "SR-002", "SR-999"]
    );
    let kept = fake.kept.borrow().clone();
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[1].0, "issue-1");
    assert_eq!(
        kept[1].1,
        [field(1, "comment_id"), field(2, "comment_id")],
        "the evidence gets every comment that was posted and verified"
    );

    let before = fake.comments.borrow().len();
    let (code, json) = run(&fake, &batch_args(&records, &a));
    assert_eq!(code, 2, "{json}");
    assert_eq!(json["records"][2]["sr_id"], "SR-004");
    assert_eq!(fake.comments.borrow().len(), before + 1);
    assert_eq!(id_in(&three), "SR-004");
}

#[test]
#[trace("FR-066-AC-16")]
fn a_batch_with_one_bad_record_or_unmatched_arguments_posts_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("good.md");
    let bad = dir.path().join("bad.md");
    std::fs::write(&good, clean("SR-001").text).unwrap();
    // The data block is not clean while the table is.
    let wrong = sr(
        "SR-001",
        &placeholder(),
        &data(vec![finding("FND-001", Severity::High)]),
        "",
    );
    std::fs::write(&bad, wrong.text).unwrap();
    let (good, bad) = (good.to_str().unwrap(), bad.to_str().unwrap());
    let a = head('a');
    let mut one_file_short = batch_args(&[("code-review", good)], &a);
    one_file_short.extend(["--method", "gap-analysis"]);
    let mut one_lang_over = batch_args(&[("code-review", good)], &a);
    one_lang_over.extend(["--lang", "spec"]);
    for (args, text) in [
        (
            batch_args(&[("code-review", good), ("gap-analysis", bad)], &a),
            "gap-analysis: ",
        ),
        (
            batch_args(&[("code-review", good), ("gap-analysis", good)], &a),
            "given twice",
        ),
        (one_file_short, "one --file for each --method"),
        (one_lang_over, "once for each --method"),
    ] {
        let fake = Fake::default();
        let (code, json) = run(&fake, &args);
        assert_eq!((code, json["error"].as_str()), (3, Some("invalid")));
        let message = json["message"].as_str().unwrap();
        assert!(message.contains(text), "{message}");
        assert!(fake.comments.borrow().is_empty());
        assert!(fake.kept.borrow().is_empty());
    }
    let (first, second) = (clean("SR-001"), clean("SR-001"));
    let request = review_request("code-review", 'a');
    let fake = Fake::default();
    let twice = post_all(&[(&request, &first), (&request, &second)], &fake).map(|_| ());
    refused(twice, Code::Invalid, "code-review is given twice");
    assert!(fake.comments.borrow().is_empty());
}

#[test]
#[trace("FR-066-AC-3", "FR-066-AC-16")]
fn each_record_of_a_batch_can_name_its_own_language() {
    let dir = tempfile::tempdir().unwrap();
    let files = ["one.md", "two.md"].map(|name| {
        let path = dir.path().join(name);
        std::fs::write(&path, clean("SR-001").text).unwrap();
        path.to_str().unwrap().to_owned()
    });
    let a = head('a');
    let records = [
        ("code-review", files[0].as_str()),
        ("spec-review", &files[1]),
    ];
    let fake = Fake::default();
    let mut args = batch_args(&records, &a);
    args.extend(["--lang", "spec"]);
    assert_eq!(run(&fake, &args).0, 0);
    let comments = fake.comments.borrow();
    assert!(comments[0].body.contains("method=code-review lang=rust "));
    assert!(comments[1].body.contains("method=spec-review lang=spec "));
}

#[test]
#[trace("FR-066-AC-6", "FR-067-AC-5")]
fn a_ticket_the_tracker_resolves_to_another_identifier_is_refused() {
    let fake = Fake {
        identifier: Some("EX-8".into()),
        ..Fake::default()
    };
    refused(
        post(&review_request("code-review", 'a'), &clean("SR-001"), &fake),
        Code::Invalid,
        "resolved EX-7 to EX-8",
    );
    refused(
        merge_ready(&ready_request('a', &[]), &fake, &no_diff()),
        Code::Invalid,
        "resolved EX-7 to EX-8",
    );
    assert!(!fake.calls.borrow().contains(&"post"));
}

/// A scripted GraphQL transport: replies in order, records every request. Shared by the tests of
/// every tracker client built on [`GraphQl`].
pub(crate) struct Script {
    replies: RefCell<std::collections::VecDeque<serde_json::Value>>,
    pub(crate) sent: RefCell<Vec<(String, serde_json::Value)>>,
}

impl Script {
    pub(crate) fn new(replies: Vec<serde_json::Value>) -> Self {
        Self {
            replies: RefCell::new(replies.into()),
            sent: RefCell::new(Vec::new()),
        }
    }
    pub(crate) fn operations(&self) -> Vec<String> {
        self.sent
            .borrow()
            .iter()
            .map(|(q, _)| {
                q.split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .split('(')
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }
}

impl GraphQl for Script {
    fn call(&self, query: &str, variables: serde_json::Value) -> Result<serde_json::Value, String> {
        self.sent.borrow_mut().push((query.to_owned(), variables));
        self.replies
            .borrow_mut()
            .pop_front()
            .ok_or_else(|| "no scripted reply".into())
    }
}

fn ticket_on_team(labels: &[&str]) -> Ticket {
    Ticket {
        id: "issue-1".into(),
        identifier: "EX-7".into(),
        team_id: "team-1".into(),
        labels: labels.iter().map(|l| (*l).to_owned()).collect(),
        comments: vec![],
    }
}

#[test]
#[trace("FR-066-AC-7")]
fn the_label_is_reused_from_the_workspace_or_team_and_created_only_when_absent() {
    use serde_json::json;
    let added = json!({"issueAddLabel": {"success": true}});

    let script = Script::new(vec![]);
    let present =
        LinearTracker(script).ensure_label(&ticket_on_team(&["has-review"]), "has-review");
    assert_eq!(present, Ok(LabelChange::Present));

    for (found, reused) in [
        (
            json!([{"id": "workspace-label", "team": null}]),
            "workspace-label",
        ),
        (
            json!([{"id": "other", "team": {"id": "team-2"}}, {"id": "team-label", "team": {"id": "team-1"}}]),
            "team-label",
        ),
    ] {
        let tracker = LinearTracker(Script::new(vec![
            json!({"issueLabels": {"nodes": found}}),
            added.clone(),
        ]));
        assert_eq!(
            tracker.ensure_label(&ticket_on_team(&[]), "has-review"),
            Ok(LabelChange::Added)
        );
        assert_eq!(tracker.0.operations(), ["ReviewLabel", "ReviewLabelAdd"]);
        assert_eq!(
            tracker.0.sent.borrow()[1].1,
            json!({"id": "issue-1", "labelId": reused})
        );
    }

    let tracker = LinearTracker(Script::new(vec![
        json!({"issueLabels": {"nodes": [{"id": "other", "team": {"id": "team-2"}}]}}),
        json!({"issueLabelCreate": {"success": true, "issueLabel": {"id": "new-label"}}}),
        added,
    ]));
    assert_eq!(
        tracker.ensure_label(&ticket_on_team(&[]), "has-review"),
        Ok(LabelChange::Added)
    );
    assert_eq!(
        tracker.0.operations(),
        ["ReviewLabel", "ReviewLabelCreate", "ReviewLabelAdd"]
    );
    let sent = tracker.0.sent.borrow();
    assert_eq!(sent[1].1, json!({"name": "has-review", "teamId": "team-1"}));
    assert_eq!(sent[2].1, json!({"id": "issue-1", "labelId": "new-label"}));
}

#[test]
#[trace("FR-035-AC-20")]
fn a_label_is_removed_by_its_workspace_or_team_id_and_an_unknown_label_is_left_alone() {
    use serde_json::json;
    let tracker = LinearTracker(Script::new(vec![
        json!({"issueLabels": {"nodes": [{"id": "other", "team": {"id": "team-2"}}, {"id": "team-label", "team": {"id": "team-1"}}]}}),
        json!({"issueRemoveLabel": {"success": true}}),
    ]));
    assert_eq!(
        tracker.remove_label(&ticket_on_team(&["block/x"]), "block/x"),
        Ok(())
    );
    assert_eq!(tracker.0.operations(), ["ReviewLabel", "LabelRemove"]);
    assert_eq!(
        tracker.0.sent.borrow()[1].1,
        json!({"id": "issue-1", "labelId": "team-label"})
    );
    let none = LinearTracker(Script::new(vec![json!({"issueLabels": {"nodes": []}})]));
    assert_eq!(none.remove_label(&ticket_on_team(&[]), "block/x"), Ok(()));
    assert_eq!(none.0.operations(), ["ReviewLabel"]);
    let refused = LinearTracker(Script::new(vec![
        json!({"issueLabels": {"nodes": [{"id": "l", "team": null}]}}),
        json!({"issueRemoveLabel": {"success": false}}),
    ]));
    assert!(
        refused
            .remove_label(&ticket_on_team(&[]), "block/x")
            .is_err()
    );
}

#[test]
#[trace("FR-066-AC-7")]
fn tracker_requests_and_errors_carry_no_credential() {
    use serde_json::json;
    let tracker = LinearTracker(Script::new(vec![
        json!({"issue": {"id": "issue-1", "identifier": "EX-7", "team": {"id": "team-1"}, "labels": {"nodes": []},
            "comments": {"nodes": [{"id": "a", "createdAt": "2026-01-01T00:00:00Z", "body": "x"}], "pageInfo": {"hasNextPage": true, "endCursor": "p2"}}}}),
        json!({"issue": {"id": "issue-1", "identifier": "EX-7", "team": {"id": "team-1"}, "labels": {"nodes": []},
            "comments": {"nodes": [{"id": "b", "createdAt": "2026-01-01T00:01:00Z", "body": "y"}], "pageInfo": {"hasNextPage": false, "endCursor": null}}}}),
        json!({"commentCreate": {"success": true, "comment": {"id": "c9"}}}),
        json!({"comment": {"id": "c9", "body": "z"}}),
    ]));
    let ticket = tracker.ticket("EX-7").unwrap();
    assert_eq!(ticket.comments.len(), 2);
    assert_eq!(tracker.post_comment("issue-1", "z"), Ok("c9".into()));
    assert_eq!(tracker.comment_body("c9"), Ok("z".into()));
    let sent = tracker.0.sent.borrow();
    assert_eq!(sent[1].1["after"], "p2");
    assert_eq!(sent[2].1, json!({"issueId": "issue-1", "body": "z"}));
    for (_, variables) in sent.iter() {
        let text = variables.to_string().to_ascii_lowercase();
        assert!(
            !text.contains("key") && !text.contains("authorization") && !text.contains("token")
        );
    }

    // The real client against a closed port: its error names no part of the key.
    let secret = "lin_api_DO_NOT_PRINT_0123456789";
    let source = crate::LinearGraphQlSource::with_endpoint(secret, "http://127.0.0.1:1").unwrap();
    let error = LinearTracker(source).ticket("EX-7").unwrap_err();
    assert!(!error.contains("DO_NOT_PRINT"), "{error}");
}

#[test]
#[trace("FR-057-AC-18")]
fn protected_review_readback_requires_exact_identity_and_complete_consistent_history() {
    use serde_json::json;

    let expected = ReviewCommentBinding {
        workspace_id: "workspace-1",
        issue_id: "issue-1",
        ticket: "EX-7",
        comment_id: "comment-1",
        author_id: "author-1",
        body: "submitted review",
    };
    let created = "2026-01-01T00:00:00Z";
    let proof = json!({
        "organization": {"id": expected.workspace_id},
        "comment": {
            "id": expected.comment_id,
            "body": expected.body,
            "createdAt": created,
            "updatedAt": created,
            "issue": {"id": expected.issue_id, "identifier": expected.ticket},
            "user": {"id": expected.author_id}
        }
    });
    let original = json!({"id": expected.comment_id, "createdAt": created, "body": expected.body});
    let page = |issue: &str, nodes, more, cursor| {
        json!({"issue": {
            "id": issue, "identifier": expected.ticket, "team": {"id":"team-1"}, "labels":{"nodes":[]},
            "comments": {"nodes": nodes, "pageInfo": {"hasNextPage": more, "endCursor": cursor}}
        }})
    };
    let first = page(
        expected.issue_id,
        vec![original.clone()],
        true,
        Some("next"),
    );
    let last = page(expected.issue_id, vec![], false, None);
    let tracker = LinearTracker(Script::new(vec![proof.clone(), first.clone(), last]));
    let observed = tracker.read_review_comment(&expected).unwrap();
    assert_eq!(observed.author_id, expected.author_id);
    assert_eq!(observed.original.id.as_deref(), Some(expected.comment_id));
    assert_eq!(observed.original.created_at.as_deref(), Some(created));
    assert_eq!(observed.original.body, expected.body);
    assert_eq!(observed.comments.len(), 1);
    assert_eq!(
        tracker.0.operations(),
        [
            "ProtectedReviewComment",
            "ReviewPostTicket",
            "ReviewPostTicket"
        ]
    );
    assert_eq!(tracker.0.sent.borrow()[2].1["after"], "next");

    let mut wrong_author = proof.clone();
    wrong_author["comment"]["user"]["id"] = json!("shared-other-author");
    let mut changed_body = proof.clone();
    changed_body["comment"]["body"] = json!("edited review");
    let other = json!({"id": "comment-2", "createdAt": created, "body": "another review"});
    for responses in [
        vec![wrong_author],
        vec![changed_body],
        vec![
            proof.clone(),
            first.clone(),
            page("another-issue", vec![], false, None),
        ],
        vec![
            proof.clone(),
            first.clone(),
            page(expected.issue_id, vec![original], false, None),
        ],
        vec![
            proof.clone(),
            first.clone(),
            page(expected.issue_id, vec![other.clone()], true, Some("last")),
            page(expected.issue_id, vec![other], false, None),
        ],
        vec![proof, first.clone(), first],
    ] {
        let tracker = LinearTracker(Script::new(responses));
        assert!(tracker.read_review_comment(&expected).is_err());
    }
}

/// The comments `review post` leaves for `example-org/example-repo#42`: a review of head `a…`
/// at minute 1 with two findings and, with `fixed_at`, a round at minute 2 that fixes both there.
pub(crate) fn recorded_review(fixed_at: Option<char>) -> Vec<MarkerComment> {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    if let Some(at) = fixed_at {
        let round = DispositionData {
            dispositions: vec![fixed("FND-001"), fixed("FND-002")],
            new_findings: vec![],
        };
        posted(
            &fake,
            &round_request("code-review", at, 1, true),
            &dispositions_sr("SR-001", 1, &round, ""),
        );
    }
    fake.comments.into_inner()
}

/// The comments of a clean review by each method at its head, in this order.
pub(crate) fn recorded(reviews: &[(&str, char)]) -> Vec<MarkerComment> {
    let fake = Fake::default();
    for (at, (method, reviewed)) in reviews.iter().enumerate() {
        posted(
            &fake,
            &review_request(method, *reviewed),
            &clean(&format!("SR-{:03}", at + 1)),
        );
    }
    fake.comments.into_inner()
}

/// The comments of a review with two open findings and a later clean review of the same head.
pub(crate) fn recorded_clean_after_findings() -> Vec<MarkerComment> {
    let fake = Fake::default();
    posted(
        &fake,
        &review_request("code-review", 'a'),
        &with_findings("SR-001", two_findings()),
    );
    posted(&fake, &review_request("rust-review", 'a'), &clean("SR-002"));
    fake.comments.into_inner()
}

/// The example pack, which requires `code-review` and `gap-analysis`.
pub(crate) fn pack_dir() -> &'static str {
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/flow-pack")
}

/// `merge-ready` for pull request 42 at `at` with more arguments.
fn ready_run(fake: &Fake, at: char, more: &[&str]) -> (u8, serde_json::Value) {
    let head = head(at);
    let mut args = vec![
        "merge-ready",
        "--ticket",
        "EX-7",
        "--pr",
        "example-org/example-repo#42",
        "--head",
        &head,
    ];
    args.extend(more);
    run(fake, &args)
}

fn holding(comments: Vec<MarkerComment>) -> Fake {
    Fake {
        comments: RefCell::new(comments),
        ..Fake::default()
    }
}

fn missing(method: &str) -> serde_json::Value {
    serde_json::json!({ "reason": "method_not_reviewed", "method": method })
}

#[test]
#[trace("FR-067-AC-9")]
fn a_pack_requires_its_methods_and_a_flag_only_adds() {
    let one = holding(recorded(&[("code-review", 'a')]));
    let pack = ["--pack", pack_dir()];

    // Without a pack only the flags count.
    let (code, json) = ready_run(&one, 'a', &["--method", "code-review"]);
    assert_eq!((code, &json["required_from"]), (0, &"flags".into()));
    assert_eq!(
        json["required_methods"],
        serde_json::json!([{ "method": "code-review", "from": "flag" }])
    );

    // The pack's second method is required whether or not the caller names a method.
    let named = [&pack[..], &["--method", "code-review"]].concat();
    for args in [&pack[..], &named] {
        let (code, json) = ready_run(&one, 'a', args);
        assert_eq!((code, &json["required_from"]), (1, &"pack".into()));
        assert_eq!(
            json["reasons"],
            serde_json::json!([missing("gap-analysis")])
        );
        assert_eq!(
            json["required_methods"],
            serde_json::json!([
                { "method": "code-review", "from": "pack" },
                { "method": "gap-analysis", "from": "pack" },
            ])
        );
        assert_eq!(json["assurance_profile_read"], true);
    }

    let both = holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]));
    assert_eq!(ready_run(&both, 'a', &pack).0, 0);
    let more = [&pack[..], &["--method", "security-review"]].concat();
    let (code, json) = ready_run(&both, 'a', &more);
    assert_eq!(code, 1);
    assert_eq!(
        json["reasons"],
        serde_json::json!([missing("security-review")])
    );
    assert_eq!(
        json["required_methods"][2],
        serde_json::json!({ "method": "security-review", "from": "flag" })
    );
}

#[test]
#[trace("FR-067-AC-9")]
fn a_pack_that_cannot_be_loaded_is_an_error_before_any_tracker_call() {
    let fake = holding(recorded(&[("code-review", 'a')]));
    let (code, json) = ready_run(&fake, 'a', &["--pack", "/nonexistent/pack"]);
    assert_eq!((code, &json["error"]), (3, &"invalid".into()));
    assert!(
        json["message"]
            .as_str()
            .unwrap()
            .contains("/nonexistent/pack")
    );
    assert!(fake.calls.borrow().is_empty());
}

#[test]
#[trace("FR-067-AC-10")]
fn a_declared_method_needs_a_record_for_the_head() {
    let pack = ["--pack", pack_dir()];
    // code-review saw only the older head; gap-analysis moves the reviewed head past it.
    let fake = holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'b')]));
    let (code, json) = ready_run(&fake, 'b', &pack);
    assert_eq!(code, 1);
    assert_eq!(
        json["reasons"],
        serde_json::json!([{
            "reason": "method_not_reviewed",
            "method": "code-review",
            "reviewed_head": head('a'),
        }])
    );
    assert_eq!(ready_run(&fake, 'b', &["--method", "code-review"]).0, 1);

    // A lead's rebase record supplies no current owner applicability.
    lead(&fake, "rebase", 'a', 'b', "exit=0");
    assert_eq!(ready_run(&fake, 'b', &pack).0, 1);

    // A disposition round checks the whole pull request, so it stands for the clean review too.
    let fake = Fake::default();
    posted(&fake, &review_request("code-review", 'a'), &clean("SR-001"));
    posted(
        &fake,
        &review_request("gap-analysis", 'a'),
        &with_findings("SR-002", two_findings()),
    );
    let round = DispositionData {
        dispositions: vec![fixed("FND-001"), fixed("FND-002")],
        new_findings: vec![],
    };
    posted(
        &fake,
        &round_request("gap-analysis", 'b', 1, true),
        &dispositions_sr("SR-002", 1, &round, ""),
    );
    let (code, json) = ready_run(&fake, 'b', &pack);
    assert_eq!(code, 0, "{json}");

    // A review of the older head posted after that round is not carried by it.
    posted(&fake, &review_request("spec-review", 'a'), &clean("SR-003"));
    let mut fake = fake;
    fake.files = vec![record_file(
        "spec/AP-001.md",
        &profile("active", "require", "[spec-review]"),
    )];
    let (code, json) = ready_run(&fake, 'b', &pack);
    assert_eq!(code, 1);
    assert!(
        json["reasons"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!({
                "reason": "method_not_reviewed",
                "method": "spec-review",
                "reviewed_head": head('a'),
            })),
        "{json}"
    );
}

#[test]
#[trace("FR-067-AC-10")]
fn a_required_method_matches_only_a_record_with_the_same_text() {
    let mut fake = holding(recorded(&[
        ("code-review", 'a'),
        ("gap-analysis", 'a'),
        ("spec-review/integrity", 'a'),
    ]));
    for (required, code) in [("spec-review/integrity", 0), ("spec-review", 1)] {
        fake.files = vec![record_file(
            "spec/AP-001.md",
            &profile("active", "require", &format!("[{required}]")),
        )];
        let (found, json) = ready_run(&fake, 'a', &["--pack", pack_dir()]);
        assert_eq!(found, code, "{json}");
        let (found, json) = ready_run(&fake, 'a', &["--method", required]);
        assert_eq!(found, code, "{json}");
    }
    assert_eq!(
        ready_run(
            &holding(recorded(&[("spec-review", 'a')])),
            'a',
            &["--method", "spec-review/integrity"]
        )
        .0,
        1
    );
}

fn record_file(path: &str, text: &str) -> MarkdownFile {
    MarkdownFile {
        path: path.to_owned(),
        text: text.to_owned(),
    }
}

fn profile(status: &str, mode: &str, operations: &str) -> String {
    format!(
        "---\nid: AP-001\ntitle: Example profile\ntype: AssuranceProfile\nstatus: {status}\nowner: example\nreview_policy:\n  mode: {mode}\n  operations: {operations}\nrelationships: []\n---\n\n# Example profile\n"
    )
}

#[test]
#[trace("FR-067-AC-11")]
fn an_active_assurance_profile_in_require_mode_adds_its_operations() {
    let mut fake = holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]));
    let pack = ["--pack", pack_dir()];
    let requires = profile("active", "require", "[code-review, spec-review]");
    fake.files = vec![record_file("spec/assurance/AP-001.md", &requires)];
    let (code, json) = ready_run(&fake, 'a', &pack);
    assert_eq!(code, 1);
    assert_eq!(json["reasons"], serde_json::json!([missing("spec-review")]));
    assert_eq!(json["assurance_profile_read"], true);
    assert_eq!(
        json["required_methods"][2],
        serde_json::json!({ "method": "spec-review", "from": "assurance_profile" })
    );
    // It is read from the pull request's repository at the head to merge.
    assert_eq!(
        *fake.reads.borrow(),
        [format!("example-org/example-repo {}", head('a'))]
    );

    // Without a pack nothing is read.
    fake.reads.borrow_mut().clear();
    let (code, json) = ready_run(&fake, 'a', &[]);
    assert_eq!((code, &json["assurance_profile_read"]), (0, &false.into()));
    assert!(fake.reads.borrow().is_empty());

    let mention = "---\ntitle: a note\n---\n\ntype: AssuranceProfile\nmode: require\n";
    fake.files = vec![
        record_file(
            "spec/AP-001.md",
            &profile("active", "recommend", "[spec-review]"),
        ),
        record_file(
            "spec/AP-002.md",
            &profile("proposed", "require", "[spec-review]"),
        ),
        record_file(
            "spec/AP-003.md",
            &profile("retired", "require", "[spec-review]"),
        ),
        record_file("spec/note.md", mention),
    ];
    let (code, json) = ready_run(&fake, 'a', &pack);
    assert_eq!((code, &json["assurance_profile_read"]), (0, &true.into()));
}

#[test]
#[trace("FR-067-AC-11")]
fn a_profile_that_may_be_unread_is_an_error() {
    let mut fake = holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]));
    let broken = "---\ntype: AssuranceProfile\nstatus: [active\n---\n";
    let unknown = profile("active", "sometimes", "[spec-review]");
    for (files, down, named) in [
        (
            vec![record_file("spec/AP-001.md", broken)],
            false,
            "spec/AP-001.md",
        ),
        (
            vec![record_file("spec/AP-002.md", &unknown)],
            false,
            "spec/AP-002.md",
        ),
        (Vec::new(), true, "HTTP 502"),
    ] {
        (fake.files, fake.github_down) = (files, down);
        let (code, json) = ready_run(&fake, 'a', &["--pack", pack_dir()]);
        assert_eq!((code, &json["error"]), (4, &"assurance_profile".into()));
        assert!(json["message"].as_str().unwrap().contains(named), "{json}");
    }

    // Without an owner the repository is not known.
    let at = head('a');
    let short = ["--ticket", "EX-7", "--pr", "example-repo#42", "--head", &at];
    let short = [&["merge-ready"], &short[..]].concat();
    let (code, json) = run(&fake, &[&short[..], &["--pack", pack_dir()]].concat());
    assert_eq!(code, 3);
    assert!(json["message"].as_str().unwrap().contains("<owner>/<repo>"));
    assert_eq!(run(&fake, &short).0, 0);
}

#[test]
#[trace("FR-067-AC-12")]
fn a_checkout_of_another_repository_is_an_error() {
    let fake = holding(recorded(&[("code-review", 'a')]));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git")
            .args(["-C", path])
            .args(args)
            .status();
        assert!(done.unwrap().success());
    };
    let ready = |dir: &str| ready_run(&fake, 'a', &["--repo-dir", dir]);
    git(&["init", "-q"]);
    let other = "https://github.com/example-org/other-example-repo";
    git(&["remote", "add", "origin", other]);
    for wrong in [path, "/nonexistent/repo"] {
        let (code, json) = ready(wrong);
        assert_eq!(code, 3, "{json}");
        let message = json["message"].as_str().unwrap();
        assert!(message.contains(wrong) && message.contains("example-org/example-repo"));
    }
    for right in [
        "https://github.com/example-org/example-repo",
        "https://github.com/example-org/example-repo.git",
        "git@github.com:example-org/example-repo.git",
        "ssh://git@github.com/Example-Org/example-repo.git/",
    ] {
        git(&["remote", "set-url", "origin", right]);
        assert_eq!(ready(path).0, 0, "{right}");
    }
    // Any remote may name it.
    git(&["remote", "set-url", "origin", other]);
    let upstream = "https://github.com/example-org/example-repo";
    git(&["remote", "add", "upstream", upstream]);
    assert_eq!(ready(path).0, 0);
}

#[test]
#[trace("FR-066-AC-11")]
fn the_module_comes_from_its_own_entry_even_when_another_entry_has_no_ref() {
    let listing = |plugins: &str| format!(r#"{{"plugins": [{plugins}]}}"#);
    let process = r#"{"name": "spec-artifacts-process", "ref": "v0.39.0"}"#;
    // Another module without a `ref` of its own (SWM-1007).
    let bare = r#"{"name": "spec-objects-local", "source": {"type": "path", "path": "x"}}"#;
    assert_eq!(
        super::module_from_list(&listing(&format!("{bare}, {process}"))).unwrap(),
        "spec-artifacts-process@v0.39.0"
    );
    // An npm module has a version and no ref; another source type's `version` is not a ref.
    let npm = r#"{"name": "spec-artifacts-process", "source": {"type": "npm", "package": "@agent-ix/spec-artifacts-process", "version": "0.44.0"}}"#;
    assert_eq!(
        super::module_from_list(&listing(npm)).unwrap(),
        "spec-artifacts-process@0.44.0"
    );
    let other = r#"{"name": "spec-artifacts-process", "source": {"type": "path", "version": "9"}}"#;
    assert!(super::module_from_list(&listing(other)).is_err());
    // The module is missing, or has no ref anywhere: refused, saying which.
    let error = super::module_from_list(&listing(bare)).unwrap_err();
    assert!(error.contains("no spec-artifacts-process"), "{error}");
    let error =
        super::module_from_list(&listing(r#"{"name": "spec-artifacts-process"}"#)).unwrap_err();
    assert!(error.contains("no ref or version"), "{error}");
    assert!(error.contains("--module"), "{error}");
    assert!(super::module_from_list("not json").is_err());
}

/// A copy of the example pack with `levels` as its risk record, in a directory the test owns.
pub(crate) fn risk_pack(levels: &serde_json::Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for name in ["limits.json", "model.fsl", "rules.fsl"] {
        std::fs::copy(
            std::path::Path::new(pack_dir()).join(name),
            dir.path().join(name),
        )
        .unwrap();
    }
    let mut pack: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(std::path::Path::new(pack_dir()).join("pack.json")).unwrap(),
    )
    .unwrap();
    pack["risk_file"] = "risk.json".into();
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    write_levels(&dir, levels);
    dir
}

/// Replaces the risk record of a pack [`risk_pack`] made.
pub(crate) fn write_levels(dir: &tempfile::TempDir, levels: &serde_json::Value) {
    let record =
        serde_json::json!({ "source": "example", "about": "lowest first", "levels": levels });
    std::fs::write(dir.path().join("risk.json"), record.to_string()).unwrap();
}

/// A level of the example risk record.
pub(crate) fn level(name: &str, methods: &[&str]) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "any_of": ["an example condition"],
        "design_check": false,
        "review_methods": methods,
        "coder": "routine",
        "reviewer": "routine",
    })
}

/// Two levels over the example pack's floor of code-review and gap-analysis.
pub(crate) fn two_levels() -> serde_json::Value {
    serde_json::json!([
        level("low", &["code-review", "gap-analysis"]),
        level("high", &["code-review", "gap-analysis", "security-review"]),
    ])
}

/// A program whose plan records `ticket` at `level`, or without a risk when `level` is `None`.
pub(crate) fn planned(program: &str, ticket: &str, level: Option<&str>) -> ProgramScope {
    let mut scope = ProgramScope::new(program);
    scope.plan = Plan {
        changes: vec![Change {
            ticket: ticket.to_owned(),
            repository: "example-org/example-repo".to_owned(),
            radius: Some(Radius {
                files: vec!["src/a.rs".to_owned()],
                risk: level.map(|level| Risk {
                    level: level.to_owned(),
                    reason: "an example".to_owned(),
                }),
                ..Radius::default()
            }),
            status: Status {
                lifecycle: "EXAMPLE-JOB".to_owned(),
                state: "Making".to_owned(),
                since_ms: 0,
                lane: None,
                wait: None,
                ended: false,
            },
        }],
        ..Plan::default()
    };
    scope
}

#[test]
#[trace("FR-081-AC-6")]
fn a_high_risk_change_with_only_code_review_is_not_ready_and_names_what_is_missing() {
    let dir = risk_pack(&two_levels());
    let pack = ["--pack", dir.path().to_str().unwrap()];
    let fake = Fake {
        programs: Programs::of([planned("DEMO", "EX-7", Some("high"))]),
        ..holding(recorded(&[("code-review", 'a')]))
    };
    let (code, json) = ready_run(&fake, 'a', &pack);
    assert_eq!(code, 1);
    assert_eq!(
        json["reasons"],
        serde_json::json!([missing("gap-analysis"), missing("security-review")])
    );
    assert_eq!(
        json["required_methods"],
        serde_json::json!([
            { "method": "code-review", "from": "pack" },
            { "method": "gap-analysis", "from": "pack" },
            { "method": "security-review", "from": "risk_level" },
        ])
    );
    assert_eq!(
        json["risk_level"],
        serde_json::json!({ "level": "high", "ticket": "EX-7", "program": "DEMO" })
    );

    // With every method of the level recorded it is ready.
    let reviewed = Fake {
        programs: Programs::of([planned("DEMO", "EX-7", Some("high"))]),
        ..holding(recorded(&[
            ("code-review", 'a'),
            ("gap-analysis", 'a'),
            ("security-review", 'a'),
        ]))
    };
    assert_eq!(ready_run(&reviewed, 'a', &pack).0, 0);
}

#[test]
#[trace("FR-081-AC-1", "FR-081-AC-6")]
fn editing_the_risk_record_changes_what_merge_ready_requires() {
    let dir = risk_pack(&two_levels());
    let pack = ["--pack", dir.path().to_str().unwrap()];
    let fake = Fake {
        programs: Programs::of([planned("DEMO", "EX-7", Some("low"))]),
        ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
    };
    assert_eq!(ready_run(&fake, 'a', &pack).0, 0);
    // The same plan and the same records: only the record of the level changed.
    write_levels(
        &dir,
        &serde_json::json!([
            level("low", &["code-review", "gap-analysis", "spec-review"]),
            level("high", &["code-review", "gap-analysis", "security-review"]),
        ]),
    );
    let (code, json) = ready_run(&fake, 'a', &pack);
    assert_eq!(code, 1);
    assert_eq!(json["reasons"], serde_json::json!([missing("spec-review")]));
}

#[test]
#[trace("FR-081-AC-6")]
fn a_change_in_no_plan_or_without_a_level_needs_only_the_floor() {
    let dir = risk_pack(&two_levels());
    let pack = ["--pack", dir.path().to_str().unwrap()];
    for programs in [
        Programs::default(),
        Programs::of([planned("DEMO", "EX-7", None)]),
        Programs::of([planned("DEMO", "EX-8", Some("high"))]),
    ] {
        let fake = Fake {
            programs,
            ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
        };
        let (code, json) = ready_run(&fake, 'a', &pack);
        assert_eq!(code, 0, "{json}");
        assert!(json.get("risk_level").is_none(), "{json}");
        assert_eq!(*fake.program_reads.borrow(), 1);
    }
    // Two plans record the ticket: the higher level counts.
    let fake = Fake {
        programs: Programs::of([
            planned("ONE", "EX-7", Some("low")),
            planned("TWO", "EX-7", Some("high")),
        ]),
        ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
    };
    let (_, json) = ready_run(&fake, 'a', &pack);
    assert_eq!(json["risk_level"]["program"], "TWO");
    // A pack without a risk record reads no program.
    let plain = holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]));
    assert_eq!(ready_run(&plain, 'a', &["--pack", pack_dir()]).0, 0);
    assert_eq!(*plain.program_reads.borrow(), 0);
}

#[test]
#[trace("FR-081-AC-6")]
fn plans_that_cannot_be_read_or_an_undeclared_level_are_errors() {
    let dir = risk_pack(&two_levels());
    let pack = ["--pack", dir.path().to_str().unwrap()];
    let down = Fake {
        relay_down: true,
        ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
    };
    let (code, json) = ready_run(&down, 'a', &pack);
    assert_eq!((code, &json["error"]), (4, &"plan".into()));
    let broken = Fake {
        programs: Programs::with_broken(
            Vec::new(),
            vec![BrokenRecord {
                name: "OLD".to_owned(),
                error: "bad body".to_owned(),
            }],
        ),
        ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
    };
    let (code, json) = ready_run(&broken, 'a', &pack);
    assert_eq!((code, &json["error"]), (4, &"plan".into()));
    assert!(json["message"].as_str().unwrap().contains("OLD"), "{json}");
    let unknown = Fake {
        programs: Programs::of([planned("DEMO", "EX-7", Some("enormous"))]),
        ..holding(recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]))
    };
    let (code, json) = ready_run(&unknown, 'a', &pack);
    assert_eq!((code, &json["error"]), (3, &"invalid".into()));
    assert!(
        json["message"].as_str().unwrap().contains("enormous"),
        "{json}"
    );
}

#[test]
#[trace("FR-081-AC-1")]
fn a_risk_record_that_drops_a_required_method_or_is_malformed_fails_the_pack() {
    for (levels, words) in [
        (
            serde_json::json!([level("low", &["code-review"])]),
            "leaves out gap-analysis",
        ),
        (serde_json::json!([]), "no risk level"),
        (
            serde_json::json!([
                level("low", &["code-review", "gap-analysis"]),
                level("low", &["code-review", "gap-analysis"]),
            ]),
            "declared twice",
        ),
        (
            serde_json::json!([level(
                "low",
                &["code-review", "gap-analysis", "gap-analysis"]
            )]),
            "twice",
        ),
        (
            serde_json::json!([level("low", &["code-review", "gap-analysis", ""])]),
            "blank",
        ),
        (
            serde_json::json!([{ "name": "low", "review_methods": [] }]),
            "missing field",
        ),
        (
            {
                let mut extra = level("low", &["code-review", "gap-analysis"]);
                extra["threshold"] = 3.into();
                serde_json::json!([extra])
            },
            "unknown field `threshold`",
        ),
        (
            serde_json::json!([level("", &["code-review", "gap-analysis"])]),
            "the risk level name \"\" is blank",
        ),
        (
            serde_json::json!([level("very high", &["code-review", "gap-analysis"])]),
            "holds a space",
        ),
    ] {
        let dir = risk_pack(&levels);
        let error = crate::flow::pack::Pack::load(dir.path()).unwrap_err();
        assert!(error.message.contains(words), "{words}: {error}");
        assert!(error.message.contains("risk.json"), "{error}");
    }
    let dir = risk_pack(&two_levels());
    for (lists, words) in [
        (
            serde_json::json!({ "size_inputs": ["files", "files"] }),
            "size_inputs lists files twice",
        ),
        (
            serde_json::json!({ "complexity_factors": ["a b"] }),
            "complexity_factors has the blank or spaced name",
        ),
        (
            serde_json::json!({ "size_input": ["files"] }),
            "unknown field `size_input`",
        ),
    ] {
        let mut record = serde_json::json!({ "levels": two_levels() });
        record
            .as_object_mut()
            .unwrap()
            .extend(lists.as_object().unwrap().clone());
        std::fs::write(dir.path().join("risk.json"), record.to_string()).unwrap();
        let error = crate::flow::pack::Pack::load(dir.path()).unwrap_err();
        assert!(error.message.contains(words), "{words}: {error}");
    }
    let record = serde_json::json!({
        "levels": two_levels(),
        "size_inputs": ["files", "diff_lines"],
        "complexity_factors": ["migration"],
    });
    std::fs::write(dir.path().join("risk.json"), record.to_string()).unwrap();
    let loaded = crate::flow::pack::Pack::load(dir.path()).unwrap();
    assert_eq!(loaded.size_inputs, ["files", "diff_lines"]);
    assert_eq!(loaded.complexity_factors, ["migration"]);
    let names = loaded
        .risk_levels
        .iter()
        .map(|level| level.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, ["low", "high"]);
    assert_eq!(loaded.risk_level("high").map(|(rank, _)| rank), Some(1));
}
