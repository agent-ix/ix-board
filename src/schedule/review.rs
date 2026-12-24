// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The reader rules of `spec-objects-quality` FR-004 and FR-001: for one plan, one covered
//! record and one evaluation date, which review is the last, when the next is due, which
//! criteria were not checked and which findings are open. Nothing here names a plan, a role
//! or a limit: all of it comes from the records.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use serde::Serialize;

use super::duration::IsoDuration;
use super::records::{CorrectiveAction, Outcome, Plan, Records, ReviewResult};

/// The last review of a record under a plan.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct LastReview {
    /// The result.
    pub result: String,
    /// Its date.
    pub reviewed_on: NaiveDate,
}

/// A finding that is open.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OpenFinding {
    /// The result that has it.
    pub result: String,
    /// The finding.
    pub finding: String,
    /// False when that result is not a review under the plan (another role, not assessed).
    pub result_counts: bool,
    /// Why it is open.
    pub reason: String,
}

/// What the plan says of one record it covers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RecordStatus {
    /// The covered record.
    pub record: String,
    /// The last counted review, if any.
    pub last_review: Option<LastReview>,
    /// The next due date; `None` when it is not known.
    pub next_due: Option<NaiveDate>,
    /// Why `next_due` is `None`.
    pub next_due_unknown: Option<String>,
    /// The evaluation date is later than the next due date.
    pub overdue: bool,
    /// Criteria with no Scores row in the last review. A `meets` review that has some does not
    /// read as `meets`.
    pub criteria_not_checked: Vec<String>,
    /// Open findings.
    pub open_findings: Vec<OpenFinding>,
}

/// A plan and its records.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PlanStatus {
    /// The plan.
    pub plan: String,
    /// One entry for each covered record.
    pub records: Vec<RecordStatus>,
    /// A fault in the plan itself, such as a cadence that is not a duration.
    pub faults: Vec<String>,
}

/// The result of reading a directory on one date.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Schedule {
    /// The evaluation date.
    pub evaluated_on: NaiveDate,
    /// Every plan.
    pub plans: Vec<PlanStatus>,
    /// Corrective actions whose references to results do not resolve.
    pub unresolved_references: Vec<String>,
    /// Scores rows that follow up a finding that does not resolve.
    pub unresolved_follow_ups: Vec<String>,
    /// Files that could not be read.
    pub unread: Vec<String>,
}

impl Schedule {
    /// True when no covered record is overdue, none has an unknown due date, and nothing is
    /// open or unresolved.
    #[must_use]
    pub fn clean(&self) -> bool {
        !self.plans.is_empty()
            && self.unread.is_empty()
            && self.unresolved_references.is_empty()
            && self.unresolved_follow_ups.is_empty()
            && self.plans.iter().all(|plan| {
                plan.faults.is_empty()
                    && plan.records.iter().all(|record| {
                        !record.overdue
                            && record.next_due.is_some()
                            && record.criteria_not_checked.is_empty()
                            && record.open_findings.is_empty()
                    })
            })
    }
}

/// Applies the reader rules to `records` on `on`.
#[must_use]
pub fn evaluate(records: &Records, on: NaiveDate) -> Schedule {
    let bad_actions = bad_actions(records);
    let plans = records
        .plans
        .iter()
        .map(|plan| plan_status(plan, records, on, &bad_actions))
        .collect();
    Schedule {
        evaluated_on: on,
        plans,
        unresolved_references: bad_actions.iter().map(|a| (*a).to_owned()).collect(),
        unresolved_follow_ups: unresolved_follow_ups(records, on),
        unread: records.unread.clone(),
    }
}

fn plan_status(plan: &Plan, records: &Records, on: NaiveDate, bad: &BTreeSet<&str>) -> PlanStatus {
    let mut faults = Vec::new();
    let cadence = plan
        .cadence
        .as_deref()
        .map(|text| IsoDuration::parse(text, false));
    let cadence = match cadence {
        Some(Ok(duration)) => Some(duration),
        Some(Err(error)) => {
            faults.push(error);
            None
        }
        None => None,
    };
    for rubric in &plan.rubrics {
        if !records.rubrics.contains_key(rubric) {
            faults.push(format!(
                "rubric {rubric} is not among the records: its checks are unknown"
            ));
        }
    }
    let records = plan
        .covers
        .iter()
        .map(|record| record_status(plan, record, cadence, records, on, bad))
        .collect();
    PlanStatus {
        plan: plan.id.clone(),
        records,
        faults,
    }
}

