// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M50 parsed authority. Install once before the first early CLI dispatch.
//! Library callers remain ordinary local callers and receive no operator share.
use std::sync::OnceLock;
mod ports;
pub use ports::Port;
pub(crate) use ports::board_timeout;
pub(crate) use ports::github_timeout;

use crate::{Error, quota::RequestClass};
use clap::ArgMatches;
use ix_trace_rs::implements;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Profile {
    Local,
    BoardOwner,
    Workspace,
    Summary,
    Plan,
    Control,
    Flow,
    Fleet,
    Review,
    Lead,
    Ingest,
    History,
    Metrics,
    Host,
    Problem,
    Project,
    Cadence,
}
include!(concat!(env!("OUT_DIR"), "/source_commands.rs"));

#[derive(Debug)]
struct Run {
    started: std::time::Instant,
    github_sends: std::sync::atomic::AtomicUsize,
    board_reads: std::sync::atomic::AtomicUsize,
    board_writes: std::sync::atomic::AtomicUsize,
    board_write: bool,
    snapshot_timeout: Option<u64>,
    leaf: String,
    profile: Profile,
    class: RequestClass,
    tracker: bool,
    build_wake: bool,
    review: bool,
    repo: bool,
    planning: bool,
    pull_requests: bool,
}
static RUN: OnceLock<Result<Run, &'static str>> = OnceLock::new();

fn flag(matches: &ArgMatches, name: &str) -> bool {
    matches.try_get_one::<bool>(name).ok().flatten() == Some(&true)
}
fn supplied(matches: &ArgMatches, name: &str) -> bool {
    matches.try_contains_id(name).unwrap_or(false)
        && matches.value_source(name) == Some(clap::parser::ValueSource::CommandLine)
}
impl Run {
    fn parse(mut matches: &ArgMatches, background: bool) -> Result<Self, &'static str> {
        let mut path = Vec::new();
        while let Some((name, next)) = matches.subcommand() {
            path.push(name);
            matches = next;
        }
        let leaf = path.join(" ");
        let (_, mut profile, mut class, _) = COMMANDS
            .iter()
            .copied()
            .find(|(name, _, _, available)| *available && *name == leaf)
            .ok_or("M50 undeclared parsed command")?;
        if background
            || flag(matches, "deadline_worker")
            || supplied(matches, "scheduled_job")
            || leaf == "coordinator hook"
        {
            class = RequestClass::Background;
        }
        match leaf.as_str() {
            "schedule obligations" | "schedule record" if !supplied(matches, "program") => {
                profile = Profile::Local;
            }
            "factory forecast" if flag(matches, "issue") => profile = Profile::BoardOwner,
            "factory advance" if supplied(matches, "owner_step") => profile = Profile::BoardOwner,
            "drift" if supplied(matches, "evidence") => profile = Profile::Local,
            "coordinator retry" | "plan queue" | "plan delivery show" | "plan radius show"
            | "factory replay" | "factory log" | "factory forecast" => profile = Profile::Local,
            "coordinator hook" if !flag(matches, "refresh") => profile = Profile::Local,
            _ => {}
        }
        let sources = matches
            .try_get_many::<String>("sources")
            .ok()
            .flatten()
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let selected = |name| sources.is_empty() || sources.contains(&name);
        Ok(Self {
            started: std::time::Instant::now(),
            github_sends: std::sync::atomic::AtomicUsize::new(0),
            board_reads: std::sync::atomic::AtomicUsize::new(0),
            board_writes: std::sync::atomic::AtomicUsize::new(0),
            board_write: matches!(
                leaf.as_str(),
                "schedule record"
                    | "schedule reconcile"
                    | "problem feature reconcile"
                    | "factory forecast"
                    | "factory advance"
            ) || leaf == "flow round"
                && flag(matches, "record")
                && supplied(matches, "intervene"),
            snapshot_timeout: matches
                .try_get_one::<u64>("timeout")
                .ok()
                .flatten()
                .copied(),
            leaf,
            profile,
            class,
            tracker: selected("tracker"),
            build_wake: supplied(matches, "build_wake"),
            review: selected("review"),
            repo: selected("repo"),
            planning: flag(matches, "planning_details"),
            pull_requests: !flag(matches, "no_pull_requests"),
        })
    }

    /// Each query name belongs to one actual operation and a closed port.
    #[implements("FR-031-AC-8", "FR-032-AC-14")]
    fn allows(&self, operation: &str) -> bool {
        use Profile::*;
        match operation {
            "FactoryIssueHistories" => return self.leaf == "factory ingest" && self.tracker,
            "LeadRecords" => {
                return matches!(self.leaf.as_str(), "lead check" | "lead defer-cleanup")
                    && !self.build_wake;
            }
            "LaneAuthorComments" => {
                return self.profile != Local
                    && matches!(
                        self.leaf.as_str(),
                        "agents"
                            | "lead list"
                            | "fleet status"
                            | "fleet tick"
                            | "fleet saturation"
                            | "fleet saturation collect"
                            | "coordinator check"
                            | "coordinator hook"
                            | "retro snapshot"
                            | "retro backfill"
                            | "retro eval"
                    );
            }
            _ => {}
        }
        let workspace = matches!(
            operation,
            "WorkspaceProjects"
                | "WorkspaceInitiatives"
                | "WorkspaceIssues"
                | "IssueAttachments"
                | "IssueRelations"
                | "IssueInverseRelations"
                // Incremental workspace refresh reuses these initiative catalog reads.
                | "SummaryInitiatives"
                | "SummaryInitiativeMemberships"
        );
        let summary = matches!(
            operation,
            "SummaryProjects"
                | "SummaryInitiatives"
                | "SummaryProjectMemberships"
                | "SummaryInitiativeMemberships"
        );
        let review = matches!(
            operation,
            "FlowReviewTickets"
                | "FlowReviewRecords"
                | "FlowReviewUpdates"
                | "FlowReviewConfirm"
                | "FlowCancelTimes"
                | "ReviewTicketAttachments"
                | "ReviewTicket"
                | "ReviewPostTicket"
        );
        let history = matches!(
            operation,
            "IssueHistory"
                | "TicketIdentity"
                | "ApprovalHistory"
                | "IssueUpdates"
                | "LabeledIssues"
                | "OpenDecisionIssues"
                | "MarkerComments"
        );
        let completion = matches!(operation, "CompleteStates" | "CompleteIssue");
        match self.profile {
            Local | Cadence | BoardOwner => false,
            Host => self.leaf == "host check" && operation == "HostCheck",
            Problem => matches!(
                operation,
                "ProblemProject" | "ProblemOpenIssue" | "ProblemIssueCreate" | "ReviewComment"
            ),
            Project => match self.leaf.as_str() {
                "project set-status" | "project set-priority" => matches!(
                    operation,
                    "ProjectStatusScope" | "ProjectStatuses" | "ProjectUpdate"
                ),
                "program approve-queue" | "program approve-start" => workspace,
                _ => false,
            },
            Workspace => workspace || (self.leaf == "drift" && history),
            Summary => summary,
            Control => review || completion,
            Plan => review || completion || (self.leaf == "plan show" && workspace),
            Flow => workspace || review,
            Review => {
                review
                    || history
                    || matches!(
                        operation,
                        "ReviewComment"
                            | "ReviewCommentRead"
                            | "ProtectedReviewComment"
                            | "ProtectedReviewPostTarget"
                            | "ReviewLabel"
                            | "ReviewLabelCreate"
                            | "ReviewLabelAdd"
                            | "LabelRemove"
                    )
            }
            Lead => workspace || review || history || completion,
            Fleet => {
                workspace
                    || review
                    || history
                    || (self.leaf == "fleet tick"
                        && matches!(
                            operation,
                            "ProjectStatusScope" | "ProjectStatuses" | "ProjectUpdate"
                        ))
            }
            Ingest => {
                (self.tracker && (workspace || history))
                    || (self.review && (review || operation == "MarkerComments"))
            }
            History => workspace || history || review || operation == "PostMergeDefects",
            Metrics => review || history,
        }
    }
}

