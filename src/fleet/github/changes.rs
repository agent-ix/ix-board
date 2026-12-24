// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pull-request facts `flow check` observes: a repository's open and recently merged pull
//! requests, and the last push to a branch from the repository's activity record.

use std::collections::BTreeMap;
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    GraphQl, MAX_SCAN_PAGES, PageInfo, PullRequestReads, USER_AGENT, parse_pull_request_url,
    parse_time_ms, string_literal, valid_repository_part,
};

/// Pull requests read per page. `mergeable` makes GitHub compute a merge, so pages are small.
const PAGE: usize = 50;
/// Reads of `mergeable` after the first, while GitHub is still computing it.
const MERGEABLE_REREADS: usize = 3;
const MERGEABLE_DELAY: Duration = Duration::from_secs(2);
/// Activity entries read per branch, newest first.
const ACTIVITY_ENTRIES: &str = "30";

/// One open or merged pull request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangePullRequest {
    /// `owner/name` of the repository it merges into.
    pub repository: String,
    /// Its number.
    pub number: u64,
    /// Web URL.
    pub url: String,
    /// Title.
    pub title: String,
    /// Head branch name.
    pub head_ref: String,
    /// Head commit.
    pub head: String,
    /// `owner/name` of the repository holding the head branch; `None` when it was deleted.
    pub head_repository: Option<String>,
    /// Whether it is a draft.
    pub draft: bool,
    /// Whether it conflicts with its base; `None` while GitHub has not said.
    pub conflicting: Option<bool>,
    /// Creation time in Unix seconds.
    pub created_at: i64,
    /// Merge time in Unix seconds; `None` while it is open.
    pub merged_at: Option<i64>,
    /// The last change of its draft state: whether it became ready, and when.
    pub draft_change: Option<(bool, i64)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Node {
    number: u64,
    url: String,
    title: String,
    head_ref_name: String,
    head_ref_oid: String,
    is_draft: bool,
    mergeable: String,
    created_at: String,
    merged_at: Option<String>,
    updated_at: String,
    head_repository: Option<HeadRepository>,
    timeline_items: Timeline,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HeadRepository {
    name_with_owner: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Timeline {
    nodes: Vec<TimelineEvent>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TimelineEvent {
    #[serde(rename = "__typename")]
    kind: String,
    created_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Page {
    page_info: PageInfo,
    nodes: Vec<Node>,
}

/// One entry of a repository's activity record. GitHub sends more fields.
#[derive(Deserialize)]
struct Activity {
    activity_type: String,
    timestamp: String,
}

fn seconds(value: &str) -> Result<i64, String> {
    parse_time_ms(value).map(|ms| ms.div_euclid(1000))
}

/// GitHub's `mergeable`: `UNKNOWN` until it has computed the merge.
fn conflicting(mergeable: &str) -> Option<bool> {
    match mergeable {
        "CONFLICTING" => Some(true),
        "MERGEABLE" => Some(false),
        _ => None,
    }
}

impl Node {
    #[implements("FR-071-AC-5")]
    fn read(self, repository: &str) -> Result<ChangePullRequest, String> {
        let draft_change = self
            .timeline_items
            .nodes
            .last()
            .map(|event| {
                let ready = match event.kind.as_str() {
                    "ReadyForReviewEvent" => true,
                    "ConvertToDraftEvent" => false,
                    other => return Err(format!("unexpected timeline event {other}")),
                };
                Ok((ready, seconds(&event.created_at)?))
            })
            .transpose()?;
        Ok(ChangePullRequest {
            repository: repository.to_owned(),
            number: self.number,
            url: self.url,
            title: self.title,
            head_ref: self.head_ref_name,
            head: self.head_ref_oid,
            head_repository: self.head_repository.map(|head| head.name_with_owner),
            draft: self.is_draft,
            conflicting: conflicting(&self.mergeable),
            created_at: seconds(&self.created_at)?,
            merged_at: self.merged_at.as_deref().map(seconds).transpose()?,
            draft_change,
        })
    }
}

/// The fields of [`Node`].
const NODE_FIELDS: &str = "number url title headRefName headRefOid isDraft mergeable createdAt \
     mergedAt updatedAt headRepository { nameWithOwner } \
     timelineItems(last: 1, itemTypes: [READY_FOR_REVIEW_EVENT, CONVERT_TO_DRAFT_EVENT]) { nodes { __typename \
     ... on ReadyForReviewEvent { createdAt } ... on ConvertToDraftEvent { createdAt } } }";

impl GraphQl {
    /// One page of a repository's pull requests in `state`: merged ones most recently updated
    /// first, open ones by creation, so an update during the scan does not reorder them.
    fn change_page(
        &self,
        (owner, name): (&str, &str),
        state: &str,
        cursor: Option<&str>,
    ) -> Result<Page, String> {
        let after = cursor
            .map(|cursor| format!(", after: {}", string_literal(cursor)))
            .unwrap_or_default();
        let order = if state == "MERGED" {
            "UPDATED_AT"
        } else {
            "CREATED_AT"
        };
        let query = format!(
            "query {{ repository(owner: {}, name: {}) {{ pullRequests(states: {state}, first: {PAGE}{after}, \
             orderBy: {{field: {order}, direction: DESC}}) {{ pageInfo {{ hasNextPage endCursor }} \
             nodes {{ {NODE_FIELDS} }} }} }} }}",
            string_literal(owner),
            string_literal(name),
        );
        let response = self.post(&query)?;
        if let Some(error) = response.errors.first() {
            return Err(format!("GitHub GraphQL error: {}", error.message));
        }
        let page = response
            .data
            .as_ref()
            .and_then(|data| data.get("repository"))
            .and_then(|repository| repository.get("pullRequests"))
            .ok_or_else(|| "GitHub repository not readable".to_owned())?;
        Page::deserialize(page).map_err(|error| format!("GitHub pull request response: {error}"))
    }

    /// `mergeable` of each numbered pull request that GitHub has computed by now.
    fn mergeable(
        &self,
        (owner, name): (&str, &str),
        numbers: &[u64],
    ) -> Result<BTreeMap<u64, bool>, String> {
        let mut known = BTreeMap::new();
        for chunk in numbers.chunks(PAGE) {
            let pulls = chunk
                .iter()
                .map(|number| {
                    format!("p{number}: pullRequest(number: {number}) {{ number mergeable }}")
                })
                .collect::<Vec<_>>()
                .join(" ");
            let response = self.post(&format!(
                "query {{ repository(owner: {}, name: {}) {{ {pulls} }} }}",
                string_literal(owner),
                string_literal(name)
            ))?;
            let repository = response
                .data
                .as_ref()
                .and_then(|data| data.get("repository"))
                .and_then(serde_json::Value::as_object);
            for pull in repository.into_iter().flat_map(serde_json::Map::values) {
                let number = pull.get("number").and_then(serde_json::Value::as_u64);
                let mergeable = pull
                    .get("mergeable")
                    .and_then(serde_json::Value::as_str)
                    .and_then(conflicting);
                if let (Some(number), Some(conflicting)) = (number, mergeable) {
                    known.insert(number, conflicting);
                }
            }
        }
        Ok(known)
    }
}

fn repository_parts(repository: &str) -> Result<(&str, &str), String> {
    repository
        .split_once('/')
        .filter(|(owner, name)| valid_repository_part(owner) && valid_repository_part(name))
        .ok_or_else(|| format!("{repository} is not owner/name"))
}

impl PullRequestReads {
    /// Pull request `number` of `repository` (`owner/name`), under the name GitHub gives the
    /// repository, which review records carry.
    ///
    /// # Errors
    ///
    /// It could not be read or decoded, or does not exist.
    #[implements("FR-072-AC-4", "FR-072-AC-5")]
    pub fn change_pull_request(
        &self,
        repository: &str,
        number: u64,
    ) -> Result<ChangePullRequest, String> {
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let (owner, name) = repository_parts(repository)?;
        let response = graphql.post(&format!(
            "query {{ repository(owner: {}, name: {}) {{ pullRequest(number: {number}) {{ {NODE_FIELDS} }} }} }}",
            string_literal(owner),
            string_literal(name)
        ))?;
        if let Some(error) = response.errors.first() {
            return Err(format!("GitHub GraphQL error: {}", error.message));
        }
        let node = response
            .data
            .as_ref()
            .and_then(|data| data.get("repository"))
            .and_then(|repository| repository.get("pullRequest"))
            .ok_or_else(|| "GitHub pull request not readable".to_owned())?;
        let node = Node::deserialize(node)
            .map_err(|error| format!("GitHub pull request response: {error}"))?;
        let key = parse_pull_request_url(&node.url)?;
        node.read(&format!("{}/{}", key.owner, key.name))
    }

    /// Every open pull request of `repository` (`owner/name`) and every one merged at or after
    /// `merged_since` (Unix seconds), ordered by number.
    ///
    /// # Errors
    ///
    /// A page could not be read or decoded; nothing partial is returned.
    #[implements("FR-071-AC-5")]
    pub fn change_pull_requests(
        &self,
        repository: &str,
        merged_since: i64,
    ) -> Result<Vec<ChangePullRequest>, String> {
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let parts = repository_parts(repository)?;
        let mut found = BTreeMap::new();
        for state in ["OPEN", "MERGED"] {
            let mut cursor: Option<String> = None;
            let mut complete = false;
            for _ in 0..MAX_SCAN_PAGES {
                let page = graphql.change_page(parts, state, cursor.as_deref())?;
                let mut older = false;
                for node in page.nodes {
                    // A merge updates the pull request, so none after this one merged later.
                    if state == "MERGED" && seconds(&node.updated_at)? < merged_since {
                        older = true;
                        break;
                    }
                    let change = node.read(repository)?;
                    if state == "OPEN" || change.merged_at.is_some_and(|at| at >= merged_since) {
                        found.insert(change.number, change);
                    }
                }
                if older || !page.page_info.has_next_page {
                    complete = true;
                    break;
                }
                cursor = Some(
                    page.page_info
                        .end_cursor
                        .ok_or("GitHub pull request page omitted the cursor")?,
                );
            }
            if !complete {
                return Err("pull request scan exceeded its page bound".to_owned());
            }
        }
        for _ in 0..MERGEABLE_REREADS {
            let unknown = found
                .values()
                .filter(|change| change.merged_at.is_none() && change.conflicting.is_none())
                .map(|change| change.number)
                .collect::<Vec<_>>();
            if unknown.is_empty() {
                break;
            }
            std::thread::sleep(MERGEABLE_DELAY);
            for (number, conflicting) in graphql.mergeable(parts, &unknown)? {
                if let Some(change) = found.get_mut(&number) {
                    change.conflicting = Some(conflicting);
                }
            }
        }
        Ok(found.into_values().collect())
    }

    /// When `branch` of `repository` last moved, in Unix seconds, from the repository's activity
    /// record; `None` when the record has no entry for it. A branch deletion is not a move.
    ///
    /// # Errors
    ///
    /// The record could not be read or decoded.
    #[implements("FR-071-AC-5")]
    pub fn last_push(&self, repository: &str, branch: &str) -> Result<Option<i64>, String> {
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        repository_parts(repository)?;
        let base = graphql
            .endpoint
            .strip_suffix("/graphql")
            .ok_or("GitHub endpoint has no REST base")?;
        let response = graphql
            .client
            .get(format!("{base}/repos/{repository}/activity"))
            .query(&[
                ("ref", format!("refs/heads/{branch}").as_str()),
                ("per_page", ACTIVITY_ENTRIES),
            ])
            .bearer_auth(&graphql.token)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .map_err(|error| format!("GitHub activity read: {error}"))?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("GitHub activity read: HTTP {status}"));
        }
        let entries: Vec<Activity> = response
            .json()
            .map_err(|error| format!("GitHub activity response: {error}"))?;
        entries
            .iter()
            .filter(|entry| entry.activity_type != "branch_deletion")
            .map(|entry| seconds(&entry.timestamp))
            .try_fold(None, |latest: Option<i64>, at| {
                at.map(|at| Some(latest.map_or(at, |latest| latest.max(at))))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixture;
    use super::*;
    use ix_trace_rs::trace;

    fn reads(address: std::net::SocketAddr) -> PullRequestReads {
        PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        )
    }

    fn node(number: u64, mergeable: &str, merged_at: Option<&str>, updated_at: &str) -> String {
        serde_json::json!({
            "number": number,
            "url": format!("https://github.com/example-org/example/pull/{number}"),
            "title": "t", "headRefName": "dev/x", "headRefOid": "a".repeat(40),
            "isDraft": false, "mergeable": mergeable,
            "createdAt": "2026-01-01T00:00:00Z", "mergedAt": merged_at, "updatedAt": updated_at,
            "headRepository": {"nameWithOwner": "example-org/example"},
            "timelineItems": {"nodes": [
                {"__typename": "ReadyForReviewEvent", "createdAt": "2026-01-01T01:00:00Z"}
            ]}
        })
        .to_string()
    }

    fn page(nodes: &[String], more: bool) -> String {
        format!(
            r#"{{"data":{{"repository":{{"pullRequests":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}"#,
            nodes.join(",")
        )
    }

    #[test]
    #[trace("FR-071-AC-5")]
    fn open_and_recently_merged_pull_requests_are_read_and_mergeable_is_asked_again() {
        let since = seconds("2026-01-02T00:00:00Z").unwrap();
        let (address, server) = fixture::serve(vec![
            page(
                &[
                    node(1, "CONFLICTING", None, "2026-01-03T00:00:00Z"),
                    node(2, "UNKNOWN", None, "2026-01-03T00:00:00Z"),
                ],
                false,
            ),
            // More pages exist, but this one already reaches past the window.
            page(
                &[
                    node(
                        3,
                        "UNKNOWN",
                        Some("2026-01-02T12:00:00Z"),
                        "2026-01-03T00:00:00Z",
                    ),
                    node(
                        4,
                        "UNKNOWN",
                        Some("2026-01-01T12:00:00Z"),
                        "2026-01-02T18:00:00Z",
                    ),
                    node(
                        5,
                        "UNKNOWN",
                        Some("2026-01-01T02:00:00Z"),
                        "2026-01-01T02:00:00Z",
                    ),
                ],
                true,
            ),
            r#"{"data":{"repository":{"p2":{"number":2,"mergeable":"MERGEABLE"}}}}"#.to_owned(),
        ]);
        let found = reads(address)
            .change_pull_requests("example-org/example", since)
            .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(
            found
                .iter()
                .map(|change| (change.number, change.conflicting, change.merged_at))
                .collect::<Vec<_>>(),
            [
                (1, Some(true), None),
                (2, Some(false), None),
                (3, None, Some(seconds("2026-01-02T12:00:00Z").unwrap())),
            ]
        );
        assert_eq!(
            found[0].draft_change,
            Some((true, seconds("2026-01-01T01:00:00Z").unwrap()))
        );
        assert!(requests[0].contains("states: OPEN"));
        assert!(requests[1].contains("states: MERGED"));
    }

    #[test]
    #[trace("FR-072-AC-4", "FR-072-AC-5")]
    fn one_pull_request_is_read_under_the_name_github_gives_its_repository() {
        let answer =
            |node: &str| format!(r#"{{"data":{{"repository":{{"pullRequest":{node}}}}}}}"#);
        let (address, server) = fixture::serve(vec![
            answer(&node(1, "MERGEABLE", None, "2026-01-03T00:00:00Z")),
            answer("null"),
            r#"{"data":null,"errors":[{"message":"no such repository"}]}"#.to_owned(),
        ]);
        let reads = reads(address);
        let read = |repository: &str| reads.change_pull_request(repository, 1);
        // The caller spelled the repository in another case, or by its name before a rename.
        let found = read("Example-Org/Old-Name").unwrap();
        assert_eq!(found.repository, "example-org/example");
        assert_eq!((found.number, found.head), (1, "a".repeat(40)));
        assert!(read("example-org/example").is_err());
        assert!(
            read("example-org/example")
                .unwrap_err()
                .contains("no such repository")
        );
        assert!(read("no-owner").is_err());
        assert_eq!(server.join().unwrap().len(), 3);
    }

    #[test]
    #[trace("FR-071-AC-5")]
    fn the_last_push_is_the_newest_activity_that_moved_the_branch() {
        let entry = |kind: &str, at: &str| {
            format!(
                r#"{{"id":1,"ref":"refs/heads/dev/x","activity_type":"{kind}","timestamp":"{at}"}}"#
            )
        };
        let (address, server) = fixture::serve(vec![
            format!(
                "[{},{},{}]",
                entry("branch_deletion", "2026-01-04T00:00:00Z"),
                entry("force_push", "2026-01-03T00:00:00Z"),
                entry("branch_creation", "2026-01-01T00:00:00Z"),
            ),
            "[]".to_owned(),
        ]);
        let reads = reads(address);
        assert_eq!(
            reads.last_push("example-org/example", "dev/x"),
            Ok(Some(seconds("2026-01-03T00:00:00Z").unwrap()))
        );
        assert_eq!(reads.last_push("example-org/example", "dev/y"), Ok(None));
        let requests = server.join().unwrap();
        assert!(
            requests[0]
                .starts_with("GET /repos/example-org/example/activity?ref=refs%2Fheads%2Fdev%2Fx&"),
            "{}",
            requests[0]
        );
    }
}