/// Counted results of a record under a plan, oldest first by date and then id as text.
fn counted<'a>(
    plan: &Plan,
    record: &str,
    records: &'a Records,
    on: NaiveDate,
) -> Vec<&'a ReviewResult> {
    let mut found: Vec<_> = following(plan, record, records, on)
        .into_iter()
        .filter(|result| counts(plan, result))
        .collect();
    found.sort_by(|a, b| (a.reviewed_on, &a.id).cmp(&(b.reviewed_on, &b.id)));
    found
}

fn counts(plan: &Plan, result: &ReviewResult) -> bool {
    result.outcome != Outcome::NotAssessed && result.reviewer_role == plan.reviewer_role
}

/// Results that follow the plan, review the record and are not dated after `on`.
fn following<'a>(
    plan: &Plan,
    record: &str,
    records: &'a Records,
    on: NaiveDate,
) -> Vec<&'a ReviewResult> {
    records
        .results
        .iter()
        .filter(|result| {
            result.plan.as_deref() == Some(plan.id.as_str())
                && result.reviews.iter().any(|reviewed| reviewed == record)
                && result.reviewed_on <= on
        })
        .collect()
}

fn record_status(
    plan: &Plan,
    record: &str,
    cadence: Option<IsoDuration>,
    records: &Records,
    on: NaiveDate,
    bad: &BTreeSet<&str>,
) -> RecordStatus {
    let counted = counted(plan, record, records, on);
    let last = counted.last().copied();
    let (next_due, unknown) = next_due(plan, last, cadence);
    RecordStatus {
        record: record.to_owned(),
        last_review: last.map(|result| LastReview {
            result: result.id.clone(),
            reviewed_on: result.reviewed_on,
        }),
        overdue: next_due.is_some_and(|due| on > due),
        next_due,
        next_due_unknown: unknown,
        criteria_not_checked: last
            .map_or_else(Vec::new, |result| not_checked(plan, result, records)),
        open_findings: open_findings(plan, record, records, on, bad),
    }
}

fn next_due(
    plan: &Plan,
    last: Option<&ReviewResult>,
    cadence: Option<IsoDuration>,
) -> (Option<NaiveDate>, Option<String>) {
    let unknown = |why: &str| (None, Some(why.to_owned()));
    match (last, cadence) {
        (None, _) => plan.next_review.map_or_else(
            || unknown("no review and no next_review"),
            |d| (Some(d), None),
        ),
        (Some(last), Some(cadence)) => cadence
            .after_date(last.reviewed_on)
            .map_or_else(|| unknown("the date overflows"), |d| (Some(d), None)),
        (Some(last), None) => match plan.next_review {
            Some(next) if next > last.reviewed_on => (Some(next), None),
            _ => unknown("no usable cadence and next_review is not after the last review"),
        },
    }
}

/// The criteria of a plan are its `## Criteria` and every check of each rubric it is assessed
/// against. A rubric that is not among the records has checks that cannot be named; the plan
/// reports that as a fault.
fn not_checked(plan: &Plan, last: &ReviewResult, records: &Records) -> Vec<String> {
    let rubric_checks = plan
        .rubrics
        .iter()
        .filter_map(|rubric| records.rubrics.get(rubric))
        .flatten();
    plan.criteria
        .iter()
        .chain(rubric_checks)
        .filter(|criterion| !last.scores.iter().any(|score| &score.check == *criterion))
        .cloned()
        .collect()
}

/// `RR-001#FND-001` as `("RR-001", "FND-001")`.
fn follow_up(check: &str) -> Option<(&str, &str)> {
    let (record, finding) = check.split_once('#')?;
    (finding.starts_with("FND-") && finding[4..].chars().all(|c| c.is_ascii_digit()))
        .then_some((record, finding))
}

