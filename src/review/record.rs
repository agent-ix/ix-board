// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The dev-team review record: its data block types, its marker line and the
//! reading of a ticket's review and lead records. Readers and the writer share
//! these types, so a posted record reads back as what was sent.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    MarkerComment,
    retro::metrics::{first_line, marker_fields},
    team_metrics::reviews::yaml,
};

/// The label a ticket with a review record carries.
pub(crate) const LABEL: &str = "has-review";
const EXCERPT_LIMIT: usize = 600;

/// How bad a finding is if it ships. `low` is only the SR file's clean placeholder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Wrong or unusable as written.
    High,
    /// Wrong or unsafe on a real edge.
    Medium,
    /// Placeholder only.
    Low,
}

impl Severity {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

/// How sure the reviewer is of a finding at its severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    /// A judgement call.
    Low,
    /// Read and fairly sure.
    Medium,
    /// Reproduced or traced.
    High,
}

/// The kind of check a finding failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[allow(missing_docs)]
pub enum Check {
    Compound,
    Ambiguous,
    UntestableAc,
    Soundness,
    Exceeds,
    TestIntent,
    Trace,
    Coverage,
    CodeBug,
    Other,
}

impl Check {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compound => "compound",
            Self::Ambiguous => "ambiguous",
            Self::UntestableAc => "untestable-ac",
            Self::Soundness => "soundness",
            Self::Exceeds => "exceeds",
            Self::TestIntent => "test-intent",
            Self::Trace => "trace",
            Self::Coverage => "coverage",
            Self::CodeBug => "code-bug",
            Self::Other => "other",
        }
    }
}

/// Whether a scope unit was checked or only read for context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Checked; with no finding it is a recorded clean unit.
    Examined,
    /// Read to understand something else.
    ContextOnly,
}

/// A finding's outcome in one disposition round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// Fixed on the branch.
    Fixed,
    /// Not a defect.
    Rejected,
    /// Out of scope for this pull request.
    Deferred,
    /// Real, shipped unchanged by decision.
    AcceptedNoChange,
    /// Not resolved by the fix round.
    StillOpen,
}

impl Outcome {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Rejected => "rejected",
            Self::Deferred => "deferred",
            Self::AcceptedNoChange => "accepted-no-change",
            Self::StillOpen => "still-open",
        }
    }
}

/// Whether a test's trace tag names the criterion it asserts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraceBinding {
    /// The tag is right.
    Correct,
    /// The tag is wrong; a `trace` finding names the test.
    Wrong,
}

/// One unit the review examined or read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeUnit {
    /// Criterion, statement or code unit id.
    pub id: String,
    /// File holding it.
    pub path: String,
    /// Examined or context only.
    pub role: Role,
    /// Its text, at most 600 characters.
    pub excerpt: String,
}

/// One defect, as the reviewer and dispositions records carry it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Finding {
    pub fnd: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub method: String,
    pub check: Check,
    pub artifact_id: String,
    #[serde(default)]
    pub related_ids: Vec<String>,
    pub path: String,
    pub lines: String,
    pub excerpt: String,
    pub finding: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_diff_failure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed_ac: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct_ac: Option<String>,
}

/// A test-to-criterion binding the review looked at.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Binding {
    pub test_id: String,
    pub ac_id: String,
    pub trace: TraceBinding,
}

/// The data block of a `reviewer` record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ReviewData {
    pub clean: bool,
    pub scope: Vec<ScopeUnit>,
    pub findings: Vec<Finding>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

/// One finding's outcome in a disposition round.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Disposition {
    pub fnd: String,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_excerpt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The data block of a `reviewer-dispositions` record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct DispositionData {
    pub dispositions: Vec<Disposition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_findings: Vec<Finding>,
}

