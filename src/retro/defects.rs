// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Post-merge defect attribution from Linear attachments and GitHub merge times.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::json;

use super::metrics::Frame;
use super::sources::{Page, PullRequest, read_all_pages};
use crate::LinearGraphQlSource;
use crate::drift::{format_timestamp, timestamp_epoch};

pub(super) const FOLLOW_UP_DAYS: u64 = 14;
pub(crate) const FOLLOW_UP_SECONDS: f64 = (FOLLOW_UP_DAYS * 86_400) as f64;
const INTRODUCING_ATTACHMENT: &str = "Introduced by";
pub(super) const RATE: &str = "post_merge_defect_rate";
pub(super) const AFFECTED: &str = "post_merge_defect_prs";
pub(super) const ELIGIBLE: &str = "post_merge_eligible_prs";
pub(super) const COVERAGE: &str = "post_merge_defect_attribution_coverage";
pub(super) const IDS: [&str; 4] = [RATE, AFFECTED, ELIGIBLE, COVERAGE];

pub(super) fn describe(
    id: &str,
    repos: &[String],
    teams: &[String],
    window: &str,
) -> (&'static str, String) {
    let rule = match id {
        RATE => {
            "percent of eligible PRs with a confirmed defect; unavailable with incomplete attribution"
        }
        AFFECTED => {
            "distinct eligible PRs explicitly linked from a defect filed after merge through the end of follow-up"
        }
        ELIGIBLE => "distinct PRs whose follow-up ends in the report window",
        COVERAGE => {
            "percent of defect issues with one distinct valid introducing PR link, from filings after the earliest eligible merge through the last follow-up end"
        }
        _ => unreachable!("unknown post-merge defect metric"),
    };
    let source = if id == ELIGIBLE {
        "github"
    } else {
        "linear+github"
    };
    let mut repos = repos.to_vec();
    repos.sort_unstable();
    let mut teams = teams.to_vec();
    teams.sort_unstable();
    (
        source,
        format!(
            "{rule}; follow_up={FOLLOW_UP_DAYS}d; label=defect; attachment={INTRODUCING_ATTACHMENT:?}; repos={}; teams={}; {window}",
            repos.join(","),
            teams.join(",")
        ),
    )
}

const DEFECTS_QUERY: &str = r#"
query PostMergeDefects($after: String, $teams: [String!]!, $since: DateTimeOrDuration!, $until: DateTimeOrDuration!) {
  issues(first: 50, after: $after, includeArchived: true, filter: {
    team: { key: { in: $teams } }
    createdAt: { gte: $since, lte: $until }
    labels: { name: { eq: "defect" } }
    state: { type: { nin: ["canceled", "duplicate"] } }
  }) {
    nodes {
      id createdAt
      attachments(first: 50, filter: { title: { eq: "Introduced by" } }) {
        nodes { title url }
        pageInfo { hasNextPage }
      }
    }
    pageInfo { hasNextPage endCursor }
  }
}"#;

#[derive(Deserialize)]
struct DefectData {
    issues: Connection<RawDefect>,
}

#[derive(Deserialize)]
struct Connection<T> {
    nodes: Vec<T>,
    #[serde(rename = "pageInfo")]
    page_info: PageInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDefect {
    id: String,
    created_at: String,
    attachments: Connection<Attachment>,
}

#[derive(Deserialize)]
struct Attachment {
    title: String,
    url: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct PullKey {
    repo: String,
    number: u64,
}

impl PullKey {
    fn from_url(url: &str) -> Option<Self> {
        let mut parts = url.strip_prefix("https://github.com/")?.split('/');
        let owner = parts.next()?;
        let repo = parts.next()?;
        if ![owner, repo].into_iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        }) || parts.next()? != "pull"
        {
            return None;
        }
        let number = parts.next()?;
        if !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let number = number.parse().ok()?;
        (number > 0 && parts.next().is_none()).then(|| Self {
            repo: format!("{owner}/{repo}").to_ascii_lowercase(),
            number,
        })
    }
}

/// A Linear defect candidate and its explicit introducing PR, if unambiguous.
#[derive(Clone, Debug, PartialEq)]
pub struct DefectCandidate {
    created_at: f64,
    introducing_pr: Option<PullKey>,
}

