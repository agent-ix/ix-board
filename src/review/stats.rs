// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review stats`: review methods, rounds, findings by severity and the findings a fix
//! introduced, per ticket, from the structured review records on the tickets. Only the
//! marker lines and data blocks are read; ticket prose counts for nothing.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::record::{self, Records, Severity};
use crate::tracker::Tracker;

/// Findings counted by severity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BySeverity {
    /// Findings of severity `high`.
    pub high: u64,
    /// Findings of severity `medium`.
    pub medium: u64,
    /// Findings of severity `low`.
    pub low: u64,
}

impl BySeverity {
    fn add(&mut self, severity: Severity) {
        match severity {
            Severity::High => self.high += 1,
            Severity::Medium => self.medium += 1,
            Severity::Low => self.low += 1,
        }
    }

    fn sum(&mut self, other: Self) {
        self.high += other.high;
        self.medium += other.medium;
        self.low += other.low;
    }
}

/// One live review record and the fix rounds bound to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewStats {
    /// `SR-NNN`.
    pub sr_id: String,
    /// The pull request, `name#n`.
    pub pr: String,
    /// The review method.
    pub method: String,
    /// Findings the review raised, by severity.
    pub findings: BySeverity,
    /// Distinct disposition rounds recorded for it.
    pub rounds: u64,
    /// Findings the fix rounds introduced, by severity.
    pub fix_introduced: BySeverity,
}

/// The sums over a set of reviews.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    /// Live review records.
    pub reviews: u64,
    /// Disposition rounds over all reviews.
    pub rounds: u64,
    /// Distinct (pull request, head) pairs the reviews and their dispositions name: the
    /// `review_rounds` a change pack counts, one count per change.
    pub heads: u64,
    /// Those pairs, `repo:pr@head`, so tickets that share a pull request count its heads once.
    pub head_keys: BTreeSet<String>,
    /// Review records by method.
    pub methods: BTreeMap<String, u64>,
    /// Findings the reviews raised, by severity.
    pub findings: BySeverity,
    /// Findings the fix rounds introduced, by severity.
    pub fix_introduced: BySeverity,
}

impl Totals {
    fn merge(&mut self, other: &Self) {
        self.reviews += other.reviews;
        self.rounds += other.rounds;
        self.head_keys.extend(other.head_keys.iter().cloned());
        self.heads = self.head_keys.len() as u64;
        for (method, n) in &other.methods {
            *self.methods.entry(method.clone()).or_default() += n;
        }
        self.findings.sum(other.findings);
        self.fix_introduced.sum(other.fix_introduced);
    }

    fn add(&mut self, review: &ReviewStats) {
        self.reviews += 1;
        self.rounds += review.rounds;
        *self.methods.entry(review.method.clone()).or_default() += 1;
        self.findings.sum(review.findings);
        self.fix_introduced.sum(review.fix_introduced);
    }
}

/// A record that was not counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skipped {
    /// The tracker comment.
    pub comment_id: String,
    /// Why it could not be read as a record, or that it lost its SR id.
    pub reason: String,
}

/// One ticket's review figures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketStats {
    /// The ticket identifier.
    pub ticket: String,
    /// Live reviews with their rounds.
    pub reviews: Vec<ReviewStats>,
    /// The sums over `reviews`.
    pub totals: Totals,
    /// Records left out: unreadable ones and collision losers.
    pub skipped: Vec<Skipped>,
}

/// A ticket that could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unreadable {
    /// The ticket key asked for.
    pub ticket: String,
    /// The tracker's error.
    pub error: String,
}

/// The report over every ticket asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Tickets read, in the order asked.
    pub tickets: Vec<TicketStats>,
    /// The sums over every ticket read.
    pub totals: Totals,
    /// Tickets that could not be read.
    pub unreadable: Vec<Unreadable>,
}