pub(crate) fn install(matches: &ArgMatches) {
    // A scheduling hint can only remove privilege, never authorize an operation.
    let background = std::env::var_os("IX_BOARD_REQUEST_CALLER").is_some();
    let _ = RUN.set(Run::parse(matches, background));
}

pub(crate) fn admit(operation: Option<&str>) -> Result<RequestClass, Error> {
    #[cfg(test)]
    if let Some(result) =
        TEST_RUN.with(|slot| slot.borrow().as_ref().map(|run| allowed(run, operation)))
    {
        return result;
    }
    let Some(command) = RUN.get() else {
        return Ok(RequestClass::Background);
    };
    let run = command
        .as_ref()
        .map_err(|reason| Error::InvalidQuotaReservation { reason })?;
    allowed(run, operation)
}

fn allowed(run: &Run, operation: Option<&str>) -> Result<RequestClass, Error> {
    if !operation.is_some_and(|op| run.allows(op)) {
        return Err(Error::InvalidQuotaReservation {
            reason: "E228: undeclared Linear operation for parsed command and mode",
        });
    }
    Ok(run.class)
}

#[cfg(test)]
thread_local! { static TEST_RUN:std::cell::RefCell<Option<Run>>=const{std::cell::RefCell::new(None)}; }

#[cfg(test)]
pub(crate) fn with_parsed<T>(matches: &ArgMatches, run: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TEST_RUN.with(|slot| slot.take());
        }
    }
    TEST_RUN.with(|slot| {
        assert!(
            slot.replace(Some(Run::parse(matches, false).unwrap()))
                .is_none()
        )
    });
    let _reset = Reset;
    run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{Arg, ArgAction, Command};
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-031-AC-8", "FR-032-AC-14")]
    fn registry_refuses_unknown_modes_and_operator_label_promotion() {
        let parse = |argv: &[&str], scheduled: bool| {
            let matches = Command::new("board")
                .subcommand(
                    Command::new("coordinator").subcommand(
                        Command::new("hook").arg(
                            Arg::new("refresh")
                                .long("refresh")
                                .action(ArgAction::SetTrue),
                        ),
                    ),
                )
                .subcommand(Command::new("next"))
                .subcommand(Command::new("unknown"))
                .get_matches_from(argv);
            Run::parse(&matches, scheduled)
        };
        assert!(parse(&["board", "unknown"], false).is_err());
        let local = parse(&["board", "coordinator", "hook"], false).unwrap();
        assert!(!local.allows("WorkspaceIssues"));
        let hook = parse(&["board", "coordinator", "hook", "--refresh"], false).unwrap();
        assert!(hook.allows("WorkspaceIssues"));
        assert_eq!(hook.class, RequestClass::Background);
        let manual = parse(&["board", "next"], false).unwrap();
        assert_eq!(manual.class, RequestClass::Operator);
        assert!(!manual.allows("ProjectUpdate"));
        assert!(!manual.allows("Unknown"));
        assert_eq!(
            parse(&["board", "next"], true).unwrap().class,
            RequestClass::Background
        );
    }
}

pub(crate) fn declared(matches: &ArgMatches, operation: &str) -> bool {
    Run::parse(matches, false).is_ok_and(|run| run.allows(operation))
}

pub(crate) fn declared_port(matches: &ArgMatches, port: Port) -> bool {
    Run::parse(matches, false).is_ok_and(|run| run.permits(port))
}
