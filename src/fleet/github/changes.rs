// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pull-request facts `flow check` observes: a repository's open and recently merged pull
//! requests, and the last push to a branch from the repository's activity record.

use std::collections::BTreeMap;
use std::sync::PoisonError;
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Deserialize;

use super::files::Conditional;
use super::{
    GraphQl, MAX_SCAN_PAGES, PageInfo, PullRequestReads, parse_pull_request_url, parse_time_ms,
    string_literal, valid_repository_part,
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
    /// Description, in which the pull request says which tickets it closes.
    pub body: String,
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
    /// When GitHub last recorded a change of it, in Unix seconds.
    pub updated_at: i64,
}

/// One move of a branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Push {
    /// Unix seconds of the move.
    pub at: i64,
    /// The commit it left the branch at.
    pub head: String,
}

/// One ordered GraphQL source page with its opaque provider continuation. This projection is
/// useful for ordinary change reads; Repo M54 still validates its broader history facets before
/// treating a page as complete coverage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ChangePage {
    pub(crate) changes: Vec<ChangePullRequest>,
    pub(crate) has_next_page: bool,
    pub(crate) end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Node {
    number: u64,
    url: String,
    title: String,
    #[serde(default)]
    body: String,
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
    after: String,
}

pub(super) fn seconds(value: &str) -> Result<i64, String> {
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
            body: self.body,
            head_ref: self.head_ref_name,
            head: self.head_ref_oid,
            head_repository: self.head_repository.map(|head| head.name_with_owner),
            draft: self.is_draft,
            conflicting: conflicting(&self.mergeable),
            created_at: seconds(&self.created_at)?,
            merged_at: self.merged_at.as_deref().map(seconds).transpose()?,
            draft_change,
            updated_at: seconds(&self.updated_at)?,
        })
    }
}

/// The fields of [`Node`].
const NODE_FIELDS: &str = "number url title body headRefName headRefOid isDraft mergeable createdAt \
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
            return Err(response.error_message(&error.message));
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
            if let Some(error) = response.errors.first() {
                return Err(response.error_message(&error.message));
            }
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

pub(super) fn repository_parts(repository: &str) -> Result<(&str, &str), String> {
    repository
        .split_once('/')
        .filter(|(owner, name)| valid_repository_part(owner) && valid_repository_part(name))
        .ok_or_else(|| format!("{repository} is not owner/name"))
}

