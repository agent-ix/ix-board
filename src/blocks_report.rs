// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `scope blocks`: each Block of a program with its tickets, holding lanes and open PRs, and
//! the findings that make a Block inconsistent.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Serialize;

use crate::block::{BlockSlug, slugs_of_labels};
use crate::fleet::open_prs::OpenPr;
use crate::fleet::pr_identity::{
    BlockIdentity, Via, block_identity, block_through_tickets, contains_ticket,
};
use crate::program_review::AssignmentMode;
use crate::work_scope::Scope;
use crate::{Issue, WorkflowStateType, WorkspaceSnapshot};

/// The report's schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Where the open PRs came from.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PrsSource {
    /// The tick-written open-PR record, this old.
    TickRecord {
        /// Age of the record at the report time.
        age_ms: i64,
    },
    /// One live scan of the program repositories.
    Live,
}

/// A source the report could not read.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Unavailable {
    /// The source.
    pub source: String,
    /// Why.
    pub reason: String,
}

/// A ticket of a Block.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BlockTicket {
    /// Ticket identifier.
    pub id: String,
    /// Workflow state name.
    pub state: String,
    /// Not completed or canceled.
    pub open: bool,
    /// Whether Linear returned every label of the ticket.
    pub labels_complete: bool,
}

/// An open PR of a Block.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BlockPr {
    /// `owner/name`.
    pub repo: String,
    /// Web URL.
    pub url: String,
    /// Always `open`: only open PRs are reported.
    pub state: &'static str,
    /// The route that attributed it.
    pub via: Via,
}

/// A Block finding.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Flag {
    /// A ticket of the Block carries another Block's label too.
    SeveralBlocks,
    /// More than one open PR of the Block in one repository.
    SeveralPrsInRepo,
    /// An open ticket and no open PR by any route.
    LabelWithoutPr,
    /// A lane holding the Block holds tickets of another Block.
    LaneSpansBlocks,
    /// A PR's title and branch name this Block and another one.
    TitleBranchSlugMismatch,
}

/// One Block.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BlockEntry {
    /// The slug.
    pub slug: String,
    /// The Linear label, `block/<slug>`.
    pub label: String,
    /// Tickets carrying the label.
    pub tickets: Vec<BlockTicket>,
    /// Roster lanes whose description token names the Block.
    pub lanes: Vec<String>,
    /// Open PRs attributed to the Block.
    pub prs: Vec<BlockPr>,
    /// Findings.
    pub flags: Vec<Flag>,
}

/// A ticket carrying labels of several Blocks.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TicketInSeveralBlocks {
    /// Ticket identifier.
    pub ticket: String,
    /// Its Block labels.
    pub labels: Vec<String>,
}

/// An open PR without Block identity that names a program ticket without a Block label.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UnlabelledPr {
    /// Web URL.
    pub url: String,
    /// `owner/name`.
    pub repo: String,
    /// The program tickets it names.
    pub tickets: Vec<String>,
}

/// A ticket a lane holds that belongs to another Block.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ForeignTicket {
    /// Ticket identifier.
    pub ticket: String,
    /// Its Block labels.
    pub labels: Vec<String>,
}

/// A lane whose scope tickets reach beyond the Block its token names.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct LaneSpanningBlocks {
    /// The lane.
    pub lane: String,
    /// Its token, `block/<slug>:`.
    pub token: String,
    /// The tickets of other Blocks.
    pub foreign: Vec<ForeignTicket>,
}

/// A PR whose title and branch name different Blocks.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SlugMismatch {
    /// Web URL.
    pub url: String,
    /// The Block the title names.
    pub title_slug: String,
    /// The Block the branch names.
    pub branch_slug: String,
}