/// The marker fields every record of one reviewer run shares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    /// `owner/name` of the reviewed repository.
    pub repo: String,
    /// `public` or `private`.
    pub visibility: String,
    /// `quoin --version`.
    pub quoin: String,
    /// `<module>@<ref>` of the spec artifacts module.
    pub module: String,
    /// The reviewer's model id.
    pub model: String,
    /// The reviewer invocation id.
    pub run: String,
}

/// The kind-specific marker fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MarkerKind<'a> {
    Review {
        method: &'a str,
        lang: &'a str,
        pr: &'a str,
    },
    Dispositions {
        pr: &'a str,
        round: u64,
        mergeable: bool,
    },
}

/// The tracker comment filter that every comment [`read`] takes for a record of one of `kinds`
/// passes. The marker may have space around it and may be malformed, and still holds both parts.
fn holds_marker(kinds: &[&str]) -> Value {
    let named = kinds
        .iter()
        .map(|kind| json!({"body": {"contains": kind}}))
        .collect::<Vec<_>>();
    json!({"body": {"contains": "<!--"}, "or": named})
}

/// The filter of the `reviewer` and `reviewer-dispositions` records.
#[implements("FR-066-AC-14")]
pub(crate) fn review_filter() -> Value {
    holds_marker(&["reviewer"])
}

/// The filter of every record [`read`] reads, `lead-record` too.
#[implements("FR-066-AC-12")]
pub(crate) fn any_record_filter() -> Value {
    holds_marker(&["reviewer", "lead-record"])
}

/// `SR-NNN` with at least three digits.
pub(crate) fn sr_id(number: u64) -> String {
    format!("SR-{number:03}")
}