fn open_findings(
    plan: &Plan,
    record: &str,
    records: &Records,
    on: NaiveDate,
    bad: &BTreeSet<&str>,
) -> Vec<OpenFinding> {
    let mut results = following(plan, record, records, on);
    results.sort_by(|a, b| (a.reviewed_on, &a.id).cmp(&(b.reviewed_on, &b.id)));
    // (result, finding) -> (open, reason)
    let mut state: BTreeMap<(&str, &str), (bool, String, NaiveDate)> = BTreeMap::new();
    for result in &results {
        apply_follow_ups(&mut state, result, plan);
        record_own_findings(&mut state, result);
    }
    for ((result, finding), entry) in &mut state {
        if let Some(reason) = forced_open(records, &results, result, finding, bad)
            .or_else(|| blocking_action(records, result, finding, on))
        {
            *entry = (true, reason, entry.2);
        } else if entry.0
            && let Some(reason) = closing_action(records, result, finding, entry.2, on, bad)
        {
            *entry = (false, reason, entry.2);
        }
    }
    state
        .into_iter()
        .filter(|(_, (open, _, _))| *open)
        .map(|((result, finding), (_, reason, _))| OpenFinding {
            result: result.to_owned(),
            finding: finding.to_owned(),
            result_counts: results.iter().any(|r| r.id == result && counts(plan, r)),
            reason,
        })
        .collect()
}

/// A finding is open from its result, and open again from each later follow-up with `not-met`.
/// A later counted `met` closes it; one result that says both says `not-met`.
fn apply_follow_ups<'a>(
    state: &mut BTreeMap<(&'a str, &'a str), (bool, String, NaiveDate)>,
    result: &'a ReviewResult,
    plan: &Plan,
) {
    let mut verdicts: BTreeMap<(&str, &str), (bool, bool)> = BTreeMap::new();
    for score in &result.scores {
        if let Some(key) = follow_up(&score.check) {
            let entry = verdicts.entry(key).or_default();
            if score.met {
                entry.0 = true;
            } else {
                entry.1 = true;
            }
        }
    }
    for (key, (met, not_met)) in verdicts {
        let Some(entry) = state.get_mut(&key) else {
            continue;
        };
        if not_met {
            *entry = (
                true,
                format!("{} follows it up with not-met", result.id),
                result.reviewed_on,
            );
        } else if met && counts(plan, result) {
            *entry = (
                false,
                format!("{} follows it up with met", result.id),
                entry.2,
            );
        }
    }
}

fn record_own_findings<'a>(
    state: &mut BTreeMap<(&'a str, &'a str), (bool, String, NaiveDate)>,
    result: &'a ReviewResult,
) {
    for finding in &result.findings {
        state.insert(
            (result.id.as_str(), finding.id.as_str()),
            (
                finding.disposition == "open",
                format!("disposition {}", finding.disposition),
                result.reviewed_on,
            ),
        );
    }
}

/// A finding that stays open whatever a follow-up says: its result has the id twice, or a
/// corrective action whose references do not resolve names its result.
fn forced_open(
    records: &Records,
    results: &[&ReviewResult],
    result: &str,
    finding: &str,
    bad: &BTreeSet<&str>,
) -> Option<String> {
    let twice = results
        .iter()
        .filter(|r| r.id == result)
        .any(|r| r.findings.iter().filter(|f| f.id == finding).count() > 1);
    if twice {
        return Some("the result has two findings with this id".to_owned());
    }
    records
        .actions
        .iter()
        .find(|action| bad.contains(action.id.as_str()) && mentions(action, result))
        .map(|action| {
            format!(
                "{} names the result with a reference that does not resolve",
                action.id
            )
        })
}

fn mentions(action: &CorrectiveAction, result: &str) -> bool {
    action.addresses.iter().any(|id| id == result)
        || action
            .sources
            .iter()
            .any(|(kind, record)| kind == "review" && record.split('#').next() == Some(result))
}

/// A closed action that does not read as open and was last checked after the newest result
/// that has or follows up the finding.
fn closing_action(
    records: &Records,
    result: &str,
    finding: &str,
    newest: NaiveDate,
    on: NaiveDate,
    bad: &BTreeSet<&str>,
) -> Option<String> {
    records
        .actions
        .iter()
        .filter(|action| action.stage == "closed" && !bad.contains(action.id.as_str()))
        .filter(|action| names(action, result, finding))
        .find(|action| {
            action
                .checked_on
                .last()
                .is_some_and(|checked| *checked > newest)
        })
        .filter(|action| !reads_open(action, on))
        .map(|action| format!("{} is closed and was checked after the review", action.id))
}

