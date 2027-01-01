// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Every recorded change of a pull request's draft state.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::Deserialize;

use super::changes::{repository_parts, seconds};
use super::{PullRequestReads, string_literal};

/// Pull requests asked for in one request.
const PULL_REQUESTS: usize = 25;
/// Draft events read of each, newest first: the most GitHub gives at once.
const EVENTS: usize = 100;

/// The draft changes of one pull request.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DraftChanges {
    /// Whether it became ready, and the Unix seconds of each change, oldest first.
    pub changes: Vec<(bool, i64)>,
    /// Whether there are none before these.
    pub complete: bool,
}

impl DraftChanges {
    /// Whether the pull request, which is a draft now if `draft`, was one at `at`; `None` when
    /// that is before the earliest change known.
    #[must_use]
    #[implements("FR-078-AC-2")]
    pub fn draft_at(&self, draft: bool, at: i64) -> Option<bool> {
        match self.last(at) {
            Some((ready, _)) => Some(!ready),
            None if !self.complete => None,
            // The first change turned the state it was created in around.
            None => Some(self.changes.first().map_or(draft, |(ready, _)| *ready)),
        }
    }

    /// The last change at or before `at`.
    #[must_use]
    pub fn last(&self, at: i64) -> Option<(bool, i64)> {
        self.changes
            .iter()
            .rev()
            .find(|(_, change)| *change <= at)
            .copied()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PullRequest {
    number: u64,
    timeline_items: Timeline,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Timeline {
    nodes: Vec<Event>,
    page_info: Earlier,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Earlier {
    has_previous_page: bool,
}

#[derive(Deserialize)]
#[serde(tag = "__typename", deny_unknown_fields)]
enum Event {
    ReadyForReviewEvent {
        #[serde(rename = "createdAt")]
        created_at: String,
    },
    ConvertToDraftEvent {
        #[serde(rename = "createdAt")]
        created_at: String,
    },
}

impl PullRequestReads {
    /// The draft changes of each numbered pull request of `repository` (`owner/name`).
    ///
    /// # Errors
    ///
    /// They could not be read or decoded; nothing partial is returned.
    #[implements("FR-078-AC-1")]
    pub fn draft_changes(
        &self,
        repository: &str,
        numbers: &[u64],
    ) -> Result<BTreeMap<u64, DraftChanges>, String> {
        crate::source::operation::Port::DraftTimeline.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let (owner, name) = repository_parts(repository)?;
        let mut found = BTreeMap::new();
        for chunk in numbers.chunks(PULL_REQUESTS) {
            let pulls = chunk
                .iter()
                .map(|number| {
                    format!(
                        "p{number}: pullRequest(number: {number}) {{ number timelineItems(last: {EVENTS}, \
                         itemTypes: [READY_FOR_REVIEW_EVENT, CONVERT_TO_DRAFT_EVENT]) {{ \
                         pageInfo {{ hasPreviousPage }} nodes {{ __typename \
                         ... on ReadyForReviewEvent {{ createdAt }} ... on ConvertToDraftEvent {{ createdAt }} }} }} }}"
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            let response = graphql.post(&format!(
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
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| "GitHub repository not readable".to_owned())?;
            for pull in repository.values() {
                let pull = PullRequest::deserialize(pull)
                    .map_err(|error| format!("GitHub draft event response: {error}"))?;
                let mut changes = pull
                    .timeline_items
                    .nodes
                    .iter()
                    .map(|event| {
                        Ok(match event {
                            Event::ReadyForReviewEvent { created_at } => {
                                (true, seconds(created_at)?)
                            }
                            Event::ConvertToDraftEvent { created_at } => {
                                (false, seconds(created_at)?)
                            }
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                changes.sort_by_key(|(_, at)| *at);
                found.insert(
                    pull.number,
                    DraftChanges {
                        changes,
                        complete: !pull.timeline_items.page_info.has_previous_page,
                    },
                );
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ix_trace_rs::trace;

    use super::super::fixture;
    use super::*;

    #[test]
    #[trace("FR-078-AC-1", "FR-078-AC-2")]
    fn the_draft_state_of_a_moment_comes_from_the_events_before_it() {
        let event = |kind: &str, minute: u32| {
            format!(r#"{{"__typename":"{kind}","createdAt":"2026-01-01T00:0{minute}:00Z"}}"#)
        };
        let pull = |number: u64, earlier: bool| {
            format!(
                r#""p{number}":{{"number":{number},"timelineItems":{{"pageInfo":{{"hasPreviousPage":{earlier}}},"nodes":[{},{}]}}}}"#,
                event("ReadyForReviewEvent", 2),
                event("ConvertToDraftEvent", 4),
            )
        };
        let (address, server) = fixture::serve(vec![format!(
            r#"{{"data":{{"repository":{{{},{}}}}}}}"#,
            pull(1, false),
            pull(2, true)
        )]);
        let reads = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        );
        let found = reads.draft_changes("example-org/example", &[1, 2]).unwrap();
        assert!(server.join().unwrap()[0].contains("p2: pullRequest(number: 2)"));
        let minute = |minute: i64| seconds("2026-01-01T00:00:00Z").unwrap() + minute * 60;
        let states = |number| [1, 2, 3, 4].map(|at| found[&number].draft_at(true, minute(at)));
        assert_eq!(
            states(1),
            [Some(true), Some(false), Some(false), Some(true)]
        );
        // An earlier event was not read.
        assert_eq!(states(2), [None, Some(false), Some(false), Some(true)]);
        let never = DraftChanges {
            changes: Vec::new(),
            complete: true,
        };
        assert_eq!(never.draft_at(true, 0), Some(true));
        assert_eq!(never.draft_at(false, 0), Some(false));
    }
}