/// The number of an `SR-NNN` identifier.
pub(crate) fn sr_number(id: &str) -> Option<u64> {
    let digits = id.strip_prefix("SR-")?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

/// A full lowercase 40-character commit hash.
pub(crate) fn is_full_hash(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `name#n` for `name#n` or `owner/name#n`.
pub(crate) fn pr_key(value: &str) -> Option<String> {
    let short = value.rsplit('/').next()?;
    let (name, number) = short.split_once('#')?;
    let number: u64 = number.parse().ok().filter(|n| *n > 0)?;
    (!name.is_empty() && !name.contains(char::is_whitespace)).then(|| format!("{name}#{number}"))
}

/// The marker line. Every value is checked to hold no whitespace.
#[implements("FR-066-AC-3")]
pub(crate) fn marker(
    provenance: &Provenance,
    id: &str,
    head: &str,
    kind: &MarkerKind<'_>,
) -> Result<String, String> {
    let p = provenance;
    let mut fields: Vec<(&str, String)> = vec![
        ("repo", p.repo.clone()),
        ("visibility", p.visibility.clone()),
        ("quoin", p.quoin.clone()),
        ("module", p.module.clone()),
        ("id", id.to_owned()),
    ];
    match kind {
        MarkerKind::Review { method, lang, pr } => fields.extend([
            ("method", (*method).to_owned()),
            ("lang", (*lang).to_owned()),
            ("pr", (*pr).to_owned()),
            ("head", head.to_owned()),
        ]),
        MarkerKind::Dispositions {
            pr,
            round,
            mergeable,
        } => fields.extend([
            ("pr", (*pr).to_owned()),
            ("round", round.to_string()),
            ("head", head.to_owned()),
            (
                "mergeable",
                if *mergeable { "yes" } else { "no" }.to_owned(),
            ),
        ]),
    }
    fields.extend([("model", p.model.clone()), ("run", p.run.clone())]);
    for (key, value) in &fields {
        if value.is_empty()
            || value.contains(char::is_whitespace)
            || value.contains("-->")
            || value.contains('=')
        {
            return Err(format!(
                "marker field {key} must be non-empty with no whitespace, '=' or '-->'"
            ));
        }
    }
    if !is_full_hash(head) {
        return Err("head must be a full lowercase 40-character commit hash".into());
    }
    let kind = match kind {
        MarkerKind::Review { .. } => "reviewer",
        MarkerKind::Dispositions { .. } => "reviewer-dispositions",
    };
    let body: Vec<String> = fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
    Ok(format!("<!-- {kind} {} -->", body.join(" ")))
}

/// The collapsible data section, fenced wider than any backtick run inside.
#[implements("FR-066-AC-3")]
pub(crate) fn data_section<T: Serialize>(data: &T) -> Result<String, String> {
    let text = serde_yaml::to_string(data).map_err(|e| e.to_string())?;
    let text = text.strip_prefix("---\n").unwrap_or(&text);
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat((longest + 1).max(3));
    Ok(format!(
        "+++ [reviewer data]\n\n{fence}yaml\n{text}{fence}\n\n+++"
    ))
}

fn require(field: &str, value: &str, what: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{what}: {field} is empty"))
    } else {
        Ok(())
    }
}

fn excerpt(value: &str, what: &str) -> Result<(), String> {
    if value.chars().count() > EXCERPT_LIMIT {
        Err(format!(
            "{what}: excerpt exceeds {EXCERPT_LIMIT} characters"
        ))
    } else {
        Ok(())
    }
}

fn is_fnd(value: &str) -> bool {
    value
        .strip_prefix("FND-")
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// The rules a finding meets before it is posted.
#[implements("FR-066-AC-1")]
pub(crate) fn check_finding(f: &Finding) -> Result<(), String> {
    let what = format!("finding {}", f.fnd);
    if !is_fnd(&f.fnd) {
        return Err(format!("{what}: fnd must be FND-NNN"));
    }
    if f.severity == Severity::Low {
        return Err(format!(
            "{what}: severity must be high or medium; low is only the clean placeholder row"
        ));
    }
    for (field, value) in [
        ("method", &f.method),
        ("artifact_id", &f.artifact_id),
        ("path", &f.path),
        ("lines", &f.lines),
        ("excerpt", &f.excerpt),
        ("finding", &f.finding),
    ] {
        require(field, value, &what)?;
    }
    if f.artifact_id.contains([',', ' ']) {
        return Err(format!("{what}: artifact_id names one unit"));
    }
    if f.outside_diff_failure
        .as_deref()
        .is_some_and(|v| v.trim().is_empty())
    {
        return Err(format!("{what}: outside_diff_failure is empty"));
    }
    if f.check == Check::Trace {
        for (field, value) in [
            ("test_id", &f.test_id),
            ("claimed_ac", &f.claimed_ac),
            ("correct_ac", &f.correct_ac),
        ] {
            require(field, value.as_deref().unwrap_or(""), &what)?;
        }
    }
    excerpt(&f.excerpt, &what)
}

/// The rules a review data block meets before it is posted.
#[implements("FR-066-AC-1")]
pub(crate) fn check_review(data: &ReviewData) -> Result<(), String> {
    if data.clean != data.findings.is_empty() {
        return Err("clean must be true exactly when findings is empty".into());
    }
    let mut ids = BTreeSet::new();
    for f in &data.findings {
        check_finding(f)?;
        if !ids.insert(f.fnd.as_str()) {
            return Err(format!("finding {} appears twice", f.fnd));
        }
    }
    for unit in &data.scope {
        let what = format!("scope unit {}", unit.id);
        require("id", &unit.id, &what)?;
        require("path", &unit.path, &what)?;
        require("excerpt", &unit.excerpt, &what)?;
        excerpt(&unit.excerpt, &what)?;
    }
    for b in &data.bindings {
        if b.trace == TraceBinding::Wrong
            && !data
                .findings
                .iter()
                .any(|f| f.check == Check::Trace && f.test_id.as_deref() == Some(&b.test_id))
        {
            return Err(format!(
                "binding {} -> {} is wrong but no trace finding names the test",
                b.test_id, b.ac_id
            ));
        }
    }
    Ok(())
}

/// The rules a disposition data block meets before it is posted.
#[implements("FR-066-AC-5")]
pub(crate) fn check_dispositions(data: &DispositionData) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for d in &data.dispositions {
        let what = format!("disposition {}", d.fnd);
        if !is_fnd(&d.fnd) || !ids.insert(d.fnd.as_str()) {
            return Err(format!("{what}: fnd must be a unique FND-NNN"));
        }
        match d.outcome {
            Outcome::Fixed => {
                let after = d.after_excerpt.as_deref().unwrap_or("");
                require("after_excerpt", after, &what)?;
                excerpt(after, &what)?;
            }
            _ => require("reason", d.reason.as_deref().unwrap_or(""), &what)?,
        }
    }
    for f in &data.new_findings {
        check_finding(f)?;
        if !ids.insert(f.fnd.as_str()) {
            return Err(format!("new finding {} repeats an id of this round", f.fnd));
        }
    }
    Ok(())
}

/// Where and when a record was posted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub comment_id: String,
    pub at_ms: i64,
}

