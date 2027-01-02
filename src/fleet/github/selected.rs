// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The REST collections and bounded branch search used by inventory and Repo.
use super::history::History;
use super::{MAX_SCAN_PAGES, PullRequestReads, USER_AGENT, changes::repository_parts};
use crate::source::operation::Port;
use ix_trace_rs::implements;
use serde_json::{Value, json};
use std::io::Read;
use std::time::Instant;

const LIMIT: usize = 8 * 1024 * 1024;

/// One registered REST Repo page and the provider-owned continuation for its next page.
pub(crate) struct RepoPage {
    pub(crate) rows: Vec<Value>,
    pub(crate) continuation: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Selection<'a> {
    History(History<'a>),
    Lead(&'a [(&'a str, &'a crate::PullRequestFact)]),
    ControllerMerge(u64),
    All,
    Open,
    Branches(&'a [String]),
    Recent { page: usize, ordered: bool },
    Oldest,
    Probe,
    Pull(u64),
    Mergeability(u64),
    Events(u64),
    Checks(&'a str),
}

impl Selection<'_> {
    pub(crate) fn port(self) -> Port {
        match self {
            Self::History(h) => h.port(),
            Self::Lead(_) => Port::LeadPullHeads,
            Self::ControllerMerge(_) => Port::ControllerMerge,
            Self::All => Port::ReconcilePulls,
            Self::Open => Port::CoordinatorPulls,
            Self::Branches(_) => Port::BranchCandidates,
            Self::Recent { .. } | Self::Oldest | Self::Probe => Port::RepoPullPage,
            Self::Pull(_) => Port::RepoPullDetail,
            Self::Mergeability(_) => Port::RepoMergeability,
            Self::Events(_) => Port::RepoPullEvents,
            Self::Checks(_) => Port::RepoCommitStatus,
        }
    }

    pub(crate) fn endpoint(self, repository: &str, page: usize) -> Result<String, String> {
        let (owner, name) = repository_parts(repository)?;
        if [owner, name].iter().any(|part| matches!(*part, "." | "..")) {
            return Err("invalid GitHub repository".into());
        }
        let path = match self {
            Self::History(History::Pulls { .. }) | Self::Lead(_) => return Ok("graphql".into()),
            Self::History(h) => h.path(page)?,
            Self::Branches(_) => return Ok("graphql".into()),
            Self::All | Self::Open => {
                let state = if matches!(self, Self::All) {
                    "all"
                } else {
                    "open"
                };
                format!("pulls?state={state}&per_page=100&page={page}")
            }
            Self::Recent { page, ordered } if (1..=MAX_SCAN_PAGES).contains(&page) => {
                let order = if ordered {
                    "&sort=updated&direction=desc"
                } else {
                    ""
                };
                format!("pulls?state=all&per_page=100{order}&page={page}")
            }
            Self::Oldest => "pulls?state=open&per_page=100&sort=updated&direction=asc".into(),
            Self::Probe => "pulls?state=open&per_page=1&sort=updated&direction=asc&page=101".into(),
            Self::ControllerMerge(n) | Self::Pull(n) | Self::Mergeability(n) if n > 0 => {
                format!("pulls/{n}")
            }
            Self::Events(n) if n > 0 => format!("issues/{n}/events?per_page=100&page={page}"),
            Self::Checks(head)
                if matches!(head.len(), 40 | 64) && head.bytes().all(|b| b.is_ascii_hexdigit()) =>
            {
                format!("commits/{head}/status")
            }
            _ => return Err("GitHub source subject or page outside declared bounds".into()),
        };
        Ok(format!("repos/{repository}/{path}"))
    }
}

impl PullRequestReads {
    /// Non-secret cursor namespace for this provider host and configured credential. Rotating the
    /// credential or changing the API host invalidates only ordinary continuation state.
    pub(crate) fn repo_cursor_namespace(&self) -> Result<String, String> {
        use sha2::Digest;
        let source = self.graphql.as_ref().map_err(Clone::clone)?;
        let digest = sha2::Sha256::digest(source.token.as_bytes());
        Ok(format!("{}:{digest:x}", source.endpoint))
    }

    /// Reads exactly one RepoPullPage using the configured client and returns only a validated
    /// same-repository Link continuation. The caller persists the opaque URL and observation cut.
    pub(crate) fn repo_page(
        &self,
        repository: &str,
        continuation: Option<&str>,
        deadline: Instant,
    ) -> Result<RepoPage, String> {
        crate::source::operation::Port::RepoPullPage.admit()?;
        let source = self.graphql.as_ref().map_err(Clone::clone)?;
        let base = source
            .endpoint
            .strip_suffix("/graphql")
            .ok_or("invalid GitHub source")?;
        let target = match continuation {
            Some(value) => {
                validate_repo_continuation(base, repository, value)?;
                value.to_owned()
            }
            None => format!(
                "{base}/{}",
                Selection::Recent {
                    page: 1,
                    ordered: true,
                }
                .endpoint(repository, 1)?
            ),
        };
        let timeout = source
            .remaining()?
            .min(deadline.saturating_duration_since(Instant::now()));
        if timeout.is_zero() {
            return Err("GitHub source deadline exceeded".into());
        }
        let timeout = crate::source::operation::github_timeout(timeout)?;
        let response = source
            .client
            .get(target)
            .timeout(timeout)
            .bearer_auth(&source.token)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .map_err(|_| "GitHub Repo page unavailable")?;
        if !response.status().is_success() {
            return Err(super::http_error(
                "Repo page",
                response.status(),
                response.headers(),
            ));
        }
        let continuation = next_repo_link(response.headers(), base, repository)?;
        let mut bytes = Vec::new();
        response
            .take((LIMIT + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| "incomplete GitHub Repo page")?;
        if bytes.len() > LIMIT {
            return Err("GitHub Repo page exceeds byte limit".into());
        }
        let rows: Value =
            serde_json::from_slice(&bytes).map_err(|_| "malformed GitHub Repo page")?;
        let Value::Array(pulls) = rows else {
            return Err("missing GitHub Repo page rows".into());
        };
        if pulls.len() > 100 || (continuation.is_some() && pulls.is_empty()) {
            return Err("invalid GitHub Repo page".into());
        }
        Ok(RepoPage {
            rows: pulls,
            continuation,
        })
    }

    #[implements("FR-031-AC-8", "FR-054-AC-8", "FR-088-AC-28")]
    pub(crate) fn selected(
        &self,
        repository: &str,
        selection: Selection<'_>,
        deadline: Instant,
    ) -> Result<Value, String> {
        selection.port().admit()?;
        let source = self.graphql.as_ref().map_err(Clone::clone)?;
        let base = source
            .endpoint
            .strip_suffix("/graphql")
            .ok_or("invalid GitHub source")?;
        let mut rows = Vec::new();
        let mut remaining = if matches!(selection, Selection::Lead(_)) {
            256 * 1024
        } else {
            LIMIT
        };
        let page_limit = if matches!(selection, Selection::History(_)) {
            crate::retro::sources::PAGE_LIMIT
        } else {
            MAX_SCAN_PAGES
        };
        let raw = matches!(selection,Selection::History(h) if h.raw());
        for page in 1..=page_limit {
            let endpoint = selection.endpoint(repository, page)?;
            let url = format!("{base}/{endpoint}");
            let request = match selection {
                Selection::Lead(batch) => {
                    use std::fmt::Write;
                    if batch.is_empty() || batch.len() > 32 {
                        return Err("lead batch exceeds bound".into());
                    }
                    let mut query = "query {".to_owned();
                    for (index, (repo, pr)) in batch.iter().enumerate() {
                        let (owner, name) = repository_parts(repo)?;
                        let key = super::parse_pull_request_url(&pr.url)?;
                        if key.owner != owner || key.name != name || key.number != pr.number {
                            return Err("lead pull subject mismatch".into());
                        }
                        let _ = write!(
                            query,
                            r#"p{index}:repository(owner:"{owner}",name:"{name}"){{pullRequest(number:{}){{url state headRefOid isDraft reviewDecision mergeable commits(last:1){{nodes{{commit{{oid statusCheckRollup{{state}}}}}}}}}}}} "#,
                            pr.number
                        );
                    }
                    query.push('}');
                    source.client.post(url).json(&json!({"query":query}))
                }
                Selection::History(History::Pulls { closed, after }) => {
                    let (owner, name) = repository_parts(repository)?;
                    let query = crate::retro::live::PULL_REQUEST_QUERY.replace(
                        "__STATES__",
                        if closed { "[MERGED, CLOSED]" } else { "[OPEN]" },
                    );
                    source.client.post(url).json(&json!({"query":query,"variables":{"owner":owner,"name":name,"after":after}}))
                }
                Selection::History(History::Commits { branch, since }) => source
                    .client
                    .get(url)
                    .query(&[("sha", branch), ("since", since)]),
                Selection::Branches(tickets) => {
                    let (owner, name) = repository_parts(repository)?;
                    let query = crate::reconcile::branch_search_query(tickets)?;
                    source
                        .client
                        .post(url)
                        .json(&json!({"query":query,"variables":{"owner":owner,"name":name}}))
                }
                _ => source.client.get(url),
            };
            let timeout = source
                .remaining()?
                .min(deadline.saturating_duration_since(Instant::now()));
            if timeout.is_zero() {
                return Err("GitHub source deadline exceeded".into());
            }
            let timeout = crate::source::operation::github_timeout(timeout)?;
            if matches!(selection, Selection::History(_)) {
                crate::retro::live::page_sent();
            }
            let response = request
                .timeout(timeout)
                .bearer_auth(&source.token)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .header(
                    reqwest::header::ACCEPT,
                    if raw {
                        "application/vnd.github.raw+json"
                    } else {
                        "application/vnd.github+json"
                    },
                )
                .send()
                .map_err(|_| "GitHub selected source unavailable")?;
            if !response.status().is_success() {
                return Err(super::http_error(
                    "selected read",
                    response.status(),
                    response.headers(),
                ));
            }
            let has_next = response
                .headers()
                .get_all(reqwest::header::LINK)
                .iter()
                .any(|h| h.to_str().map_or(true, |s| s.contains("rel=\"next\"")));
            let mut bytes = Vec::new();
            response
                .take((remaining + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| "incomplete GitHub body")?;
            remaining = remaining
                .checked_sub(bytes.len())
                .ok_or("GitHub response exceeds byte limit")?;
            if raw {
                return String::from_utf8(bytes)
                    .map(Value::String)
                    .map_err(|_| "non-UTF8 GitHub contents".into());
            }
            let value: Value =
                serde_json::from_slice(&bytes).map_err(|_| "malformed GitHub body")?;
            match selection {
                Selection::Branches(_)
                | Selection::Lead(_)
                | Selection::History(History::Pulls { .. })
                    if value.get("errors").is_some() =>
                {
                    return Err("incomplete GitHub refs".into());
                }
                Selection::History(History::Commits { .. } | History::Checks(_)) => {
                    let list = if matches!(selection, Selection::History(History::Checks(_))) {
                        &value["check_runs"]
                    } else {
                        &value
                    };
                    let list = list.as_array().ok_or("malformed history collection")?;
                    if list.len() > 100 || (has_next && list.is_empty()) {
                        return Err("invalid history page".into());
                    }
                    rows.push(value);
                    if !has_next {
                        return Ok(Value::Array(rows));
                    }
                }
                Selection::History(h) => return h.project(value),
                Selection::All | Selection::Open | Selection::Events(_) => {
                    let Value::Array(mut batch) = value else {
                        return Err("missing GitHub collection".into());
                    };
                    if batch.len() > 100 || (has_next && batch.is_empty()) {
                        return Err("invalid GitHub page".into());
                    }
                    rows.append(&mut batch);
                    if !has_next {
                        return Ok(Value::Array(rows));
                    }
                }
                _ => return Ok(value),
            }
        }
        Err("GitHub source page bound exhausted".into())
    }
}

fn validate_repo_continuation(
    base: &str,
    repository: &str,
    continuation: &str,
) -> Result<(), String> {
    let base = reqwest::Url::parse(base).map_err(|_| "invalid GitHub source")?;
    let next = reqwest::Url::parse(continuation).map_err(|_| "invalid GitHub Repo continuation")?;
    let prefix = base.path().trim_end_matches('/');
    let expected_path = format!("{prefix}/repos/{repository}/pulls");
    if next.scheme() != base.scheme()
        || next.host_str() != base.host_str()
        || next.port_or_known_default() != base.port_or_known_default()
        || !next.username().is_empty()
        || next.password().is_some()
        || next.path() != expected_path
        || next.fragment().is_some()
    {
        return Err("GitHub Repo continuation changed host or subject".into());
    }
    let mut values = std::collections::BTreeMap::<String, String>::new();
    for (key, value) in next.query_pairs() {
        if values
            .insert(key.into_owned(), value.into_owned())
            .is_some()
        {
            return Err("GitHub Repo continuation repeated a query field".into());
        }
    }
    if values.get("state").map(String::as_str) != Some("all")
        || values.get("per_page").map(String::as_str) != Some("100")
        || values.get("sort").map(String::as_str) != Some("updated")
        || values.get("direction").map(String::as_str) != Some("desc")
        || values
            .get("page")
            .and_then(|page| page.parse::<u32>().ok())
            .is_none_or(|page| page < 2)
        || values.len() != 5
    {
        return Err("GitHub Repo continuation changed query".into());
    }
    Ok(())
}

fn next_repo_link(
    headers: &reqwest::header::HeaderMap,
    base: &str,
    repository: &str,
) -> Result<Option<String>, String> {
    let mut found = None;
    for header in headers.get_all(reqwest::header::LINK) {
        let value = header
            .to_str()
            .map_err(|_| "malformed GitHub Repo Link header")?;
        for link in value.split(',') {
            let Some((target, params)) = link.trim().split_once('>') else {
                continue;
            };
            let Some(target) = target.strip_prefix('<') else {
                continue;
            };
            let is_next = params.split(';').any(|part| {
                part.trim().split_once('=').is_some_and(|(key, value)| {
                    key.trim() == "rel" && value.trim().trim_matches('"') == "next"
                })
            });
            if is_next {
                validate_repo_continuation(base, repository, target)?;
                if found.replace(target.to_owned()).is_some() {
                    return Err("GitHub Repo response repeated next Link".into());
                }
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    fn repo_continuation_is_bound_to_host_repository_and_exact_query() {
        let base = "https://api.github.com";
        assert!(validate_repo_continuation(
            base,
            "agent-ix/ix-board",
            "https://api.github.com/repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2"
        )
        .is_ok());
        assert!(validate_repo_continuation(
            base,
            "agent-ix/ix-board",
            "https://other.invalid/repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2"
        )
        .is_err());
        let mut headers = reqwest::header::HeaderMap::new();
        headers.append(
            reqwest::header::LINK,
            reqwest::header::HeaderValue::from_static(
                "<https://api.github.com/repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2>; rel=\"next\"",
            ),
        );
        assert_eq!(
            next_repo_link(&headers, base, "agent-ix/ix-board").unwrap(),
            Some("https://api.github.com/repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2".into())
        );
        assert!(validate_repo_continuation(
            base,
            "agent-ix/ix-board",
            "https://api.github.com/repos/agent-ix/other/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2"
        )
        .is_err());
        assert!(validate_repo_continuation(
            base,
            "agent-ix/ix-board",
            "https://api.github.com/repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=created&direction=desc&page=2"
        )
        .is_err());
    }

    #[test]
    #[trace("FR-047-AC-9", "FR-054-AC-8", "FR-088-AC-28")]
    fn selected_github_pages_preserve_deadline_subject_and_counts() {
        let link = vec![(
            "Link".to_string(),
            "<https://unrelated.invalid/>; rel=\"next\"".to_string(),
        )];
        let (address, server) = super::super::fixture::serve_with_headers(vec![
            (200, link.clone(), "[1]".into()),
            (200, vec![], "[2]".into()),
            (200, link, "[3]".into()),
            (200, vec![], "[4]".into()),
            (200, vec![], "{\"data\":{\"repository\":{}}}".into()),
            (200, vec![], "broken".into()),
        ]);
        let reader = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("fixture-only".into()),
            std::time::Duration::from_secs(4),
        );
        let read = |selection| reader.selected("o/r", selection, reader.deadline());
        assert!(
            reader
                .selected("o/r", Selection::Open, Instant::now())
                .is_err()
        );
        assert!(read(Selection::Checks("main")).is_err());
        assert!(
            read(Selection::Recent {
                page: 101,
                ordered: false
            })
            .is_err()
        );
        assert_eq!(read(Selection::Open).unwrap(), json!([1, 2]));
        let before = crate::retro::live::github_request_counts().1;
        assert_eq!(
            read(Selection::History(History::Commits {
                branch: "main",
                since: "2026-01-01"
            }))
            .unwrap(),
            json!([[3], [4]])
        );
        assert_eq!(crate::retro::live::github_request_counts().1 - before, 2);
        let tickets = vec!["IX-1".into()];
        assert!(read(Selection::Branches(&tickets)).is_ok());
        assert!(read(Selection::Pull(2)).is_err());
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 6);
        assert!(requests[1].starts_with("GET /repos/o/r/pulls?state=open&per_page=100&page=2 "));
        assert!(requests[4].contains("IX-1"));
        assert!(!requests.iter().any(|r| r.contains("unrelated.invalid")));
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn department_projection_rejects_unregistered_shapes_and_drops_review_bodies() {
        use crate::retro::department::{PR_FILES, PR_REVIEWS, RAW_CONTENT};
        let reviews = "repos/o/r/pulls/7/reviews?per_page=100&page=1";
        let (_, projection) = History::department(reviews, PR_REVIEWS).unwrap();
        let row = projection
            .project(json!([{"id":1,"state":"ok","submitted_at":"now","body":"private"}]))
            .unwrap();
        assert_eq!(row, json!([{"id":1,"state":"ok","submitted_at":"now"}]));
        assert!(History::department(reviews, PR_FILES).is_err());
        assert!(History::department("repos/o/r/contents/../Cargo.lock", RAW_CONTENT).is_err());
        assert!(
            History::department("repos/o/r/contents/Cargo.lock?ref=main", RAW_CONTENT).is_err()
        );
    }
}