/// A corrective action names a finding by its own Sources row, or the whole result.
fn names(action: &CorrectiveAction, result: &str, finding: &str) -> bool {
    action.sources.iter().any(|(kind, record)| {
        kind == "review" && (record == result || *record == format!("{result}#{finding}"))
    })
}

/// FR-001 reader rules: a `closed` action reads as open when a check is dated after `on`, the
/// newest check is older than a done action, the checks go back in time, or there is none.
fn reads_open(action: &CorrectiveAction, on: NaiveDate) -> bool {
    let checks = &action.checked_on;
    checks
        .last()
        .is_none_or(|last| action.done_on.iter().any(|done| last < done))
        || checks.iter().any(|checked| *checked > on)
        || action.done_on.iter().any(|done| *done > on)
        || checks.windows(2).any(|pair| pair[1] < pair[0])
}

/// An action that names the finding and is neither `closed` nor `cancelled`, or is `closed`
/// but reads as open, keeps it open.
fn blocking_action(
    records: &Records,
    result: &str,
    finding: &str,
    on: NaiveDate,
) -> Option<String> {
    records
        .actions
        .iter()
        .filter(|action| action.stage != "cancelled" && names(action, result, finding))
        .find(|action| action.stage != "closed" || reads_open(action, on))
        .map(|action| format!("{} names it and is not closed", action.id))
}

/// Corrective actions with a `review` source row that does not resolve, or an `addresses`
/// link that no such row names. A `cancelled` action has no effect.
fn bad_actions(records: &Records) -> BTreeSet<&str> {
    records
        .actions
        .iter()
        .filter(|action| action.stage != "cancelled")
        .filter(|action| !resolves(action, records))
        .map(|action| action.id.as_str())
        .collect()
}

fn resolves(action: &CorrectiveAction, records: &Records) -> bool {
    let review_rows: Vec<&str> = action
        .sources
        .iter()
        .filter(|(kind, _)| kind == "review")
        .map(|(_, record)| record.as_str())
        .collect();
    let named: BTreeSet<&str> = review_rows
        .iter()
        .map(|row| row.split('#').next().unwrap_or(row))
        .collect();
    let rows_ok = review_rows.iter().all(|row| {
        let (id, finding) = match row.split_once('#') {
            Some((id, finding)) => (id, Some(finding)),
            None => (*row, None),
        };
        action.addresses.iter().any(|a| a == id)
            && records.results.iter().any(|result| {
                result.id == id
                    && finding
                        .is_none_or(|f| result.findings.iter().filter(|x| x.id == f).count() == 1)
            })
    });
    // Only a review result that the action addresses must be named by a `review` row; it also
    // addresses anomalies, vulnerabilities and incidents, which no row names.
    rows_ok
        && action
            .addresses
            .iter()
            .filter(|id| records.results.iter().any(|result| &result.id == *id))
            .all(|id| named.contains(id.as_str()))
}

fn unresolved_follow_ups(records: &Records, on: NaiveDate) -> Vec<String> {
    let mut out = Vec::new();
    for plan in &records.plans {
        for result in records
            .results
            .iter()
            .filter(|r| r.plan.as_deref() == Some(plan.id.as_str()) && r.reviewed_on <= on)
        {
            for score in &result.scores {
                let Some((record, finding)) = follow_up(&score.check) else {
                    continue;
                };
                if !follow_up_resolves(records, plan, result, record, finding) {
                    out.push(format!("{}: {}", result.id, score.check));
                }
            }
        }
    }
    out
}

fn follow_up_resolves(
    records: &Records,
    plan: &Plan,
    from: &ReviewResult,
    record: &str,
    finding: &str,
) -> bool {
    records.results.iter().any(|earlier| {
        earlier.id == record
            && earlier.plan.as_deref() == Some(plan.id.as_str())
            && (earlier.reviewed_on, &earlier.id) < (from.reviewed_on, &from.id)
            && earlier.findings.iter().filter(|f| f.id == finding).count() == 1
            && earlier.reviews.iter().any(|r| from.reviews.contains(r))
    })
}