#[cfg(test)]
impl DefectCandidate {
    /// A defect filed at `created_at`, Unix seconds, that names the pull request at `url`.
    pub(crate) fn filed(created_at: i64, url: Option<&str>) -> Self {
        Self {
            created_at: created_at as f64,
            introducing_pr: url.and_then(PullKey::from_url),
        }
    }
}

impl RawDefect {
    fn candidate(self) -> Result<DefectCandidate, String> {
        let created_at = timestamp_epoch(&self.created_at).map_err(|error| error.to_string())?;
        let introducing_pr = if self.attachments.page_info.has_next_page {
            None
        } else {
            let links: Option<BTreeSet<_>> = self
                .attachments
                .nodes
                .iter()
                .filter(|link| link.title == INTRODUCING_ATTACHMENT)
                .map(|link| PullKey::from_url(&link.url))
                .collect();
            links
                .filter(|links| links.len() == 1)
                .and_then(|links| links.into_iter().next())
        };
        Ok(DefectCandidate {
            created_at,
            introducing_pr,
        })
    }
}

#[implements("FR-024-AC-28")]
pub(crate) fn read_candidates(
    source: &LinearGraphQlSource,
    teams: &[String],
    since: f64,
    until: f64,
) -> Result<Vec<DefectCandidate>, String> {
    let since = format_timestamp(since.floor());
    let until = format_timestamp(until.ceil());
    let issues = read_all_pages(|after| {
        let data: DefectData = source
            .request(
                DEFECTS_QUERY,
                json!({ "after": after, "teams": teams, "since": since, "until": until }),
            )
            .map_err(|error| error.to_string())?;
        Ok(Page {
            items: data.issues.nodes,
            has_next: data.issues.page_info.has_next_page,
            cursor: data.issues.page_info.end_cursor,
        })
    })?;
    let mut candidates = BTreeMap::new();
    for issue in issues {
        let id = issue.id.clone();
        let candidate = issue.candidate()?;
        match candidates.entry(id) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(candidate);
            }
            std::collections::btree_map::Entry::Occupied(entry) if entry.get() != &candidate => {
                return Err(format!(
                    "defect issue {} changed during pagination",
                    entry.key()
                ));
            }
            std::collections::btree_map::Entry::Occupied(_) => {}
        }
    }
    Ok(candidates.into_values().collect())
}