/// A parsed `reviewer` record.
#[derive(Clone, Debug)]
pub(crate) struct ReviewRecord {
    pub stamp: Stamp,
    pub repo: String,
    pub sr: u64,
    pub method: String,
    pub pr: String,
    pub head: String,
    pub data: ReviewData,
}

/// A parsed `reviewer-dispositions` record.
#[derive(Clone, Debug)]
pub(crate) struct DispositionRecord {
    pub stamp: Stamp,
    pub repo: String,
    pub sr: u64,
    /// The pull request, when the marker names one.
    pub pr: Option<String>,
    pub round: u64,
    pub head: String,
    pub mergeable: bool,
    pub data: DispositionData,
}

/// A lead record that can extend review coverage or close findings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LeadKind {
    Rebase { exit: i64 },
    FinalFix { closes: BTreeSet<(u64, String)> },
}

/// A parsed `lead-record` of kind `rebase` or `final-fix`.
#[derive(Clone, Debug)]
pub(crate) struct LeadRecord {
    pub stamp: Stamp,
    pub pr: String,
    pub from: String,
    pub head: String,
    pub kind: LeadKind,
}

/// A marker comment that could not be read as a complete record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Invalid {
    pub comment_id: String,
    /// A review or disposition reached the run check but lacks its provenance.
    pub missing_run: bool,
    /// The pull request the marker names, when it names one.
    pub pr: Option<String>,
    /// The artifact the marker names, when it names one.
    pub artifact: Option<(String, u64)>,
    pub reason: String,
}

/// Every review and lead record on one ticket.
#[derive(Clone, Debug, Default)]
pub(crate) struct Records {
    pub reviews: Vec<ReviewRecord>,
    pub dispositions: Vec<DispositionRecord>,
    pub lead: Vec<LeadRecord>,
    pub invalid: Vec<Invalid>,
    /// Highest SR number named by any `reviewer` or `reviewer-dispositions` marker.
    pub max_sr: Option<u64>,
    /// Reviewer records that lost their SR id to an earlier record: loser comment id to
    /// winner comment id. Every other field of `Records` leaves them out.
    pub losers: BTreeMap<String, String>,
    /// The marker fields of each collision loser, for readers that must report it.
    pub lost: Vec<Lost>,
}

/// A reviewer record that lost its SR id to an earlier one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lost {
    pub comment_id: String,
    pub winner_comment_id: String,
    pub repo: String,
    pub sr: u64,
    pub pr: Option<String>,
    pub method: Option<String>,
}

fn lead_fields(line: &str) -> Option<BTreeMap<&str, &str>> {
    let inner = line
        .trim()
        .strip_prefix("<!--")?
        .trim_end()
        .strip_suffix("-->")?;
    let mut tokens = inner.split_whitespace();
    (tokens.next()? == "lead-record").then_some(())?;
    Some(tokens.filter_map(|t| t.split_once('=')).collect())
}

fn stamp(comment: &MarkerComment) -> Result<Stamp, String> {
    let comment_id = comment.id.clone().ok_or("comment has no id")?;
    let at_ms = comment
        .created_at
        .as_deref()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.timestamp_millis())
        .ok_or("comment has no creation time")?;
    Ok(Stamp { comment_id, at_ms })
}