/// The `scope blocks` report.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BlocksReport {
    /// [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The program.
    pub program: String,
    /// Its assignment mode.
    pub assignment: AssignmentMode,
    /// When the Linear snapshot was fetched, Unix seconds.
    pub snapshot_fetched_at: i64,
    /// Where the open PRs came from; null when they could not be read.
    pub prs_source: Option<PrsSource>,
    /// Every Block, by slug.
    pub blocks: Vec<BlockEntry>,
    /// Tickets carrying labels of several Blocks.
    pub tickets_in_several_blocks: Vec<TicketInSeveralBlocks>,
    /// PRs without Block identity naming program tickets without a Block label (`blocks` mode
    /// only).
    pub unlabelled_prs: Vec<UnlabelledPr>,
    /// Lanes holding tickets of a Block other than their token's.
    pub lanes_spanning_blocks: Vec<LaneSpanningBlocks>,
    /// PRs whose title and branch name different Blocks.
    pub slug_mismatches: Vec<SlugMismatch>,
    /// Sources that could not be read.
    pub unavailable: Vec<Unavailable>,
}

impl BlocksReport {
    /// Whether the report has any finding or unread source: `scope blocks` then exits 1.
    #[must_use]
    #[implements("FR-069-AC-11")]
    pub fn has_findings(&self) -> bool {
        self.blocks.iter().any(|block| !block.flags.is_empty())
            || !self.tickets_in_several_blocks.is_empty()
            || !self.unlabelled_prs.is_empty()
            || !self.lanes_spanning_blocks.is_empty()
            || !self.slug_mismatches.is_empty()
            || !self.unavailable.is_empty()
    }
}

/// What the report is built from.
pub struct BlocksInput<'a> {
    /// The program.
    pub program: &'a str,
    /// Its assignment mode.
    pub assignment: AssignmentMode,
    /// The Linear snapshot.
    pub snapshot: &'a WorkspaceSnapshot,
    /// The program's ticket identifiers, upper case.
    pub members: &'a BTreeSet<String>,
    /// The roster lanes' relay scopes.
    pub lane_scopes: &'a BTreeMap<String, Scope>,
    /// The open PRs of the program repositories; `None` when they could not be read.
    pub prs: Option<&'a [OpenPr]>,
    /// Where `prs` came from.
    pub prs_source: Option<PrsSource>,
    /// Sources already found unreadable.
    pub unavailable: Vec<Unavailable>,
}

fn repo_of(url: &str) -> String {
    url.strip_prefix("https://github.com/")
        .and_then(|rest| rest.split("/pull/").next())
        .unwrap_or(url)
        .to_owned()
}

fn is_open(issue: &Issue) -> bool {
    !matches!(
        issue.state_type,
        WorkflowStateType::Completed | WorkflowStateType::Canceled
    )
}

fn block_labels(issue: &Issue) -> Vec<String> {
    slugs_of_labels(issue.labels.iter().map(String::as_str))
        .iter()
        .map(BlockSlug::label)
        .collect()
}