pub(super) type Outcomes = [(&'static str, Result<f64, String>); 4];

#[implements("FR-024-AC-28")]
pub(super) fn measure(
    frame: Frame,
    pulls: Result<&[PullRequest], &str>,
    read_candidates: impl FnOnce(f64, f64) -> Result<Vec<DefectCandidate>, String>,
) -> Outcomes {
    let pulls = match pulls {
        Ok(pulls) => pulls,
        Err(reason) => {
            return IDS.map(|id| (id, Err(format!("GitHub unavailable: {reason}"))));
        }
    };
    let merged = pulls
        .iter()
        .filter_map(|pr| Some((pr.repo.as_str(), pr.number, pr.merged_at?)));
    measure_merged(frame, merged, read_candidates)
}

/// The share of the pull requests `merged` (repository, number, Unix seconds of the merge) whose
/// follow-up ended in the `window` seconds up to `at` that a defect names, and how many those pull
/// requests are.
///
/// # Errors
///
/// The outcome has no share: none of them is over, a defect does not name one pull request, or no
/// defect was filed in the time, which does not show that defects are filed at all.
#[implements("FR-095-AC-12")]
pub(crate) fn escaped<'a>(
    at: i64,
    window: i64,
    merged: impl Iterator<Item = (&'a str, u64, i64)>,
    candidates: Vec<DefectCandidate>,
) -> Result<(f64, usize), String> {
    let frame = Frame {
        now: at as f64,
        window_secs: window.max(0).cast_unsigned(),
        end_exclusive: false,
    };
    let merged = merged.map(|(repo, number, merged_at)| (repo, number, merged_at as f64));
    let [(_, rate), _, (_, eligible), (_, coverage)] =
        measure_merged(frame, merged, |_, _| Ok(candidates));
    let eligible = eligible? as usize;
    if eligible == 0 {
        return Err("no pull request of a planned ticket ended its follow-up".to_owned());
    }
    let rate = rate?;
    coverage.map_err(|_| {
        "no defect was filed in the time, so nothing shows that defects are filed".to_owned()
    })?;
    Ok((rate / 100.0, eligible))
}

fn measure_merged<'a>(
    frame: Frame,
    merged: impl Iterator<Item = (&'a str, u64, f64)>,
    read_candidates: impl FnOnce(f64, f64) -> Result<Vec<DefectCandidate>, String>,
) -> Outcomes {
    let cohort: BTreeMap<_, _> = merged
        .filter(|(_, _, merged_at)| frame.contains(merged_at + FOLLOW_UP_SECONDS))
        .map(|(repo, number, merged_at)| {
            (
                PullKey {
                    repo: repo.to_ascii_lowercase(),
                    number,
                },
                merged_at,
            )
        })
        .collect();

    let empty = || Err("empty population".to_owned());
    let eligible = (ELIGIBLE, Ok(cohort.len() as f64));
    let Some((first, last)) = cohort.values().copied().fold(None, |range, at| {
        Some(range.map_or((at, at), |(first, last): (f64, f64)| {
            (first.min(at), last.max(at))
        }))
    }) else {
        return [
            (RATE, empty()),
            (AFFECTED, Ok(0.0)),
            eligible,
            (COVERAGE, empty()),
        ];
    };

    let candidates = match read_candidates(first, last + FOLLOW_UP_SECONDS) {
        Ok(candidates) => candidates,
        Err(reason) => {
            let unavailable = || Err(format!("Linear unavailable: {reason}"));
            return [
                (RATE, unavailable()),
                (AFFECTED, unavailable()),
                eligible,
                (COVERAGE, unavailable()),
            ];
        }
    };
    let mut candidate_count = 0;
    let mut attributed_count = 0;
    let mut affected = BTreeSet::new();
    for candidate in &candidates {
        if candidate.created_at <= first || candidate.created_at > last + FOLLOW_UP_SECONDS {
            continue;
        }
        candidate_count += 1;
        if let Some(pr) = &candidate.introducing_pr {
            attributed_count += 1;
            if let Some(merged_at) = cohort.get(pr)
                && candidate.created_at > *merged_at
                && candidate.created_at <= merged_at + FOLLOW_UP_SECONDS
            {
                affected.insert(pr);
            }
        }
    }
    let coverage = if candidate_count == 0 {
        empty()
    } else {
        Ok(100.0 * attributed_count as f64 / candidate_count as f64)
    };
    let rate = if attributed_count == candidate_count {
        Ok(100.0 * affected.len() as f64 / cohort.len() as f64)
    } else {
        Err(format!(
            "introducing PR recorded for {attributed_count} of {candidate_count} defect issues"
        ))
    };
    [
        (RATE, rate),
        (AFFECTED, Ok(affected.len() as f64)),
        eligible,
        (COVERAGE, coverage),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    const MERGED: f64 = 1_800_000_000.0;
    const FRAME: Frame = Frame {
        now: MERGED + FOLLOW_UP_SECONDS,
        window_secs: 86_400,
        end_exclusive: false,
    };

    fn pull(number: u64, merged_at: f64) -> PullRequest {
        PullRequest {
            closed_at: Some(merged_at),
            reopen_events: None,
            repo: "agent-ix/ix-board".to_owned(),
            number,
            open: false,
            draft: false,
            created_at: merged_at - 60.0,
            merged_at: Some(merged_at),
            updated_at: merged_at,
            additions: 1,
            deletions: 1,
            review_decision: None,
            force_pushes: None,
        }
    }

    fn candidate(created_at: f64, number: Option<u64>) -> DefectCandidate {
        DefectCandidate {
            created_at,
            introducing_pr: number.and_then(|number| {
                PullKey::from_url(&format!(
                    "https://github.com/Agent-IX/IX-Board/pull/{number}"
                ))
            }),
        }
    }

    #[test]
    #[trace("FR-024-AC-28")]
    fn counts_each_affected_pr_once_and_excludes_unmatured_merges_and_late_defects() {
        let pulls = [
            pull(1, MERGED),
            pull(1, MERGED),
            pull(2, MERGED - 60.0),
            pull(3, MERGED + 1.0),
            pull(4, MERGED - 86_400.0),
        ];
        let outcomes = measure(FRAME, Ok(&pulls), |since, until| {
            assert_eq!(since, MERGED - 60.0);
            assert_eq!(until, FRAME.now);
            Ok(vec![
                candidate(MERGED + 30.0, Some(1)),
                candidate(FRAME.now, Some(1)),
                candidate(MERGED - 60.0, Some(2)),
                candidate(FRAME.now, Some(2)),
                candidate(MERGED + 30.0, Some(3)),
            ])
        });
        assert_eq!(
            outcomes,
            [
                (RATE, Ok(50.0)),
                (AFFECTED, Ok(1.0)),
                (ELIGIBLE, Ok(2.0)),
                (COVERAGE, Ok(100.0))
            ]
        );
    }

    #[test]
    #[trace("FR-024-AC-28")]
    fn incomplete_attribution_hides_rate_and_shows_confirmed_count_and_coverage() {
        let outcomes = measure(FRAME, Ok(&[pull(1, MERGED)]), |_, _| {
            Ok(vec![
                candidate(MERGED + 60.0, Some(1)),
                candidate(MERGED + 60.0, None),
            ])
        });
        assert_eq!(
            outcomes,
            [
                (
                    RATE,
                    Err("introducing PR recorded for 1 of 2 defect issues".to_owned())
                ),
                (AFFECTED, Ok(1.0)),
                (ELIGIBLE, Ok(1.0)),
                (COVERAGE, Ok(50.0)),
            ]
        );
    }

    #[test]
    #[trace("FR-024-AC-28")]
    fn distinguishes_no_merges_no_defects_and_unavailable_sources() {
        let empty = Err("empty population".to_owned());
        assert_eq!(
            measure(FRAME, Ok(&[]), |_, _| panic!(
                "no candidate read for empty cohort"
            )),
            [
                (RATE, empty.clone()),
                (AFFECTED, Ok(0.0)),
                (ELIGIBLE, Ok(0.0)),
                (COVERAGE, empty.clone())
            ]
        );
        let pulls = [pull(1, MERGED)];
        assert_eq!(
            measure(FRAME, Ok(&pulls), |_, _| Ok(vec![])),
            [
                (RATE, Ok(0.0)),
                (AFFECTED, Ok(0.0)),
                (ELIGIBLE, Ok(1.0)),
                (COVERAGE, empty)
            ]
        );
        let failed = || Err("Linear unavailable: stopped before the last page".to_owned());
        assert_eq!(
            measure(FRAME, Ok(&pulls), |_, _| Err(
                "stopped before the last page".to_owned()
            )),
            [
                (RATE, failed()),
                (AFFECTED, failed()),
                (ELIGIBLE, Ok(1.0)),
                (COVERAGE, failed())
            ]
        );
        assert_eq!(
            measure(FRAME, Err("page failed"), |_, _| panic!(
                "GitHub cohort unavailable"
            )),
            IDS.map(|id| (id, Err("GitHub unavailable: page failed".to_owned())))
        );
    }

    #[test]
    #[trace("FR-024-AC-28")]
    fn only_unambiguous_structured_introducing_links_count() {
        let introducing = "https://github.com/agent-ix/ix-board/pull/1";
        let fix = "https://github.com/agent-ix/ix-board/pull/2";
        let decode = |nodes, truncated| {
            serde_json::from_value::<RawDefect>(json!({
                "id": "defect-id",
                "createdAt": "2026-12-01T00:00:00Z",
                "attachments": { "nodes": nodes, "pageInfo": { "hasNextPage": truncated } }
            }))
            .unwrap()
            .candidate()
            .unwrap()
            .introducing_pr
        };
        let marked = json!({ "title": "Introduced by", "url": introducing });
        let unmarked = json!({ "title": "Fix PR", "url": fix });
        assert_eq!(
            decode(json!([marked, marked, unmarked]), false),
            PullKey::from_url(introducing)
        );
        assert_eq!(decode(json!([unmarked]), false), None);
        assert_eq!(decode(json!([marked]), true), None);
        assert_eq!(
            decode(
                json!([marked, { "title": "Introduced by", "url": fix }]),
                false
            ),
            None
        );
        assert_eq!(
            decode(
                json!([{ "title": "Introduced by", "url": "https://github.com.invalid/agent-ix/ix-board/pull/1" }]),
                false
            ),
            None
        );
    }
}