fn field<'a>(fields: &BTreeMap<&str, &'a str>, key: &str) -> Result<&'a str, String> {
    fields
        .get(key)
        .copied()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("marker has no {key}"))
}

/// The data block of a record body. The YAML is decoded first, so a type error
/// names its field.
pub(crate) fn data_block<T: serde::de::DeserializeOwned>(body: &str) -> Result<T, String> {
    let value: serde_yaml::Value = yaml(body)?;
    serde_yaml::from_value(value).map_err(|e| format!("data block: {e}"))
}

/// Read every review and lead record from a ticket's comments.
#[implements(
    "FR-066-AC-2",
    "FR-066-AC-4",
    "FR-066-AC-9",
    "FR-067-AC-1",
    "FR-088-AC-27"
)]
pub(crate) fn read(comments: &[MarkerComment]) -> Records {
    let stamped: Vec<(Stamp, &MarkerComment)> = comments
        .iter()
        .filter_map(|c| stamp(c).ok().map(|s| (s, c)))
        .collect();
    let losers: BTreeMap<String, String> = sr_id_losers(stamped.iter().map(|(s, c)| Carrier {
        ticket: "",
        at_ms: s.at_ms,
        comment_id: &s.comment_id,
        body: &c.body,
    }))
    .into_iter()
    .map(|(l, w)| (l.to_owned(), w.to_owned()))
    .collect();
    let mut records = Records::default();
    for comment in comments {
        if let Some((id, winner)) = comment.id.as_ref().and_then(|id| losers.get_key_value(id)) {
            if let Some((_, fields)) = marker_fields(first_line(&comment.body)) {
                records.lost.push(Lost {
                    comment_id: id.clone(),
                    winner_comment_id: winner.clone(),
                    repo: fields
                        .get("repo")
                        .map(|r| (*r).to_owned())
                        .unwrap_or_default(),
                    sr: fields
                        .get("id")
                        .and_then(|i| sr_number(i))
                        .unwrap_or_default(),
                    pr: fields.get("pr").and_then(|p| pr_key(p)),
                    method: fields.get("method").map(|m| (*m).to_owned()),
                });
            }
            continue;
        }
        let line = first_line(&comment.body);
        if let Some((kind, fields)) = marker_fields(line) {
            let number = fields.get("id").and_then(|id| sr_number(id));
            if let Some(n) = number {
                records.max_sr = records.max_sr.max(Some(n));
            }
            let pr = fields.get("pr").and_then(|p| pr_key(p));
            let artifact = fields
                .get("repo")
                .zip(number)
                .map(|(r, n)| ((*r).to_owned(), n));
            let mut missing_run = false;
            let parsed = stamp(comment).and_then(|stamp| {
                let repo = field(&fields, "repo")?.to_owned();
                let sr = number.ok_or("marker id is not SR-NNN")?;
                let head = field(&fields, "head")?.to_owned();
                field(&fields, "run").inspect_err(|_| missing_run = true)?;
                if kind == "reviewer" {
                    let method = field(&fields, "method")?.to_owned();
                    if method == "design-note"
                        && fields.get("pr") == Some(&"none")
                        && head == "none"
                        // The shared map collapses repeated keys. A design note
                        // may bypass PR validation only when every field is unambiguous.
                        && line.trim().strip_prefix("<!--").and_then(|marker| marker.strip_suffix("-->"))
                            .is_some_and(|marker| marker.split_whitespace().skip(1).count() == fields.len())
                        && repo.split_once('/').is_some_and(|(owner, name)| {
                            [owner, name].into_iter().all(|part| {
                                !part.is_empty()
                                    && part.bytes().all(|byte| {
                                        byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)
                                    })
                            })
                        })
                    {
                        return Ok(Parsed::DesignNote);
                    }
                    let pr = pr.clone().ok_or("marker pr is not <repo>#<n>")?;
                    let data: ReviewData = data_block(&comment.body)?;
                    Ok(Parsed::Review(ReviewRecord {
                        stamp,
                        repo,
                        sr,
                        method,
                        pr,
                        head,
                        data,
                    }))
                } else {
                    let round = field(&fields, "round")?
                        .parse()
                        .map_err(|_| "marker round is not a number")?;
                    let mergeable = match field(&fields, "mergeable")? {
                        "yes" => true,
                        "no" => false,
                        _ => return Err("marker mergeable is not yes or no".into()),
                    };
                    let data: DispositionData = data_block(&comment.body)?;
                    if fields.contains_key("pr") && pr.is_none() {
                        return Err("marker pr is not <repo>#<n>".into());
                    }
                    Ok(Parsed::Dispositions(DispositionRecord {
                        stamp,
                        repo,
                        sr,
                        pr: pr.clone(),
                        round,
                        head,
                        mergeable,
                        data,
                    }))
                }
            });
            match parsed {
                Ok(Parsed::DesignNote) => {}
                Ok(Parsed::Review(review)) => records.reviews.push(review),
                Ok(Parsed::Dispositions(d)) => records.dispositions.push(d),
                Err(reason) => records.invalid.push(Invalid {
                    comment_id: comment.id.clone().unwrap_or_default(),
                    missing_run,
                    pr,
                    artifact,
                    reason,
                }),
            }
        } else if let Some(fields) = lead_fields(line) {
            let kind = fields.get("kind").copied();
            if !matches!(kind, Some("rebase" | "final-fix")) {
                continue;
            }
            let pr = fields.get("pr").and_then(|p| pr_key(p));
            let parsed = stamp(comment).and_then(|stamp| {
                let pr = pr.clone().ok_or("lead record pr is not <repo>#<n>")?;
                let from = field(&fields, "from")?.to_owned();
                let head = field(&fields, "head")?.to_owned();
                if !is_full_hash(&from) || !is_full_hash(&head) {
                    return Err("lead record from and head must be full commit hashes".into());
                }
                let kind = if kind == Some("rebase") {
                    LeadKind::Rebase {
                        exit: field(&fields, "exit")?
                            .parse()
                            .map_err(|_| "lead record exit is not a number")?,
                    }
                } else {
                    let mut closes = BTreeSet::new();
                    for item in field(&fields, "fnd")?.split(',') {
                        let (sr, fnd) = item
                            .split_once('/')
                            .and_then(|(sr, fnd)| Some((sr_number(sr)?, fnd)))
                            .filter(|(_, fnd)| is_fnd(fnd))
                            .ok_or("lead record fnd is not SR-NNN/FND-NNN")?;
                        closes.insert((sr, fnd.to_owned()));
                    }
                    LeadKind::FinalFix { closes }
                };
                Ok(LeadRecord {
                    stamp,
                    pr,
                    from,
                    head,
                    kind,
                })
            });
            match parsed {
                Ok(record) => records.lead.push(record),
                Err(reason) => records.invalid.push(Invalid {
                    comment_id: comment.id.clone().unwrap_or_default(),
                    missing_run: false,
                    pr,
                    artifact: None,
                    reason,
                }),
            }
        }
    }
    records.losers = losers;
    records
}