/// One ticket's figures from its parsed records.
#[implements("FR-082-AC-1", "FR-082-AC-2", "FR-082-AC-3", "FR-084-AC-13")]
pub(crate) fn ticket_stats(ticket: &str, records: &Records) -> TicketStats {
    let mut reviews = Vec::new();
    let mut totals = Totals::default();
    let mut heads: BTreeSet<String> = BTreeSet::new();
    for review in &records.reviews {
        let mut findings = BySeverity::default();
        for f in &review.data.findings {
            findings.add(f.severity);
        }
        let bound = record::bound(records, review);
        let at = |head: &str| format!("{}:{}@{head}", review.repo, review.pr);
        heads.insert(at(&review.head));
        heads.extend(bound.iter().map(|d| at(&d.head)));
        let rounds: BTreeSet<u64> = bound.iter().map(|d| d.round).collect();
        // A finding id repeated in a later round counts once.
        let mut introduced: BTreeMap<&str, Severity> = BTreeMap::new();
        for d in &bound {
            for f in &d.data.new_findings {
                introduced.entry(f.fnd.as_str()).or_insert(f.severity);
            }
        }
        let mut fix_introduced = BySeverity::default();
        for severity in introduced.into_values() {
            fix_introduced.add(severity);
        }
        let stats = ReviewStats {
            sr_id: record::sr_id(review.sr),
            pr: review.pr.clone(),
            method: review.method.clone(),
            findings,
            rounds: rounds.len() as u64,
            fix_introduced,
        };
        totals.add(&stats);
        reviews.push(stats);
    }
    totals.heads = heads.len() as u64;
    totals.head_keys = heads;
    let mut skipped: Vec<Skipped> = records
        .invalid
        .iter()
        .map(|i| Skipped {
            comment_id: i.comment_id.clone(),
            reason: i.reason.clone(),
        })
        .collect();
    skipped.extend(records.lost.iter().map(|l| Skipped {
        comment_id: l.comment_id.clone(),
        reason: format!("lost its SR id to {}", l.winner_comment_id),
    }));
    TicketStats {
        ticket: ticket.to_owned(),
        reviews,
        totals,
        skipped,
    }
}

/// Read each ticket's review records and report the figures. A ticket named twice is read once.
#[implements("FR-082-AC-4", "FR-082-AC-5")]
pub(crate) fn report(tracker: &dyn Tracker, tickets: &[String]) -> Report {
    let mut report = Report::default();
    let mut seen = BTreeSet::new();
    for key in tickets.iter().filter(|key| seen.insert(key.as_str())) {
        match tracker.ticket(key) {
            Ok(ticket) => {
                let stats = ticket_stats(&ticket.identifier, &record::read(&ticket.comments));
                report.totals.merge(&stats.totals);
                report.tickets.push(stats);
            }
            Err(error) => report.unreadable.push(Unreadable {
                ticket: key.clone(),
                error,
            }),
        }
    }
    report
}

