// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub pull request facts for `factory ingest` (FR-088).

use std::process::{Command, Stdio};

use serde::Deserialize;

use super::super::error::FactoryError;
use super::super::event::{
    ChecksChanged, ChecksState, ConflictChanged, DraftChanged, Empty, EventId, Payload, PullMerged,
    PullOpened, Pushed,
};
use super::super::model::{
    CommitId, PullRequestRef, Repository, Source, Subject, Ticket, Timestamp,
};
use super::{Adapter, Facts, Unreadable};

/// Reads pull request facts from the configured GitHub repositories.
pub struct RepoEvents {
    repositories: Vec<Repository>,
}

impl RepoEvents {
    /// Reads the named owner/repository pairs with the authenticated `gh` client.
    #[must_use]
    pub fn new(repositories: Vec<Repository>) -> Self {
        Self { repositories }
    }
}

impl Adapter for RepoEvents {
    fn source(&self) -> Source {
        Source::Repo
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let mut facts = Facts::default();
        for repository in &self.repositories {
            let output = Command::new("gh")
                .args(["api", "--paginate", "--jq", ".[] | {number,state,draft,title,created_at,updated_at,closed_at,merged_at,merge_commit_sha,head:{sha:.head.sha,ref:.head.ref},mergeable}", &format!("repos/{}/pulls?state=all&per_page=100", repository.as_str())])
                .stdin(Stdio::null())
                .output()
                .map_err(|error| Unreadable(format!("gh pull requests for {repository}: {error}")))?;
            if !output.status.success() {
                return Err(Unreadable(format!(
                    "gh pull requests for {repository}: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                )));
            }
            let text = String::from_utf8(output.stdout).map_err(|error| {
                Unreadable(format!("gh pull requests for {repository}: {error}"))
            })?;
            for (index, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let pull = serde_json::from_str::<GitHubPull>(line).map_err(|error| {
                    Unreadable(format!(
                        "gh pull request line {} for {repository}: {error}",
                        index + 1
                    ))
                })?;
                let head = CommitId::new(pull.head.sha.clone())
                    .map_err(|error| Unreadable(error.to_string()))?;
                let checks = read_checks(repository, pull.number, &head)?;
                facts.facts.extend(
                    pull.into_events(repository, checks, since)
                        .map_err(|error| Unreadable(error.to_string()))?,
                );
            }
        }
        Ok(facts)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubPull {
    number: u64,
    state: String,
    draft: bool,
    created_at: String,
    updated_at: String,
    closed_at: Option<String>,
    merged_at: Option<String>,
    merge_commit_sha: Option<String>,
    head: GitHubHead,
    mergeable: Option<bool>,
    title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubHead {
    sha: String,
    r#ref: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubStatus {
    state: String,
    updated_at: String,
}

fn read_checks(
    repository: &Repository,
    number: u64,
    head: &CommitId,
) -> Result<Option<(ChecksState, Timestamp, &'static str)>, Unreadable> {
    let output = Command::new("gh")
        .args([
            "api",
            "--jq",
            "{state,updated_at}",
            &format!(
                "repos/{}/commits/{}/status",
                repository.as_str(),
                head.as_str()
            ),
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| {
            Unreadable(format!("gh checks for {repository} pull {number}: {error}"))
        })?;
    if !output.status.success() {
        return Err(Unreadable(format!(
            "gh checks for {repository} pull {number}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let status = serde_json::from_slice::<GitHubStatus>(&output.stdout).map_err(|error| {
        Unreadable(format!("gh checks for {repository} pull {number}: {error}"))
    })?;
    let state = match status.state.as_str() {
        "pending" => (ChecksState::Pending, "pending"),
        "success" => (ChecksState::Passing, "success"),
        "failure" | "error" => (ChecksState::Failing, "failure"),
        _ => return Ok(None),
    };
    let at = Timestamp::parse(&status.updated_at).map_err(|error| {
        Unreadable(format!(
            "gh checks time for {repository} pull {number}: {error}"
        ))
    })?;
    Ok(Some((state.0, at, state.1)))
}

impl GitHubPull {
    fn into_events(
        self,
        repository: &Repository,
        checks: Option<(ChecksState, Timestamp, &'static str)>,
        since: Option<Timestamp>,
    ) -> Result<Vec<super::super::event::NewEvent>, FactoryError> {
        let pull_request = PullRequestRef {
            repository: repository.clone(),
            number: self.number,
        };
        let head = CommitId::new(self.head.sha)?;
        let ticket = ticket_from_text(&self.head.r#ref).or_else(|| ticket_from_text(&self.title));
        let mut events = Vec::new();
        let created = Timestamp::parse(&self.created_at)?;
        if since.is_none_or(|cut| created >= cut) {
            events.push(super::super::event::NewEvent::exact(
                &format!("{}#{}:pull_opened", repository.as_str(), self.number),
                created,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoPullOpened(PullOpened {
                    ticket: ticket.clone(),
                    head: head.clone(),
                    draft: self.draft,
                }),
            )?);
        }
        let updated = Timestamp::parse(&self.updated_at)?;
        if since.is_none_or(|cut| updated >= cut) {
            let id =
                super::super::event::EventId::draft_changed(&pull_request, self.draft, updated)?;
            events.push(super::super::event::NewEvent::exact(
                raw_event_id(&id)?,
                updated,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoDraftChanged(DraftChanged { draft: self.draft }),
            )?);
            events.push(super::super::event::NewEvent::exact(
                &format!(
                    "{}#{}:pushed:{}",
                    repository.as_str(),
                    self.number,
                    head.as_str()
                ),
                updated,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoPushed(Pushed { head: head.clone() }),
            )?);
        }
        if let Some(merged_at) = self.merged_at {
            let at = Timestamp::parse(&merged_at)?;
            if since.is_none_or(|cut| at >= cut) {
                if let Some(merge_commit) = self.merge_commit_sha {
                    let merge_commit = CommitId::new(merge_commit)?;
                    let id =
                        super::super::event::EventId::pull_merged(&pull_request, &merge_commit)?;
                    events.push(super::super::event::NewEvent::exact(
                        raw_event_id(&id)?,
                        at,
                        Subject::PullRequest(pull_request.clone()),
                        Payload::RepoPullMerged(PullMerged {
                            merge_commit,
                            head: head.clone(),
                        }),
                    )?);
                }
            }
        } else if self.state.eq_ignore_ascii_case("closed") {
            if let Some(closed_at) = self.closed_at {
                let at = Timestamp::parse(&closed_at)?;
                if since.is_none_or(|cut| at >= cut) {
                    events.push(super::super::event::NewEvent::exact(
                        &format!("{}#{}:pull_closed:{at}", repository.as_str(), self.number),
                        at,
                        Subject::PullRequest(pull_request.clone()),
                        Payload::RepoPullClosed(Empty {}),
                    )?);
                }
            }
        }
        if let Some(conflicting) = self.mergeable.map(|mergeable| !mergeable) {
            events.push(super::super::event::NewEvent::exact(
                &format!(
                    "{}#{}:conflict_changed:{conflicting}:{}",
                    repository.as_str(),
                    self.number,
                    self.updated_at
                ),
                updated,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoConflictChanged(ConflictChanged { conflicting }),
            )?);
        }
        if let Some((state, completed_at, state_name)) = checks
            && since.is_none_or(|cut| completed_at >= cut)
        {
            let id = EventId::checks_changed(&pull_request, &head, state_name, completed_at)?;
            events.push(super::super::event::NewEvent::exact(
                raw_event_id(&id)?,
                completed_at,
                Subject::PullRequest(pull_request),
                Payload::RepoChecksChanged(ChecksChanged {
                    head,
                    state,
                    completed_at: Some(completed_at),
                }),
            )?);
        }
        if let Some(ticket) = ticket {
            for event in &mut events {
                event.related.push(Subject::Change(ticket.clone()));
            }
        }
        Ok(events)
    }
}

fn raw_event_id(id: &EventId) -> Result<&str, FactoryError> {
    id.as_str().strip_prefix("repo:").ok_or_else(|| {
        FactoryError::new(
            super::super::error::FactoryErrorCode::Payload,
            "repo event id has the wrong source",
        )
    })
}

fn ticket_from_text(text: &str) -> Option<Ticket> {
    text.split(|character: char| !character.is_ascii_alphanumeric() && character != '-')
        .find(|word| {
            let Some((team, number)) = word.rsplit_once('-') else {
                return false;
            };
            !team.is_empty()
                && team
                    .chars()
                    .all(|character| character.is_ascii_alphabetic())
                && !number.is_empty()
                && number.chars().all(|character| character.is_ascii_digit())
        })
        .and_then(|word| Ticket::new(word.to_ascii_uppercase()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trace: FR-088-AC-2, FR-088-AC-11.
    #[test]
    fn pull_request_facts_have_stable_ids_and_source_times() {
        let repo = Repository::new("agent-ix/ix-board").unwrap();
        let pull = GitHubPull {
            number: 7,
            state: "closed".to_owned(),
            draft: false,
            created_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-03T00:00:00Z".to_owned(),
            closed_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merged_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merge_commit_sha: Some("merge".to_owned()),
            head: GitHubHead {
                sha: "head".to_owned(),
                r#ref: "SWM-7-feature".to_owned(),
            },
            mergeable: Some(true),
            title: "SWM-7: add factory".to_owned(),
        };
        let first = pull.into_events(&repo, None, None).unwrap();
        assert!(
            first
                .iter()
                .any(|event| event.kind().as_str() == "pull_merged")
        );
        assert!(first.iter().all(|event| event.event_time.is_some()));
        assert!(
            first
                .iter()
                .all(|event| !event.id.as_str().starts_with("repo:repo:"))
        );
        assert!(
            first
                .iter()
                .all(|event| event.related == vec![Subject::Change(Ticket::new("SWM-7").unwrap())])
        );
        let again = GitHubPull {
            number: 7,
            state: "closed".to_owned(),
            draft: false,
            created_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-03T00:00:00Z".to_owned(),
            closed_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merged_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merge_commit_sha: Some("merge".to_owned()),
            head: GitHubHead {
                sha: "head".to_owned(),
                r#ref: "SWM-7-feature".to_owned(),
            },
            mergeable: Some(true),
            title: "SWM-7: add factory".to_owned(),
        }
        .into_events(&repo, None, None)
        .unwrap();
        assert_eq!(first, again);
    }
}