enum Parsed {
    DesignNote,
    Review(ReviewRecord),
    Dispositions(DispositionRecord),
}

/// One comment as the SR id ownership rule reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carrier<'a> {
    /// The ticket the comment is on. A caller reading one ticket may pass `""`.
    pub ticket: &'a str,
    /// Creation time in milliseconds.
    pub at_ms: i64,
    /// The tracker comment id.
    pub comment_id: &'a str,
    /// The comment body; only its first line is read.
    pub body: &'a str,
}

/// The SR id ownership rule every reader of reviewer records applies. For one
/// repository on one ticket, an SR id belongs to the earliest `reviewer` marker
/// that carries it (creation time, then comment id). Every later `reviewer` marker
/// with the same repository and SR id is a collision loser, which readers ignore.
/// The rule reads only the marker line, so readers that validate records
/// differently still agree on the owner. Returns loser comment id to winner comment id.
#[implements("FR-066-AC-9", "FR-067-AC-7")]
pub(crate) fn sr_id_losers<'a>(
    comments: impl IntoIterator<Item = Carrier<'a>>,
) -> BTreeMap<&'a str, &'a str> {
    // (ticket, repository, SR number) to (creation time, comment id) of each carrier.
    type Key<'k> = (&'k str, &'k str, u64);
    let mut carriers: BTreeMap<Key<'a>, Vec<(i64, &'a str)>> = BTreeMap::new();
    for c in comments {
        let Some(("reviewer", fields)) = marker_fields(first_line(c.body)) else {
            continue;
        };
        let (Some(repo), Some(sr)) = (
            fields.get("repo"),
            fields.get("id").and_then(|i| sr_number(i)),
        ) else {
            continue;
        };
        carriers
            .entry((c.ticket, repo, sr))
            .or_default()
            .push((c.at_ms, c.comment_id));
    }
    let mut losers = BTreeMap::new();
    for mut list in carriers.into_values() {
        list.sort_unstable();
        let (_, winner) = list[0];
        for (_, loser) in &list[1..] {
            if *loser != winner {
                losers.insert(*loser, winner);
            }
        }
    }
    losers
}