impl PullRequestReads {
    /// Reads one provider-owned ordered page and returns its opaque continuation unchanged.
    #[implements("FR-071-AC-5")]
    pub(crate) fn change_pull_request_page(
        &self,
        repository: &str,
        state: &str,
        cursor: Option<&str>,
    ) -> Result<ChangePage, String> {
        crate::source::operation::Port::ChangePullRequests.admit()?;
        if !matches!(state, "OPEN" | "MERGED") {
            return Err("unsupported GitHub pull request page state".into());
        }
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let page = graphql.change_page(repository_parts(repository)?, state, cursor)?;
        let changes = page
            .nodes
            .into_iter()
            .map(|node| node.read(repository))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ChangePage {
            changes,
            has_next_page: page.page_info.has_next_page,
            end_cursor: page.page_info.end_cursor,
        })
    }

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
        crate::source::operation::Port::ReviewPull.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let found = graphql.repository(
            repository_parts(repository)?,
            &format!("pullRequest(number: {number}) {{ {NODE_FIELDS} }}"),
        )?;
        let node = found
            .get("pullRequest")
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
        crate::source::operation::Port::ChangePullRequests.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let parts = repository_parts(repository)?;
        let mut found = BTreeMap::new();
        for state in ["OPEN", "MERGED"] {
            let mut cursor: Option<String> = None;
            let mut complete = false;
            for _ in 0..MAX_SCAN_PAGES {
                let page = self.change_pull_request_page(repository, state, cursor.as_deref())?;
                let mut older = false;
                for change in page.changes {
                    // A merge updates the pull request, so none after this one merged later.
                    if state == "MERGED" && change.updated_at < merged_since {
                        older = true;
                        break;
                    }
                    if state == "OPEN" || change.merged_at.is_some_and(|at| at >= merged_since) {
                        found.insert(change.number, change);
                    }
                }
                if older || !page.has_next_page {
                    complete = true;
                    break;
                }
                cursor = Some(
                    page.end_cursor
                        .ok_or("GitHub pull request page omitted the cursor")?,
                );
            }
            if !complete {
                return Err("pull request scan exceeded its page bound".to_owned());
            }
        }
        for _ in 0..MERGEABLE_REREADS {
            if graphql.remaining().is_err() {
                return Err("GitHub read exceeded its shared source budget".to_owned());
            }
            let unknown = found
                .values()
                .filter(|change| change.merged_at.is_none() && change.conflicting.is_none())
                .map(|change| change.number)
                .collect::<Vec<_>>();
            if unknown.is_empty() {
                break;
            }
            if graphql.remaining()? <= MERGEABLE_DELAY {
                return Err("GitHub read exceeded its shared source budget".to_owned());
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

    /// The newest moves of `branch` of `repository`, oldest first, from the repository's activity
    /// record. Earlier ones may be missing. A branch deletion is not a move.
    ///
    /// # Errors
    ///
    /// The record could not be read or decoded.
    #[implements("FR-071-AC-5", "FR-078-AC-3")]
    pub fn pushes(&self, repository: &str, branch: &str) -> Result<Vec<Push>, String> {
        crate::source::operation::Port::PushActivity.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        repository_parts(repository)?;
        let key = format!("{repository}#{branch}");
        let kept = self.push_cache.entry(&key);
        let answer = graphql.rest_if_changed::<Vec<Activity>>(
            repository,
            "activity",
            &[
                ("ref", format!("refs/heads/{branch}").as_str()),
                ("per_page", ACTIVITY_ENTRIES),
            ],
            kept.as_ref().map(|kept| kept.etag.as_str()),
        )?;
        match answer {
            Conditional::Unchanged => {
                self.push_cache.touch(&key);
                kept.map(|kept| {
                    kept.pushes
                        .into_iter()
                        .map(|(at, head)| Push { at, head })
                        .collect()
                })
                .ok_or_else(|| "GitHub answered not modified to a read with nothing kept".into())
            }
            Conditional::Changed(entries, etag) => {
                let pushes = to_pushes(entries)?;
                if let Some(etag) = etag {
                    let record = pushes.iter().map(|p| (p.at, p.head.clone())).collect();
                    self.push_cache.keep(key, etag, record);
                }
                Ok(pushes)
            }
        }
    }
}

/// The pushes of an activity record, oldest first. A branch deletion is not a move.
fn to_pushes(entries: Vec<Activity>) -> Result<Vec<Push>, String> {
    let mut pushes = entries
        .into_iter()
        // GitHub lists the newest first; two in one second keep their order.
        .rev()
        .filter(|entry| entry.activity_type != "branch_deletion")
        .map(|entry| {
            Ok(Push {
                at: seconds(&entry.timestamp)?,
                head: entry.after,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    pushes.sort_by_key(|push| push.at);
    Ok(pushes)
}

/// Entries not read for this long are dropped when the file is written, so branches that no
/// longer exist do not stay for ever.
const KEPT_SECONDS: i64 = 30 * 24 * 3600;

/// What was read of one branch's activity record, the tag GitHub gave it, and when it was last
/// used.
#[derive(Clone, Deserialize, serde::Serialize)]
struct KeptPushes {
    etag: String,
    pushes: Vec<(i64, String)>,
    read_at: i64,
}

/// Where a cache keeps its file.
#[derive(Default)]
enum Place {
    /// Nowhere: what is read is kept for this run only.
    #[default]
    Nowhere,
    /// Beside the tracker cache, found when the cache is first used.
    Default,
    #[cfg(test)]
    At(std::path::PathBuf),
}

/// The file as loaded, and whether this run changed it.
struct Loaded {
    path: Option<std::path::PathBuf>,
    entries: BTreeMap<String, KeptPushes>,
    changed: bool,
}

/// The activity records read so far, kept in a file between runs. A branch whose record has not
/// changed is read with a conditional request, which GitHub answers without counting it against
/// the rate limit. The file is loaded when first used and written once, when the reader is
/// dropped, merged with what other runs kept meanwhile. It is only a saving: a file that cannot
/// be read or written is no error.
#[derive(Default)]
pub(super) struct PushCache {
    place: Place,
    loaded: std::sync::Mutex<Option<Loaded>>,
}

fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

fn read_kept(path: &std::path::Path) -> Option<BTreeMap<String, KeptPushes>> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

impl PushCache {
    /// A cache kept in `path`.
    #[cfg(test)]
    pub(super) fn at(path: std::path::PathBuf) -> Self {
        Self {
            place: Place::At(path),
            ..Self::default()
        }
    }

    /// A cache kept beside the tracker cache, so `IX_BOARD_CACHE_PATH` moves both.
    pub(super) fn in_default_place() -> Self {
        Self {
            place: Place::Default,
            ..Self::default()
        }
    }

    fn with<R>(&self, use_loaded: impl FnOnce(&mut Loaded) -> R) -> R {
        let mut guard = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        let loaded = guard.get_or_insert_with(|| {
            let path = match &self.place {
                Place::Nowhere => None,
                #[cfg(test)]
                Place::At(path) => Some(path.clone()),
                Place::Default => crate::default_cache_path()
                    .ok()
                    .map(|path| path.with_file_name("github-pushes.json")),
            };
            let entries = path.as_deref().and_then(read_kept).unwrap_or_default();
            Loaded {
                path,
                entries,
                changed: false,
            }
        });
        use_loaded(loaded)
    }

    fn entry(&self, key: &str) -> Option<KeptPushes> {
        self.with(|loaded| loaded.entries.get(key).cloned())
    }

    /// The kept answer for `key` was used: note it, so it is not dropped as unused.
    fn touch(&self, key: &str) {
        self.with(|loaded| {
            if let Some(kept) = loaded.entries.get_mut(key) {
                kept.read_at = now_seconds();
                loaded.changed = true;
            }
        });
    }

    fn keep(&self, key: String, etag: String, pushes: Vec<(i64, String)>) {
        self.with(|loaded| {
            let kept = KeptPushes {
                etag,
                pushes,
                read_at: now_seconds(),
            };
            loaded.entries.insert(key, kept);
            loaded.changed = true;
        });
    }

    /// Write the file if this run changed it: merged with the file as it is now, without the
    /// entries unused for `KEPT_SECONDS`, into a file of this process and moved into place, so a
    /// reader never sees half a file and runs at the same time do not share a temporary file.
    pub(super) fn flush(&self) {
        let mut guard = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(loaded) = guard.as_mut().filter(|loaded| loaded.changed) else {
            return;
        };
        let Some(path) = loaded.path.clone() else {
            return;
        };
        for (key, other) in read_kept(&path).unwrap_or_default() {
            if loaded
                .entries
                .get(&key)
                .is_none_or(|mine| mine.read_at < other.read_at)
            {
                loaded.entries.insert(key, other);
            }
        }
        let oldest = now_seconds() - KEPT_SECONDS;
        loaded.entries.retain(|_, kept| kept.read_at >= oldest);
        let Ok(bytes) = serde_json::to_vec(&loaded.entries) else {
            return;
        };
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        if write_private(&temporary, &bytes).is_ok() {
            let _ = std::fs::rename(&temporary, &path);
        } else {
            let _ = std::fs::remove_file(&temporary);
        }
        loaded.changed = false;
    }
}

/// `bytes` in a new file only its owner can read: it names private repositories and branches.
fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(bytes)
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
    #[trace("FR-071-AC-5", "FR-078-AC-3")]
    fn the_last_push_is_the_newest_activity_that_moved_the_branch() {
        let entry = |kind: &str, at: &str| {
            format!(
                r#"{{"id":1,"ref":"refs/heads/dev/x","activity_type":"{kind}","timestamp":"{at}","after":"{kind}-head"}}"#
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
            reads.pushes("example-org/example", "dev/x"),
            Ok(vec![
                Push {
                    at: seconds("2026-01-01T00:00:00Z").unwrap(),
                    head: "branch_creation-head".to_owned(),
                },
                Push {
                    at: seconds("2026-01-03T00:00:00Z").unwrap(),
                    head: "force_push-head".to_owned(),
                },
            ])
        );
        assert_eq!(reads.pushes("example-org/example", "dev/y"), Ok(Vec::new()));
        let requests = server.join().unwrap();
        assert!(
            requests[0]
                .starts_with("GET /repos/example-org/example/activity?ref=refs%2Fheads%2Fdev%2Fx&"),
            "{}",
            requests[0]
        );
    }

    fn record(after: &str, at: &str) -> String {
        format!(
            r#"[{{"id":1,"ref":"refs/heads/dev/x","activity_type":"push","timestamp":"{at}","after":"{after}"}}]"#
        )
    }

    fn sent_tag(request: &str) -> Option<&str> {
        request
            .lines()
            .find_map(|line| line.strip_prefix("if-none-match: "))
    }

    #[test]
    #[trace("FR-071-AC-5")]
    fn a_branch_that_has_not_moved_is_asked_with_its_tag_and_costs_nothing() {
        let (address, server) = fixture::serve_tagged(vec![
            (200, Some("\"v1\""), record("one", "2026-01-01T00:00:00Z")),
            (304, None, String::new()),
            (200, Some("\"v2\""), record("two", "2026-01-02T00:00:00Z")),
            (304, None, String::new()),
        ]);
        let reads = reads(address);
        let push = |head: &str, day: &str| {
            Ok(vec![Push {
                at: seconds(&format!("2026-01-0{day}T00:00:00Z")).unwrap(),
                head: head.to_owned(),
            }])
        };
        assert_eq!(
            reads.pushes("example-org/example", "dev/x"),
            push("one", "1")
        );
        // Unchanged: the answer kept is the answer.
        assert_eq!(
            reads.pushes("example-org/example", "dev/x"),
            push("one", "1")
        );
        // The branch moved: GitHub sends the new record and its new tag.
        assert_eq!(
            reads.pushes("example-org/example", "dev/x"),
            push("two", "2")
        );
        assert_eq!(
            reads.pushes("example-org/example", "dev/x"),
            push("two", "2")
        );
        let requests = server.join().unwrap();
        let tags: Vec<_> = requests
            .iter()
            .map(|r| sent_tag(&r.to_lowercase()).map(str::to_owned))
            .collect();
        assert_eq!(
            tags,
            [
                None,
                Some("\"v1\"".to_owned()),
                Some("\"v1\"".to_owned()),
                Some("\"v2\"".to_owned())
            ]
        );
    }

    #[test]
    #[trace("FR-071-AC-5")]
    fn what_was_read_is_kept_between_runs() {
        let file =
            std::env::temp_dir().join(format!("ix-board-pushes-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let (first, server) = fixture::serve_tagged(vec![(
            200,
            Some("\"v1\""),
            record("one", "2026-01-01T00:00:00Z"),
        )]);
        let mut run = reads(first);
        run.push_cache = PushCache::at(file.clone());
        let read = run.pushes("example-org/example", "dev/x").unwrap();
        server.join().unwrap();
        // The file is written once, when the run is done.
        drop(run);
        // A later run: a new reader finds the tag in the file and GitHub answers not modified.
        let (second, server) = fixture::serve_tagged(vec![(304, None, String::new())]);
        let mut later = reads(second);
        later.push_cache = PushCache::at(file.clone());
        assert_eq!(later.pushes("example-org/example", "dev/x"), Ok(read));
        let requests = server.join().unwrap();
        assert_eq!(sent_tag(&requests[0].to_lowercase()), Some("\"v1\""));
        // A file that is not a cache is no error: the branch is read as if nothing were kept.
        std::fs::write(&file, "not json").unwrap();
        let (third, server) = fixture::serve_tagged(vec![(
            200,
            Some("\"v3\""),
            record("three", "2026-01-03T00:00:00Z"),
        )]);
        let mut broken = reads(third);
        broken.push_cache = PushCache::at(file.clone());
        assert!(broken.pushes("example-org/example", "dev/x").is_ok());
        assert_eq!(sent_tag(&server.join().unwrap()[0].to_lowercase()), None);
        let _ = std::fs::remove_file(&file);
    }

    fn kept_file(name: &str) -> std::path::PathBuf {
        let file =
            std::env::temp_dir().join(format!("ix-board-{name}-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        file
    }

    #[test]
    #[trace("FR-071-AC-5")]
    fn the_file_keeps_other_runs_entries_and_drops_those_unused_for_a_month() {
        let file = kept_file("merge");
        let now = now_seconds();
        let entry = |read_at: i64| serde_json::json!({"etag": "\"o\"", "pushes": [[1, "h"]], "read_at": read_at});
        // Another run kept `fresh`; `stale` was last used long ago.
        std::fs::write(
            &file,
            serde_json::json!({
                "example-org/example#fresh": entry(now),
                "example-org/example#stale": entry(now - KEPT_SECONDS - 10),
            })
            .to_string(),
        )
        .unwrap();
        let (address, server) = fixture::serve_tagged(vec![(
            200,
            Some("\"v1\""),
            record("one", "2026-01-01T00:00:00Z"),
        )]);
        let mut run = reads(address);
        run.push_cache = PushCache::at(file.clone());
        run.pushes("example-org/example", "dev/x").unwrap();
        server.join().unwrap();
        // Another run writes its entry while this one is running.
        std::fs::write(
            &file,
            serde_json::json!({"example-org/example#other": entry(now)}).to_string(),
        )
        .unwrap();
        drop(run);
        let written: BTreeMap<String, serde_json::Value> =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let keys: Vec<_> = written.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            [
                "example-org/example#dev/x",
                "example-org/example#fresh",
                "example-org/example#other"
            ]
        );
        let _ = std::fs::remove_file(&file);
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-071-AC-5")]
    fn the_file_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let file = kept_file("private");
        let (address, server) = fixture::serve_tagged(vec![(
            200,
            Some("\"v1\""),
            record("one", "2026-01-01T00:00:00Z"),
        )]);
        let mut run = reads(address);
        run.push_cache = PushCache::at(file.clone());
        run.pushes("example-org/example", "dev/x").unwrap();
        server.join().unwrap();
        drop(run);
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = std::fs::remove_file(&file);
    }
}