/// 0 when every ticket was read, 4 otherwise.
#[implements("FR-082-AC-5")]
pub(crate) fn exit_status(report: &Report) -> u8 {
    if report.unreadable.is_empty() { 0 } else { 4 }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::{
        MarkerComment,
        review::record::{
            Check, Confidence, Disposition, DispositionData, Finding, MarkerKind, Outcome,
            Provenance, ReviewData, data_section, marker,
        },
        tracker::{LabelChange, Ticket},
    };

    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn provenance() -> Provenance {
        Provenance {
            repo: "example-org/example-repo".into(),
            visibility: "private".into(),
            quoin: "1.0.0".into(),
            module: "m@v1".into(),
            model: "model-x".into(),
            run: "run-1".into(),
        }
    }

    fn finding(fnd: &str, severity: Severity) -> Finding {
        Finding {
            fnd: fnd.into(),
            severity,
            confidence: Confidence::High,
            method: "code-review".into(),
            check: Check::CodeBug,
            artifact_id: "src/lib.rs:f".into(),
            related_ids: vec![],
            path: "src/lib.rs".into(),
            lines: "1".into(),
            excerpt: "x".into(),
            finding: "wrong".into(),
            outside_diff_failure: None,
            test_id: None,
            claimed_ac: None,
            correct_ac: None,
        }
    }

    fn comment(id: &str, minute: u32, body: String) -> MarkerComment {
        MarkerComment {
            id: Some(id.into()),
            created_at: Some(format!("2026-01-01T00:{minute:02}:00Z")),
            body,
        }
    }

    fn review(id: &str, minute: u32, sr: &str, method: &str, found: Vec<Finding>) -> MarkerComment {
        review_at(id, minute, sr, method, found, HEAD)
    }

    fn review_at(
        id: &str,
        minute: u32,
        sr: &str,
        method: &str,
        found: Vec<Finding>,
        head: &str,
    ) -> MarkerComment {
        let kind = MarkerKind::Review {
            method,
            lang: "rust",
            pr: "example-repo#7",
        };
        let data = ReviewData {
            clean: found.is_empty(),
            scope: vec![],
            findings: found,
            bindings: vec![],
        };
        let body = format!(
            "{}\n\n{}",
            marker(&provenance(), sr, head, &kind).unwrap(),
            data_section(&data).unwrap()
        );
        comment(id, minute, body)
    }

    fn round(id: &str, minute: u32, sr: &str, n: u64, introduced: Vec<Finding>) -> MarkerComment {
        round_at(id, minute, sr, n, introduced, HEAD)
    }

    fn round_at(
        id: &str,
        minute: u32,
        sr: &str,
        n: u64,
        introduced: Vec<Finding>,
        head: &str,
    ) -> MarkerComment {
        let kind = MarkerKind::Dispositions {
            pr: "example-repo#7",
            round: n,
            mergeable: false,
        };
        let data = DispositionData {
            dispositions: vec![Disposition {
                fnd: "FND-001".into(),
                outcome: Outcome::Fixed,
                after_excerpt: Some("y".into()),
                reason: None,
            }],
            new_findings: introduced,
        };
        let body = format!(
            "{}\n\n{}",
            marker(&provenance(), sr, head, &kind).unwrap(),
            data_section(&data).unwrap()
        );
        comment(id, minute, body)
    }

    struct Fake(Vec<MarkerComment>);

    impl Tracker for Fake {
        fn ticket(&self, key: &str) -> Result<Ticket, String> {
            if key == "EX-404" {
                return Err("ticket EX-404 not found".into());
            }
            Ok(Ticket {
                id: "issue-1".into(),
                identifier: key.into(),
                team_id: "t".into(),
                labels: vec![],
                comments: self.0.clone(),
            })
        }
        fn post_comment(&self, _: &str, _: &str) -> Result<String, String> {
            Err("read only".into())
        }
        fn comment_body(&self, _: &str) -> Result<String, String> {
            Err("read only".into())
        }
        fn ensure_label(&self, _: &Ticket, _: &str) -> Result<LabelChange, String> {
            Err("read only".into())
        }
        fn remove_label(&self, _: &Ticket, _: &str) -> Result<(), String> {
            Err("read only".into())
        }
    }

    fn comments() -> Vec<MarkerComment> {
        vec![
            review(
                "c1",
                1,
                "SR-001",
                "code-review",
                vec![
                    finding("FND-001", Severity::High),
                    finding("FND-002", Severity::Medium),
                ],
            ),
            review("c2", 2, "SR-002", "gap-analysis", vec![]),
            round(
                "c3",
                3,
                "SR-001",
                1,
                vec![finding("FND-003", Severity::Medium)],
            ),
            round(
                "c4",
                4,
                "SR-001",
                2,
                vec![finding("FND-003", Severity::Medium)],
            ),
            comment("c5", 5, "Prose: three high findings, ten rounds.".into()),
            round("c4b", 4, "SR-001", 1, vec![]),
        ]
    }

    #[trace("FR-082-AC-1")]
    #[test]
    fn counts_methods_and_findings_by_severity_per_review() {
        let stats = ticket_stats("EX-1", &record::read(&comments()));
        assert_eq!(stats.reviews.len(), 2);
        assert_eq!(stats.reviews[0].method, "code-review");
        assert_eq!(
            stats.reviews[0].findings,
            BySeverity {
                high: 1,
                medium: 1,
                low: 0
            }
        );
        assert_eq!(stats.reviews[1].findings, BySeverity::default());
        assert_eq!(stats.totals.methods["gap-analysis"], 1);
        assert_eq!(stats.totals.reviews, 2);
    }

    #[trace("FR-082-AC-2")]
    #[test]
    fn counts_rounds_and_a_finding_a_fix_introduced_once() {
        let stats = ticket_stats("EX-1", &record::read(&comments()));
        assert_eq!(stats.reviews[0].rounds, 2);
        assert_eq!(stats.reviews[0].fix_introduced.medium, 1);
        assert_eq!(stats.reviews[1].rounds, 0);
        assert_eq!(stats.totals.rounds, 2);
        assert_eq!(stats.totals.fix_introduced.medium, 1);
    }

    #[trace("FR-084-AC-13")]
    #[test]
    fn heads_are_the_distinct_heads_reviewed() {
        const OTHER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        const THIRD: &str = "cccccccccccccccccccccccccccccccccccccccc";
        let mut all = vec![
            review("c1", 1, "SR-001", "code-review", vec![]),
            review("c2", 2, "SR-002", "gap-analysis", vec![]),
            review_at("c3", 3, "SR-003", "code-review", vec![], OTHER),
        ];
        assert_eq!(ticket_stats("EX-1", &record::read(&all)).totals.heads, 2);
        all.push(round_at("c4", 4, "SR-001", 1, vec![], THIRD));
        let stats = ticket_stats("EX-1", &record::read(&all));
        assert_eq!(stats.totals.reviews, 3);
        assert_eq!(stats.totals.heads, 3);
        let both = report(&Fake(all), &["EX-1".to_owned(), "EX-2".to_owned()]);
        assert_eq!(both.totals.heads, 3);
    }

    #[trace("FR-082-AC-3")]
    #[test]
    fn an_unreadable_or_losing_record_is_listed_and_not_counted() {
        let mut all = comments();
        all.push(comment(
            "c6",
            6,
            "<!-- reviewer repo=example-org/example-repo id=SR-009 -->\nno data".into(),
        ));
        all.push(review("c7", 7, "SR-002", "code-review", vec![]));
        let stats = ticket_stats("EX-1", &record::read(&all));
        assert_eq!(stats.totals.reviews, 2);
        let skipped: Vec<&str> = stats
            .skipped
            .iter()
            .map(|s| s.comment_id.as_str())
            .collect();
        assert!(
            skipped.contains(&"c6") && skipped.contains(&"c7"),
            "{skipped:?}"
        );
    }

    #[trace("FR-082-AC-4")]
    #[test]
    fn a_ticket_that_cannot_be_read_does_not_stop_the_rest() {
        let tickets = vec!["EX-404".to_owned(), "EX-1".to_owned()];
        let report = report(&Fake(comments()), &tickets);
        assert_eq!(report.unreadable.len(), 1);
        assert_eq!(report.unreadable[0].ticket, "EX-404");
        assert_eq!(report.tickets.len(), 1);
        assert_eq!(report.totals.reviews, 2);
        assert_eq!(report.totals.findings.high, 1);
    }

    #[trace("FR-082-AC-5")]
    #[test]
    fn exit_is_4_only_when_a_ticket_was_unreadable_and_a_repeat_counts_once() {
        let tickets = vec!["EX-1".to_owned(), "EX-1".to_owned()];
        let ok = report(&Fake(comments()), &tickets);
        assert_eq!(ok.tickets.len(), 1);
        assert_eq!(ok.totals.reviews, 2);
        assert_eq!(exit_status(&ok), 0);
        let bad = report(&Fake(comments()), &["EX-404".to_owned()]);
        assert_eq!(exit_status(&bad), 4);
    }
}
