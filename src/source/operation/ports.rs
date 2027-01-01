// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Closed non-Linear methods. A command profile never grants an arbitrary URL.
use super::{Profile, RUN, Run};
use ix_trace_rs::implements;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[doc(hidden)]
pub enum Port {
    RepositoryValidate,
    PullRequestDetail,
    OpenPullRequests,
    ChangePullRequests,
    ReviewPull,
    PushActivity,
    MainHead,
    MainCheckState,
    ProtectedReviewHead,
    MarkdownFiles,
    DraftTimeline,
    HostAuthStatus,
    ReconcilePulls,
    CoordinatorPulls,
    BranchCandidates,
    RepoPullPage,
    RepoPullDetail,
    RepoMergeability,
    RepoPullEvents,
    RepoCommitStatus,
    ControllerMerge,
    LeadPullHeads,
    HistoryPulls,
    HistoryPull,
    HistoryCommits,
    HistoryDepartment,
    LaneRead,
    LaneWrite,
    LaneClear,
    BoardProgramRead,
    BoardOriginalRead,
    BoardCompareCommit,
    BoardCommitReadback,
    BoardJournalAppend,
    BoardJournalCheckpoint,
    BoardJournalCursorAdvance,
}

impl Run {
    #[implements("FR-031-AC-8")]
    pub(super) fn permits(&self, port: Port) -> bool {
        use Port::*;
        use Profile::*;
        let leaf = self.leaf.as_str();
        let inventory =
            self.profile == Fleet && matches!(leaf, "coordinator check" | "coordinator hook");
        let repo = self.profile == Ingest && self.repo;
        let guard = matches!(self.profile, Control | Flow)
            || (self.profile == Plan && (leaf.starts_with("plan ") || self.planning));
        let logjam = leaf == "logjam" && self.pull_requests;
        match port {
            BoardProgramRead | BoardOriginalRead | BoardCommitReadback => {
                self.profile == BoardOwner || self.leaf == "flow round" && self.board_write
            }
            BoardCompareCommit => {
                self.board_write && (self.profile == BoardOwner || self.leaf == "flow round")
            }
            BoardJournalAppend | BoardJournalCheckpoint | BoardJournalCursorAdvance => {
                self.board_write
                    && matches!(leaf, "factory forecast" | "factory advance" | "flow round")
            }
            HostAuthStatus => leaf == "host check",
            ControllerMerge => leaf == "plan controller",
            LeadPullHeads => inventory || matches!(leaf, "lead list" | "lead check" | "fleet tick"),
            HistoryPulls | HistoryPull | HistoryCommits | HistoryDepartment => {
                matches!(leaf, "retro snapshot" | "retro backfill")
            }
            RepositoryValidate => leaf == "program check",
            ReconcilePulls => leaf == "reconcile",
            CoordinatorPulls => inventory,
            BranchCandidates => inventory || leaf == "reconcile",
            RepoPullPage | RepoPullDetail | RepoMergeability | RepoPullEvents
            | RepoCommitStatus => repo,
            OpenPullRequests => matches!(leaf, "scope blocks" | "fleet tick"),
            PullRequestDetail => {
                logjam || matches!(self.profile, Lead | Fleet | History) && !inventory
            }
            ChangePullRequests => guard,
            ReviewPull => leaf == "review gate",
            PushActivity => guard || repo,
            MainHead => guard,
            MainCheckState => logjam,
            ProtectedReviewHead => leaf == "review protected-provider",
            MarkdownFiles => matches!(
                leaf,
                "review merge-ready" | "review gate" | "review approval"
            ),
            DraftTimeline => self.profile == History,
            LaneRead => {
                matches!(
                    self.profile,
                    Workspace | Flow | Fleet | Lead | History | Plan | Control
                ) || matches!(leaf, "coordinator hook" | "coordinator retry")
            }
            LaneWrite => matches!(
                leaf,
                "scope set" | "scope resolve" | "scope expand" | "fleet assign"
            ),
            LaneClear => matches!(leaf, "scope clear" | "program lane remove"),
        }
    }
}

pub(crate) fn board_timeout(port: Port) -> Result<std::time::Duration, String> {
    use std::{sync::atomic::Ordering, time::Duration};

    let Some(Ok(run)) = RUN.get() else {
        return Err("E228: missing parsed Board owner authority".into());
    };
    if !run.permits(port) {
        return Err("E228: undeclared Board owner operation".into());
    }
    let remaining = Duration::from_secs(30)
        .saturating_sub(run.started.elapsed())
        .min(Duration::from_secs(10));
    let (counter, ceiling) = if matches!(
        port,
        Port::BoardCompareCommit
            | Port::BoardJournalAppend
            | Port::BoardJournalCheckpoint
            | Port::BoardJournalCursorAdvance
    ) {
        (&run.board_writes, 1)
    } else {
        (&run.board_reads, 16)
    };
    if remaining.is_zero()
        || counter
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |sent| {
                (sent < ceiling).then_some(sent + 1)
            })
            .is_err()
    {
        return Err("E228: Board owner call bound exhausted".into());
    }
    Ok(remaining)
}

impl Port {
    /// Embedded callers retain the ordinary library API. A parsed command,
    /// including an unrecognized one, can never fall through to that path.
    pub(crate) fn admit(self) -> Result<(), String> {
        match RUN.get() {
            None => Ok(()),
            Some(Ok(run)) if run.permits(self) => Ok(()),
            _ => Err(format!(
                "E228: undeclared {self:?} for parsed command and mode"
            )),
        }
    }
}

/// One count per send, including repeated pages and conditional requests.
/// All clones and worker threads draw on the same parsed invocation.
#[implements("FR-031-AC-8")]
pub(crate) fn github_timeout(
    remaining: std::time::Duration,
) -> Result<std::time::Duration, String> {
    match RUN.get() {
        None => Ok(remaining),
        Some(Err(_)) => Err("E228: undeclared GitHub operation".into()),
        Some(Ok(run)) => run.github_timeout(remaining),
    }
}

impl Run {
    fn github_timeout(
        &self,
        remaining: std::time::Duration,
    ) -> Result<std::time::Duration, String> {
        use std::{sync::atomic::Ordering, time::Duration};
        let seconds = match self.profile {
            Profile::Control | Profile::Flow => Some(15),
            Profile::History if self.leaf == "retro snapshot" => self.snapshot_timeout,
            _ => None,
        };
        let remaining = seconds.map_or(remaining, |s| {
            remaining.min(Duration::from_secs(s).saturating_sub(self.started.elapsed()))
        });
        let ceiling = if self.profile == Profile::Control {
            32
        } else {
            usize::MAX
        };
        if remaining.is_zero()
            || self
                .github_sends
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |sent| {
                    (sent < ceiling).then(|| sent + 1)
                })
                .is_err()
        {
            return Err("E228: GitHub source deadline or request ceiling exhausted".into());
        }
        Ok(remaining)
    }
}