/// The live reviewer records a dispositions record could belong to: same
/// repository and SR id, and the same pull request when the marker names one. A
/// record without `pr` binds only when no collision loser shares its id. Live
/// records hold each SR id once, so there is at most one; a record with none is
/// unbound and closes no finding.
#[implements("FR-067-AC-7")]
pub(crate) fn candidates<'a>(records: &'a Records, d: &DispositionRecord) -> Vec<&'a ReviewRecord> {
    // Without pr= a record binds only to an id with one carrier on the ticket at all.
    if d.pr.is_none()
        && records
            .lost
            .iter()
            .any(|l| l.repo == d.repo && l.sr == d.sr)
    {
        return Vec::new();
    }
    records
        .reviews
        .iter()
        .filter(|r| r.repo == d.repo && r.sr == d.sr && d.pr.as_ref().is_none_or(|p| *p == r.pr))
        .collect()
}

/// The dispositions records bound to exactly this review.
#[implements("FR-066-AC-5", "FR-067-AC-7")]
pub(crate) fn bound<'a>(records: &'a Records, review: &ReviewRecord) -> Vec<&'a DispositionRecord> {
    records
        .dispositions
        .iter()
        .filter(|d| {
            matches!(candidates(records, d).as_slice(),
                [one] if one.stamp.comment_id == review.stamp.comment_id)
        })
        .collect()
}

/// Every finding of one artifact with its latest outcome, before `before_round`
/// when given. A row in a higher round supersedes; within one round the later
/// comment does.
#[implements("FR-066-AC-5", "FR-067-AC-3")]
pub(crate) fn latest_outcomes(
    review: &ReviewRecord,
    dispositions: &[&DispositionRecord],
    before_round: Option<u64>,
) -> BTreeMap<String, Option<Outcome>> {
    let mut findings: BTreeMap<String, Option<Outcome>> = review
        .data
        .findings
        .iter()
        .map(|f| (f.fnd.clone(), None))
        .collect();
    let mut rounds: Vec<&&DispositionRecord> = dispositions
        .iter()
        .filter(|d| before_round.is_none_or(|r| d.round < r))
        .collect();
    rounds.sort_by_key(|d| (d.round, d.stamp.at_ms));
    for d in rounds {
        for f in &d.data.new_findings {
            findings.entry(f.fnd.clone()).or_insert(None);
        }
        for row in &d.data.dispositions {
            findings.insert(row.fnd.clone(), Some(row.outcome));
        }
    }
    findings
}