/// Builds the report.
#[must_use]
#[implements(
    "FR-069-AC-5",
    "FR-069-AC-6",
    "FR-069-AC-7",
    "FR-069-AC-8",
    "FR-069-AC-9",
    "FR-069-AC-10"
)]
pub fn build(input: BlocksInput<'_>) -> BlocksReport {
    let mut report = BlocksReport {
        schema_version: SCHEMA_VERSION,
        program: input.program.to_owned(),
        assignment: input.assignment,
        snapshot_fetched_at: input.snapshot.fetched_at,
        prs_source: input.prs_source,
        blocks: Vec::new(),
        tickets_in_several_blocks: Vec::new(),
        unlabelled_prs: Vec::new(),
        lanes_spanning_blocks: Vec::new(),
        slug_mismatches: Vec::new(),
        unavailable: input.unavailable,
    };
    let held = input
        .lane_scopes
        .values()
        .flat_map(Scope::tickets)
        .map(|ticket| ticket.to_ascii_uppercase())
        .collect::<BTreeSet<_>>();
    let issues = input
        .snapshot
        .issues
        .iter()
        .filter(|issue| {
            let id = issue.identifier.to_ascii_uppercase();
            input.members.contains(&id) || held.contains(&id)
        })
        .collect::<Vec<_>>();
    let by_id = issues
        .iter()
        .map(|issue| (issue.identifier.to_ascii_uppercase(), *issue))
        .collect::<BTreeMap<_, _>>();
    let mut blocks = BTreeMap::<BlockSlug, BlockEntry>::new();
    let entry = |blocks: &mut BTreeMap<BlockSlug, BlockEntry>, slug: &BlockSlug| {
        blocks.entry(slug.clone()).or_insert_with(|| BlockEntry {
            slug: slug.as_str().to_owned(),
            label: slug.label(),
            tickets: Vec::new(),
            lanes: Vec::new(),
            prs: Vec::new(),
            flags: Vec::new(),
        });
    };
    for issue in &issues {
        if !issue.labels_complete {
            report.unavailable.push(Unavailable {
                source: "linear_labels".to_owned(),
                reason: format!("{} has more labels than were read", issue.identifier),
            });
        }
        let slugs = slugs_of_labels(issue.labels.iter().map(String::as_str));
        for slug in &slugs {
            entry(&mut blocks, slug);
            if let Some(block) = blocks.get_mut(slug) {
                block.tickets.push(BlockTicket {
                    id: issue.identifier.clone(),
                    state: issue.state_name.clone(),
                    open: is_open(issue),
                    labels_complete: issue.labels_complete,
                });
                if slugs.len() > 1 {
                    block.flags.push(Flag::SeveralBlocks);
                }
            }
        }
        if slugs.len() > 1 {
            report
                .tickets_in_several_blocks
                .push(TicketInSeveralBlocks {
                    ticket: issue.identifier.clone(),
                    labels: block_labels(issue),
                });
        }
    }
    for (lane, scope) in input.lane_scopes {
        let Some(slug) = scope
            .description
            .as_deref()
            .and_then(BlockSlug::from_description)
        else {
            continue;
        };
        entry(&mut blocks, &slug);
        let foreign = scope
            .tickets()
            .iter()
            .filter_map(|ticket| by_id.get(&ticket.to_ascii_uppercase()))
            .filter(|issue| {
                let slugs = slugs_of_labels(issue.labels.iter().map(String::as_str));
                slugs.iter().any(|other| *other != slug) || slugs.len() > 1
            })
            .map(|issue| ForeignTicket {
                ticket: issue.identifier.clone(),
                labels: block_labels(issue),
            })
            .collect::<Vec<_>>();
        if let Some(block) = blocks.get_mut(&slug) {
            block.lanes.push(lane.clone());
            if !foreign.is_empty() {
                block.flags.push(Flag::LaneSpansBlocks);
            }
        }
        if !foreign.is_empty() {
            report.lanes_spanning_blocks.push(LaneSpanningBlocks {
                lane: lane.clone(),
                token: slug.token(),
                foreign,
            });
        }
    }
    for pr in input.prs.unwrap_or_default() {
        match block_identity(&pr.title, &pr.head_ref) {
            BlockIdentity::Block { slug, via } => {
                entry(&mut blocks, &slug);
                if let Some(block) = blocks.get_mut(&slug) {
                    block.prs.push(BlockPr {
                        repo: repo_of(&pr.url),
                        url: pr.url.clone(),
                        state: "open",
                        via,
                    });
                }
            }
            BlockIdentity::Mismatch { title, branch } => {
                for slug in [&title, &branch] {
                    entry(&mut blocks, slug);
                    if let Some(block) = blocks.get_mut(slug) {
                        block.flags.push(Flag::TitleBranchSlugMismatch);
                    }
                }
                report.slug_mismatches.push(SlugMismatch {
                    url: pr.url.clone(),
                    title_slug: title.as_str().to_owned(),
                    branch_slug: branch.as_str().to_owned(),
                });
            }
            BlockIdentity::None => {
                let attached = issues
                    .iter()
                    .filter(|issue| issue.pull_requests.iter().any(|fact| fact.url == pr.url))
                    .copied()
                    .collect::<Vec<_>>();
                let named = issues
                    .iter()
                    .filter(|issue| {
                        contains_ticket(&pr.title, &issue.identifier)
                            || contains_ticket(&pr.head_ref, &issue.identifier)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let (matched, via) = if attached.is_empty() {
                    (named, Via::TicketId)
                } else {
                    (attached, Via::Attachment)
                };
                if matched.is_empty() {
                    continue;
                }
                if let Some(slug) = block_through_tickets(&matched) {
                    entry(&mut blocks, &slug);
                    if let Some(block) = blocks.get_mut(&slug) {
                        block.prs.push(BlockPr {
                            repo: repo_of(&pr.url),
                            url: pr.url.clone(),
                            state: "open",
                            via,
                        });
                    }
                    continue;
                }
                let unlabelled = matched
                    .iter()
                    .filter(|issue| {
                        input
                            .members
                            .contains(&issue.identifier.to_ascii_uppercase())
                            && issue.labels_complete
                            && slugs_of_labels(issue.labels.iter().map(String::as_str)).is_empty()
                    })
                    .map(|issue| issue.identifier.clone())
                    .collect::<Vec<_>>();
                if input.assignment == AssignmentMode::Blocks && !unlabelled.is_empty() {
                    report.unlabelled_prs.push(UnlabelledPr {
                        url: pr.url.clone(),
                        repo: repo_of(&pr.url),
                        tickets: unlabelled,
                    });
                }
            }
        }
    }
    for block in blocks.values_mut() {
        let mut per_repo = BTreeMap::<&str, usize>::new();
        for pr in &block.prs {
            *per_repo.entry(pr.repo.as_str()).or_default() += 1;
        }
        if per_repo.values().any(|count| *count > 1) {
            block.flags.push(Flag::SeveralPrsInRepo);
        }
        if input.prs.is_some() && block.prs.is_empty() && block.tickets.iter().any(|t| t.open) {
            block.flags.push(Flag::LabelWithoutPr);
        }
        block.flags.sort_unstable();
        block.flags.dedup();
        block.lanes.sort();
        block.prs.sort_by(|a, b| a.url.cmp(&b.url));
    }
    report.blocks = blocks.into_values().collect();
    report
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::work_scope::{ScopeRef, ScopeRefKind};
    use crate::{IssueId, PullRequestFact, PullRequestStatus, TeamKey};

    fn ticket(identifier: &str, labels: &[&str], done: bool) -> Issue {
        Issue {
            id: IssueId(identifier.to_owned()),
            identifier: identifier.to_owned(),
            title: "t".to_owned(),
            description: None,
            state: if done { "Done" } else { "Started" }.to_owned(),
            state_name: if done { "Done" } else { "In Progress" }.to_owned(),
            state_type: if done {
                WorkflowStateType::Completed
            } else {
                WorkflowStateType::Started
            },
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

    fn pr(repo: &str, n: u32, title: &str, branch: &str) -> OpenPr {
        OpenPr {
            url: format!("https://github.com/{repo}/pull/{n}"),
            title: title.to_owned(),
            head_ref: branch.to_owned(),
        }
    }

    fn lane_scope(description: &str, tickets: &[&str]) -> Scope {
        let mut scope = Scope::new(
            tickets
                .iter()
                .map(|ticket| ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: (*ticket).to_owned(),
                    label: None,
                })
                .collect(),
            Some(description.to_owned()),
            "host-a:prog:orchestrator",
        );
        scope.set_at_ms = 1;
        scope
    }

    fn run(
        issues: Vec<Issue>,
        lanes: &[(&str, Scope)],
        prs: Option<&[OpenPr]>,
        mode: AssignmentMode,
    ) -> BlocksReport {
        let members = issues
            .iter()
            .map(|issue| issue.identifier.to_ascii_uppercase())
            .collect::<BTreeSet<_>>();
        let snapshot = WorkspaceSnapshot {
            fetched_at: 100,
            projects: Vec::new(),
            issues,
        };
        let lane_scopes = lanes
            .iter()
            .map(|(lane, scope)| ((*lane).to_owned(), scope.clone()))
            .collect();
        build(BlocksInput {
            program: "PROG",
            assignment: mode,
            snapshot: &snapshot,
            members: &members,
            lane_scopes: &lane_scopes,
            prs,
            prs_source: prs.map(|_| PrsSource::TickRecord { age_ms: 5 }),
            unavailable: Vec::new(),
        })
    }

    fn block<'a>(report: &'a BlocksReport, slug: &str) -> &'a BlockEntry {
        report
            .blocks
            .iter()
            .find(|block| block.slug == slug)
            .expect("block reported")
    }

    #[test]
    #[trace("FR-069-AC-5", "FR-069-AC-11")]
    fn a_consistent_block_reports_its_tickets_lanes_and_prs_and_no_finding() {
        let prs = [pr("example-org/a", 1, "[block/x] limits", "block/x")];
        let report = run(
            vec![
                ticket("PROG-1", &["block/x"], false),
                ticket("PROG-2", &["block/x"], true),
            ],
            &[(
                "host-a:prog:lane-1",
                lane_scope("block/x: limits", &["PROG-1", "PROG-2"]),
            )],
            Some(&prs),
            AssignmentMode::Blocks,
        );
        assert_eq!(report.schema_version, 1);
        assert_eq!(report.prs_source, Some(PrsSource::TickRecord { age_ms: 5 }));
        let x = block(&report, "x");
        assert_eq!(x.label, "block/x");
        assert_eq!(x.lanes, ["host-a:prog:lane-1"]);
        assert_eq!(x.tickets.len(), 2);
        assert!(x.tickets.iter().any(|t| t.id == "PROG-2" && !t.open));
        assert_eq!(x.prs.len(), 1);
        assert_eq!(x.prs[0].repo, "example-org/a");
        assert_eq!(x.prs[0].via, Via::Title);
        assert!(x.flags.is_empty());
        assert!(!report.has_findings());
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["prs_source"]["kind"], "tick_record");
        assert_eq!(json["blocks"][0]["prs"][0]["via"], "title");
    }

    #[test]
    #[trace("FR-069-AC-6", "FR-069-AC-11")]
    fn a_ticket_in_two_blocks_flags_both() {
        let report = run(
            vec![ticket("PROG-1", &["block/x", "block/y"], false)],
            &[],
            Some(&[]),
            AssignmentMode::Blocks,
        );
        for slug in ["x", "y"] {
            assert!(block(&report, slug).flags.contains(&Flag::SeveralBlocks));
        }
        assert_eq!(report.tickets_in_several_blocks[0].ticket, "PROG-1");
        assert_eq!(
            report.tickets_in_several_blocks[0].labels,
            ["block/x", "block/y"]
        );
        assert!(report.has_findings());
    }

    #[test]
    #[trace("FR-069-AC-7")]
    fn two_open_prs_of_a_block_in_one_repository_are_flagged() {
        let prs = [
            pr("example-org/a", 1, "[block/x] one", "block/x"),
            pr("example-org/a", 2, "two", "block/x/two"),
            pr("example-org/b", 3, "[block/y] other", "block/y"),
        ];
        let report = run(
            vec![
                ticket("PROG-1", &["block/x"], false),
                ticket("PROG-2", &["block/y"], false),
            ],
            &[],
            Some(&prs),
            AssignmentMode::Blocks,
        );
        assert!(block(&report, "x").flags.contains(&Flag::SeveralPrsInRepo));
        assert!(block(&report, "y").flags.is_empty());
    }

    #[test]
    #[trace("FR-069-AC-8")]
    fn an_unlabelled_pr_is_reported_only_in_blocks_mode() {
        let prs = [pr("example-org/a", 4, "fix PROG-3", "prog-3")];
        let issues = || vec![ticket("PROG-3", &["bug"], false)];
        let blocks = run(issues(), &[], Some(&prs), AssignmentMode::Blocks);
        assert_eq!(blocks.unlabelled_prs.len(), 1);
        assert_eq!(blocks.unlabelled_prs[0].tickets, ["PROG-3"]);
        assert!(blocks.has_findings());
        let queue = run(issues(), &[], Some(&prs), AssignmentMode::ReadyQueue);
        assert!(queue.unlabelled_prs.is_empty());
        assert!(!queue.has_findings());
    }

    #[test]
    #[trace("FR-069-AC-9", "FR-069-AC-4")]
    fn an_open_ticket_without_a_pr_flags_label_without_pr_and_tickets_route_prs() {
        let mut attached = ticket("PROG-5", &["block/z"], false);
        attached.pull_requests.push(PullRequestFact {
            url: "https://github.com/example-org/a/pull/9".to_owned(),
            repo: "example-org/a".to_owned(),
            number: 9,
            status: PullRequestStatus::Open,
            draft: false,
            created_at: None,
            merged_at: None,
        });
        let prs = [pr("example-org/a", 9, "untitled", "feature")];
        let report = run(
            vec![attached, ticket("PROG-6", &["block/w"], false)],
            &[],
            Some(&prs),
            AssignmentMode::Blocks,
        );
        let z = block(&report, "z");
        assert_eq!(z.prs[0].via, Via::Attachment);
        assert!(z.flags.is_empty());
        assert_eq!(block(&report, "w").flags, [Flag::LabelWithoutPr]);
        let unread = run(
            vec![ticket("PROG-6", &["block/w"], false)],
            &[],
            None,
            AssignmentMode::Blocks,
        );
        assert!(
            block(&unread, "w").flags.is_empty(),
            "an unread PR source proves no absence"
        );
    }

    #[test]
    #[trace("FR-069-AC-10", "FR-069-AC-4")]
    fn a_lane_holding_another_blocks_ticket_spans_blocks_and_a_mismatch_is_listed() {
        let prs = [pr("example-org/a", 7, "[block/x] work", "block/y")];
        let report = run(
            vec![
                ticket("PROG-1", &["block/x"], false),
                ticket("PROG-2", &["block/y"], false),
            ],
            &[(
                "host-a:prog:lane-1",
                lane_scope("block/x: work", &["PROG-1", "PROG-2"]),
            )],
            Some(&prs),
            AssignmentMode::Blocks,
        );
        let x = block(&report, "x");
        assert!(x.flags.contains(&Flag::LaneSpansBlocks));
        assert!(x.flags.contains(&Flag::TitleBranchSlugMismatch));
        assert!(x.prs.is_empty(), "a mismatched PR belongs to no Block");
        assert_eq!(report.lanes_spanning_blocks[0].token, "block/x:");
        assert_eq!(report.lanes_spanning_blocks[0].foreign[0].ticket, "PROG-2");
        assert_eq!(report.slug_mismatches[0].title_slug, "x");
        assert_eq!(report.slug_mismatches[0].branch_slug, "y");
    }

    #[test]
    #[trace("FR-069-AC-5", "FR-069-AC-11")]
    fn an_incomplete_label_list_is_an_unavailable_source() {
        let mut partial = ticket("PROG-1", &["block/x"], false);
        partial.labels_complete = false;
        let report = run(vec![partial], &[], Some(&[]), AssignmentMode::Blocks);
        assert_eq!(report.unavailable[0].source, "linear_labels");
        assert!(!block(&report, "x").tickets[0].labels_complete);
        assert!(report.has_findings());
    }
}
