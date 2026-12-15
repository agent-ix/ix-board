// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Which work an open pull request belongs to. A Block identity in the title prefix or the
//! branch decides first; only a PR without one is attributed through tickets, and then to a
//! Block only when every matched ticket carries the same single Block label.

use ix_trace_rs::implements;
use serde::Serialize;

use crate::Issue;
use crate::block::{BlockSlug, single_block};

/// The route that attributed a pull request.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Via {
    /// The `[block/<slug>]` title prefix.
    Title,
    /// The `block/<slug>` branch.
    Branch,
    /// A Linear attachment on a ticket.
    Attachment,
    /// A ticket id in the title or branch.
    TicketId,
}

/// The Block identity a pull request's title and branch carry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlockIdentity {
    /// Neither the title nor the branch names a Block.
    None,
    /// The PR belongs to this Block only; ticket routes are not applied to it.
    Block {
        /// The Block.
        slug: BlockSlug,
        /// The title when it parses, else the branch.
        via: Via,
    },
    /// The title and the branch name different Blocks: the PR belongs to no Block.
    Mismatch {
        /// The Block the title names.
        title: BlockSlug,
        /// The Block the branch names.
        branch: BlockSlug,
    },
}

/// The Block identity of a PR from its title and head branch.
#[must_use]
#[implements("FR-069-AC-4")]
pub fn block_identity(title: &str, head_ref: &str) -> BlockIdentity {
    match (
        BlockSlug::from_pr_title(title),
        BlockSlug::from_branch(head_ref),
    ) {
        (Some(title), Some(branch)) if title != branch => BlockIdentity::Mismatch { title, branch },
        (Some(slug), _) => BlockIdentity::Block {
            slug,
            via: Via::Title,
        },
        (None, Some(slug)) => BlockIdentity::Block {
            slug,
            via: Via::Branch,
        },
        (None, None) => BlockIdentity::None,
    }
}

/// The Block a PR without Block identity reaches through its matched tickets: the one Block
/// every matched ticket carries as its only Block label in a complete list. None when no ticket
/// matched, or any matched ticket has no Block, several, or an incomplete label list.
#[must_use]
#[implements("FR-069-AC-4")]
pub fn block_through_tickets(tickets: &[&Issue]) -> Option<BlockSlug> {
    let mut blocks = tickets
        .iter()
        .map(|issue| single_block(&issue.labels, issue.labels_complete));
    let first = blocks.next()??;
    blocks
        .all(|other| other.as_ref() == Some(&first))
        .then_some(first)
}

/// Whether `text` names `identifier` (or the last `/` segment of it) as a whole ticket id,
/// case-insensitively.
#[must_use]
#[implements("FR-041-AC-25")]
pub fn contains_ticket(text: &str, identifier: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    let identifier = identifier
        .rsplit('/')
        .next()
        .unwrap_or(identifier)
        .trim()
        .to_ascii_uppercase();
    upper.match_indices(&identifier).any(|(start, matched)| {
        let end = start + matched.len();
        let before_ok = upper[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        let after_ok = upper[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        before_ok && after_ok
    })
}

/// The tickets an open PR without Block identity reaches, and the route: the tickets it is
/// attached to in the tracker when there are any, else those its title or branch names.
#[must_use]
#[implements("FR-069-AC-4", "FR-069-AC-12")]
pub fn matched_tickets<'a>(
    url: &str,
    title: &str,
    head_ref: &str,
    issues: &[&'a Issue],
) -> (Vec<&'a Issue>, Via) {
    let attached = issues
        .iter()
        .filter(|issue| issue.pull_requests.iter().any(|fact| fact.url == url))
        .copied()
        .collect::<Vec<_>>();
    if !attached.is_empty() {
        return (attached, Via::Attachment);
    }
    let named = issues
        .iter()
        .filter(|issue| {
            contains_ticket(title, &issue.identifier)
                || contains_ticket(head_ref, &issue.identifier)
        })
        .copied()
        .collect::<Vec<_>>();
    (named, Via::TicketId)
}

/// The repository (`owner/name`, lower case) and number of a GitHub pull-request URL.
#[must_use]
pub fn pull_request_key(url: &str) -> Option<(String, u64)> {
    let rest = url.strip_prefix("https://github.com/")?;
    let (repository, number) = rest.split_once("/pull/")?;
    let number = number.split(['/', '#', '?']).next()?.parse().ok()?;
    Some((repository.to_ascii_lowercase(), number))
}

/// The work a lane holds, as the lane pull-request rule reads it.
#[derive(Clone, Debug, Default)]
pub struct LaneWork<'a> {
    /// The Block the lane's token names.
    pub block: Option<BlockSlug>,
    /// The ticket identifiers of the lane scope.
    pub tickets: Vec<String>,
    /// The PR the lane's roster binding requests: repository (`owner/name`) and number.
    pub requested: Option<(&'a str, u64)>,
}

/// Whether an open PR is the lane's: it belongs to the lane's Block, the lane's binding requests
/// it, or it has no Block identity, belongs to no other Block and reaches a lane scope ticket by
/// attachment or ticket identifier. `issues` is the tracker snapshot the tickets are read from.
#[must_use]
#[implements("FR-069-AC-12", "FR-034-AC-52")]
pub fn lane_owns_pr(
    lane: &LaneWork<'_>,
    url: &str,
    title: &str,
    head_ref: &str,
    issues: &[&Issue],
) -> bool {
    match block_identity(title, head_ref) {
        BlockIdentity::Block { slug, .. } => return lane.block.as_ref() == Some(&slug),
        BlockIdentity::Mismatch { .. } => return false,
        BlockIdentity::None => {}
    }
    if let (Some((repository, number)), Some(key)) = (lane.requested, pull_request_key(url))
        && key == (repository.to_ascii_lowercase(), number)
    {
        return true;
    }
    let (mut matched, _) = matched_tickets(url, title, head_ref, issues);
    if matched.is_empty() {
        // A PR naming a lane ticket the snapshot does not hold is still reached by its id.
        return lane
            .tickets
            .iter()
            .any(|ticket| contains_ticket(title, ticket) || contains_ticket(head_ref, ticket));
    }
    let through = block_through_tickets(&matched);
    if through.is_some() && through == lane.block {
        return true;
    }
    matched.retain(|issue| {
        lane.tickets
            .iter()
            .any(|ticket| ticket.eq_ignore_ascii_case(&issue.identifier))
    });
    !matched.is_empty() && through.is_none()
}

#[cfg(test)]
pub(crate) mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::{IssueId, TeamKey, WorkflowStateType};

    fn slug(text: &str) -> BlockSlug {
        BlockSlug::new(text).unwrap()
    }

    pub(crate) fn ticket(identifier: &str, labels: &[&str]) -> Issue {
        Issue {
            id: IssueId(identifier.to_owned()),
            identifier: identifier.to_owned(),
            title: "t".to_owned(),
            description: None,
            state: "Started".to_owned(),
            state_name: "In Progress".to_owned(),
            state_type: WorkflowStateType::Started,
            parent_id: None,
            team_key: TeamKey("PROG".to_owned()),
            assignee_id: None,
            assignee_name: None,
            project_id: None,
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: Vec::new(),
            attachments_complete: true,
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            labels_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: Vec::new(),
        }
    }

    #[test]
    #[trace("FR-069-AC-4")]
    fn a_block_identity_decides_before_any_ticket() {
        assert_eq!(
            block_identity("[block/x] fix PROG-1", "feature/PROG-1"),
            BlockIdentity::Block {
                slug: slug("x"),
                via: Via::Title
            }
        );
        assert_eq!(
            block_identity("fix PROG-1", "block/x/part"),
            BlockIdentity::Block {
                slug: slug("x"),
                via: Via::Branch
            }
        );
        assert_eq!(
            block_identity("[block/x] work", "block/y"),
            BlockIdentity::Mismatch {
                title: slug("x"),
                branch: slug("y")
            }
        );
        assert_eq!(
            block_identity("[block/x] work", "block/x"),
            BlockIdentity::Block {
                slug: slug("x"),
                via: Via::Title
            }
        );
        assert_eq!(block_identity("PROG-1 work", "prog-1"), BlockIdentity::None);
    }

    #[test]
    #[trace("FR-069-AC-4")]
    fn tickets_lead_to_a_block_only_when_they_all_agree_on_one() {
        let x1 = ticket("PROG-1", &["block/x"]);
        let x2 = ticket("PROG-2", &["bug", "block/x"]);
        let y = ticket("PROG-3", &["block/y"]);
        let both = ticket("PROG-4", &["block/x", "block/y"]);
        let none = ticket("PROG-5", &["bug"]);
        let mut partial = ticket("PROG-6", &["block/x"]);
        partial.labels_complete = false;
        assert_eq!(block_through_tickets(&[&x1, &x2]), Some(slug("x")));
        assert_eq!(block_through_tickets(&[&x1, &y]), None);
        assert_eq!(block_through_tickets(&[&both]), None);
        assert_eq!(block_through_tickets(&[&x1, &none]), None);
        assert_eq!(block_through_tickets(&[&partial]), None);
        assert_eq!(block_through_tickets(&[]), None);
    }

    #[test]
    #[trace("FR-041-AC-25")]
    fn ticket_ids_match_whole_identifiers_only() {
        assert!(contains_ticket("fix prog-12 now", "PROG-12"));
        assert!(!contains_ticket("fix PROG-123", "PROG-12"));
        assert!(!contains_ticket("PROG-12x", "PROG-12"));
        assert!(!contains_ticket("XPROG-12", "PROG-12"));
        assert!(contains_ticket("feature/prog-12-x", "PROG-12"));
    }
}
