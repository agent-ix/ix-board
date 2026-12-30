// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Live lane-to-ticket pull-request evidence for stale-PR actions (SWM-282).

use super::LanePr;
use crate::fleet::github::{OpenPullRequest, PullRequestReads};
use crate::fleet::pr_identity::{BlockIdentity, block_identity, contains_ticket};
use crate::{LinearGraphQlSource, PullRequestStatus, ReadService};
use ix_trace_rs::implements;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

trait PullRequestFacts {
    fn issues(&mut self, tickets: &[String]) -> Result<Vec<crate::Issue>, String>;
    /// Activity for every URL, read together; a URL absent from the answer is unavailable.
    fn activities(&self, urls: &[&str]) -> BTreeMap<String, Result<PullRequestActivity, String>>;
    /// Every open pull request of the program repositories, one scan per tick.
    fn scan_open_pull_requests(&self) -> Result<Vec<OpenPullRequest>, String> {
        Ok(Vec::new())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PullRequestActivity {
    last_activity_ms: i64,
    /// Merged and closed PRs are not open work and are never stale.
    open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrUnavailable {
    pub lane: Option<String>,
    pub ticket: Option<String>,
    pub pr: Option<String>,
    pub source_basis: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct PrRead {
    pub items: Vec<LanePr>,
    pub unavailable: Vec<PrUnavailable>,
    pub available_from_ms: Option<i64>,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct WorkEventsPage {
    available_from_ms: i64,
    has_more: bool,
    next_cursor: Option<String>,
    truncated: bool,
    events: Vec<WorkEvent>,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct WorkEvent {
    #[serde(default)]
    at_ms: i64,
    binding: WorkEventBinding,
    change: WorkEventChange,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct WorkEventBinding {
    address: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct WorkEventChange {
    agent: Option<WorkEventAgent>,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct WorkEventAgent {
    #[serde(default)]
    agent_id: Option<String>,
    #[serde(default)]
    name: String,
    ticket: String,
    #[serde(default)]
    status: String,
}

struct LivePullRequestFacts<'a> {
    repositories: Vec<String>,
    reads: &'a PullRequestReads,
    /// The scan this tick made, kept for the open-PR record.
    scanned: std::cell::RefCell<Option<Vec<OpenPullRequest>>>,
}

impl PullRequestFacts for LivePullRequestFacts<'_> {
    #[implements("FR-041-AC-25")]
    fn issues(&mut self, tickets: &[String]) -> Result<Vec<crate::Issue>, String> {
        let source = LinearGraphQlSource::from_env().map_err(|error| error.to_string())?;
        let mut service = ReadService::open_default(source).map_err(|error| error.to_string())?;
        let batch = service.issues(tickets).map_err(|error| error.to_string())?;
        // Keep found issues when one requested ticket is missing. The caller compares each
        // requested ticket with returned issue identifiers and retains per-ticket gaps.
        Ok(batch.issues)
    }

    #[implements("FR-041-AC-25")]
    fn activities(&self, urls: &[&str]) -> BTreeMap<String, Result<PullRequestActivity, String>> {
        self.reads
            .read(urls)
            .into_iter()
            .map(|(url, snapshot)| {
                let activity = snapshot.and_then(|snapshot| {
                    // A merged or closed PR is not open work: its activity time is not needed,
                    // so a failed activity read must not become a source gap.
                    if !snapshot.is_open() {
                        return Ok(PullRequestActivity {
                            last_activity_ms: 0,
                            open: false,
                        });
                    }
                    snapshot
                        .last_activity_ms()
                        .map(|last_activity_ms| PullRequestActivity {
                            last_activity_ms,
                            open: true,
                        })
                });
                (url, activity)
            })
            .collect()
    }

    #[implements("FR-041-AC-25")]
    fn scan_open_pull_requests(&self) -> Result<Vec<OpenPullRequest>, String> {
        if self.repositories.is_empty() {
            return Err("github_repository_scope_unconfigured".to_owned());
        }
        let scan = self.reads.open_pull_requests(&self.repositories)?;
        *self.scanned.borrow_mut() = Some(scan.clone());
        Ok(scan)
    }
}

#[implements("FR-041-AC-25")]
fn ticket_key(id: &str) -> String {
    id.rsplit('/')
        .next()
        .unwrap_or(id)
        .trim()
        .to_ascii_uppercase()
}

#[implements("FR-041-AC-25")]
fn ledger_assignments(path: &Path) -> Result<Vec<(String, String)>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let connection = rusqlite::Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("open fleet ledger read-only: {error}"))?;
    let mut statement = connection
        .prepare("SELECT lane,ticket FROM assignment_history WHERE replaced_at IS NULL")
        .map_err(|error| format!("read fleet assignment history: {error}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })
        .map_err(|error| format!("read fleet assignment history: {error}"))?;
    let mut output = Vec::new();
    for row in rows {
        let (lane, tickets) =
            row.map_err(|error| format!("decode fleet assignment history: {error}"))?;
        for ticket in tickets
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|ticket| !ticket.is_empty())
        {
            output.push((lane.to_lowercase(), ticket_key(ticket)));
        }
    }
    Ok(output)
}

#[implements("FR-041-AC-25")]
fn agent_msg_events_page(
    executable: &Path,
    limit: usize,
    cursor: Option<&str>,
    timeout: Duration,
) -> Result<WorkEventsPage, String> {
    let mut command = std::process::Command::new(executable);
    command.args(["work", "events", "--limit", &limit.to_string()]);
    if let Some(cursor) = cursor {
        command.args(["--after", cursor]);
    }
    let output = crate::agents::run_command(&mut command, None, timeout)
        .map_err(|error| format!("run agent-msg work events: {error}"))?;
    serde_json::from_str(&output).map_err(|error| format!("decode agent-msg work events: {error}"))
}

#[implements("FR-041-AC-25")]
fn read_work_events(
    freshness_ms: i64,
    timeout: Duration,
) -> Result<(Vec<(String, String)>, i64), String> {
    let deadline = std::time::Instant::now() + timeout;
    let executable = std::env::var_os("IX_BOARD_AGENT_MSG")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("agent-msg"));
    collect_work_events(freshness_ms, |limit, cursor| {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            return Err("agent-msg work events source timeout".into());
        }
        agent_msg_events_page(&executable, limit, cursor, remaining)
    })
}

#[implements("FR-041-AC-25")]
fn collect_work_events(
    freshness_ms: i64,
    mut read_page: impl FnMut(usize, Option<&str>) -> Result<WorkEventsPage, String>,
) -> Result<(Vec<(String, String)>, i64), String> {
    const PAGE_SIZE: usize = 200;
    const MAX_PAGES: usize = 100;
    let mut cursor = None;
    let mut first_available = None;
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "system clock predates Unix epoch".to_owned())?
        .as_millis() as i64;
    let mut latest = BTreeMap::<(String, String), (i64, String, String)>::new();
    for _ in 0..MAX_PAGES {
        let page = read_page(PAGE_SIZE, cursor.as_deref())?;
        match first_available {
            Some(available) if available != page.available_from_ms => {
                return Err(
                    "agent-msg work events coverage boundary changed during pagination".to_owned(),
                );
            }
            None => first_available = Some(page.available_from_ms),
            _ => {}
        }
        for event in page.events {
            if let Some(agent) = event.change.agent {
                let lane = event.binding.address.trim().to_lowercase();
                let identity = agent
                    .agent_id
                    .filter(|id| !id.trim().is_empty())
                    .unwrap_or_else(|| {
                        if agent.name.trim().is_empty() {
                            agent.ticket.clone()
                        } else {
                            agent.name.clone()
                        }
                    });
                if !lane.is_empty()
                    && !agent.ticket.trim().is_empty()
                    && !identity.trim().is_empty()
                {
                    let key = (lane, identity);
                    let candidate = (
                        event.at_ms,
                        ticket_key(&agent.ticket),
                        agent.status.to_lowercase(),
                    );
                    if latest
                        .get(&key)
                        .is_none_or(|current| candidate.0 >= current.0)
                    {
                        latest.insert(key, candidate);
                    }
                }
            }
        }
        if page.truncated {
            return Err("agent-msg work events reports truncated coverage".to_owned());
        }
        if !page.has_more {
            let mapping = latest
                .into_iter()
                .filter_map(|((lane, _), (at_ms, ticket, status))| {
                    (status == "running"
                        && at_ms <= now_ms
                        && now_ms.saturating_sub(at_ms) <= freshness_ms)
                        .then_some((lane, ticket))
                })
                .collect();
            return first_available
                .map(|boundary| (mapping, boundary))
                .ok_or_else(|| "agent-msg work events returned no page".to_owned());
        }
        cursor = page.next_cursor;
        if cursor.is_none() {
            return Err("agent-msg work events has_more without next_cursor".to_owned());
        }
    }
    Err(format!("agent-msg work events exceeded {MAX_PAGES} pages"))
}

/// The open PRs of each lane. A lane holding a Block owns the PRs whose title or branch names
/// that Block; a PR with a Block identity (or a title/branch mismatch) is never attributed
/// through a ticket, so the ticket routes apply only to PRs without one.
#[implements("FR-041-AC-25", "FR-069-AC-4")]
fn read_lane_prs(
    assignments: &BTreeMap<String, Vec<String>>,
    block_lanes: &BTreeMap<String, Vec<String>>,
    facts: &mut dyn PullRequestFacts,
) -> Result<PrRead, String> {
    let mut ticket_lanes = assignments.clone();
    for lanes in ticket_lanes.values_mut() {
        lanes.sort();
        lanes.dedup();
    }
    let all_tickets = ticket_lanes.keys().cloned().collect::<Vec<_>>();
    let tickets = all_tickets.iter().take(500).cloned().collect::<Vec<_>>();
    let mut initial_unavailable = all_tickets
        .iter()
        .skip(500)
        .map(|ticket| PrUnavailable {
            lane: ticket_lanes
                .get(ticket)
                .and_then(|lanes| lanes.first())
                .cloned(),
            ticket: Some(ticket.clone()),
            pr: None,
            source_basis: "linear_issue_and_pr_links".to_owned(),
            reason: "ticket omitted because live PR reader reached its 500-ticket bound".to_owned(),
        })
        .collect::<Vec<_>>();
    if tickets.is_empty() {
        return Ok(PrRead {
            items: Vec::new(),
            unavailable: vec![PrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis:
                    "relay_assignment_lists+fleet_ledger_assignment_history+agent_msg_work_events"
                        .to_owned(),
                reason: "no ticket-to-lane mapping available".to_owned(),
            }],
            available_from_ms: None,
        });
    }
    let mut issues = Vec::new();
    let mut unavailable = std::mem::take(&mut initial_unavailable);
    for chunk in tickets.chunks(50) {
        match facts.issues(chunk) {
            Ok(mut batch) => issues.append(&mut batch),
            Err(error) => {
                for ticket in chunk {
                    unavailable.push(PrUnavailable {
                        lane: ticket_lanes
                            .get(ticket)
                            .and_then(|lanes| lanes.first())
                            .cloned(),
                        ticket: Some(ticket.clone()),
                        pr: None,
                        source_basis: "linear_issue_and_pr_links".to_owned(),
                        reason: format!("Linear read failed: {error}"),
                    });
                }
            }
        }
    }
    let returned = issues
        .iter()
        .map(|issue| ticket_key(&issue.identifier))
        .collect::<std::collections::BTreeSet<_>>();
    for ticket in &tickets {
        if !returned.contains(ticket) {
            unavailable.push(PrUnavailable {
                lane: ticket_lanes
                    .get(ticket)
                    .and_then(|lanes| lanes.first())
                    .cloned(),
                ticket: Some(ticket.clone()),
                pr: None,
                source_basis: "linear_issue_and_pr_links".to_owned(),
                reason: "Linear returned no ticket".to_owned(),
            });
        }
    }
    let mut result = PrRead {
        items: Vec::new(),
        unavailable,
        available_from_ms: None,
    };
    let mut linked = Vec::new();
    for issue in &issues {
        if !issue.attachments_complete {
            result.unavailable.push(PrUnavailable {
                lane: ticket_lanes
                    .get(&ticket_key(&issue.identifier))
                    .and_then(|lanes| lanes.first())
                    .cloned(),
                ticket: Some(issue.identifier.clone()),
                pr: None,
                source_basis: "linear_issue_and_pr_links".to_owned(),
                reason: "Linear attachments incomplete".to_owned(),
            });
            continue;
        }
        let Some(lanes) = ticket_lanes.get(&ticket_key(&issue.identifier)) else {
            result.unavailable.push(PrUnavailable {
                lane: None,
                ticket: Some(issue.identifier.clone()),
                pr: None,
                source_basis: "linear_issue_and_pr_links".to_owned(),
                reason: "Linear returned an issue without a lane mapping".to_owned(),
            });
            continue;
        };
        for pull_request in issue.pull_requests.iter().filter(|pr| {
            matches!(
                pr.status,
                PullRequestStatus::Open | PullRequestStatus::Draft
            )
        }) {
            linked.push((issue.identifier.as_str(), lanes, pull_request.url.as_str()));
        }
    }
    let scanned = facts.scan_open_pull_requests();
    let mut block_prs = Vec::<(&Vec<String>, String)>::new();
    let mut with_identity = std::collections::BTreeSet::<String>::new();
    let searched = scanned.map(|pull_requests| {
        let mut matches = std::collections::BTreeSet::<(String, String)>::new();
        for pull_request in pull_requests {
            match block_identity(&pull_request.title, &pull_request.head_ref_name) {
                BlockIdentity::None => {
                    for ticket in &tickets {
                        if contains_ticket(&pull_request.title, ticket)
                            || contains_ticket(&pull_request.head_ref_name, ticket)
                        {
                            matches.insert((ticket_key(ticket), pull_request.url.clone()));
                        }
                    }
                }
                BlockIdentity::Block { slug, .. } => {
                    if let Some(lanes) = block_lanes.get(slug.as_str()) {
                        block_prs.push((lanes, pull_request.url.clone()));
                    }
                    with_identity.insert(pull_request.url);
                }
                BlockIdentity::Mismatch { .. } => {
                    with_identity.insert(pull_request.url);
                }
            }
        }
        matches.into_iter().collect::<Vec<_>>()
    });
    linked.retain(|(_, _, url)| !with_identity.contains(*url));
    // Every PR this tick needs, attached or found by the scan, is read in one batched pass.
    let mut urls = linked.iter().map(|(_, _, url)| *url).collect::<Vec<_>>();
    urls.extend(block_prs.iter().map(|(_, url)| url.as_str()));
    if let Ok(pull_requests) = &searched {
        urls.extend(
            pull_requests
                .iter()
                .filter(|(ticket, _)| ticket_lanes.contains_key(&ticket_key(ticket)))
                .map(|(_, pr)| pr.as_str()),
        );
    }
    urls.sort_unstable();
    urls.dedup();
    let activities = facts.activities(&urls);
    let activity = |url: &str| {
        activities
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err("GitHub batched read omitted the pull request".to_owned()))
    };
    for (lanes, url) in &block_prs {
        match activity(url) {
            Ok(activity) if !activity.open => {}
            Ok(activity) => {
                for lane in *lanes {
                    result.items.push(LanePr {
                        lane: lane.clone(),
                        pr: url.clone(),
                        last_activity_ms: activity.last_activity_ms,
                    });
                }
            }
            Err(error) => {
                for lane in *lanes {
                    result.unavailable.push(PrUnavailable {
                        lane: Some(lane.clone()),
                        ticket: None,
                        pr: Some(url.clone()),
                        source_basis: "github_block_title_branch_scan".to_owned(),
                        reason: error.clone(),
                    });
                }
            }
        }
    }
    for (ticket, lanes, url) in linked {
        let activity = match activity(url) {
            Ok(activity) => activity,
            Err(error) => {
                for lane in lanes {
                    result.unavailable.push(PrUnavailable {
                        lane: Some(lane.clone()),
                        ticket: Some(ticket.to_owned()),
                        pr: Some(url.to_owned()),
                        source_basis: "github_pull_request_head_and_reviews".to_owned(),
                        reason: error.clone(),
                    });
                }
                continue;
            }
        };
        if !activity.open {
            continue;
        }
        // A Linear attachment is the authoritative ticket-to-PR edge. Title and branch
        // text are not required to repeat the ticket identifier.
        for lane in lanes {
            result.items.push(LanePr {
                lane: lane.clone(),
                pr: url.to_owned(),
                last_activity_ms: activity.last_activity_ms,
            });
        }
    }
    match searched {
        Ok(pull_requests) => {
            for (ticket, pr) in pull_requests {
                let key = ticket_key(&ticket);
                let Some(lanes) = ticket_lanes.get(&key) else {
                    continue;
                };
                match activity(&pr) {
                    Ok(activity) if !activity.open => {}
                    Ok(activity) => {
                        for lane in lanes {
                            if !result
                                .items
                                .iter()
                                .any(|item| item.lane.eq_ignore_ascii_case(lane) && item.pr == pr)
                            {
                                result.items.push(LanePr {
                                    lane: lane.clone(),
                                    pr: pr.clone(),
                                    last_activity_ms: activity.last_activity_ms,
                                });
                            }
                        }
                    }
                    Err(error) => {
                        for lane in lanes {
                            result.unavailable.push(PrUnavailable {
                                lane: Some(lane.clone()),
                                ticket: Some(ticket.clone()),
                                pr: Some(pr.clone()),
                                source_basis: "github_title_branch_ticket_search".to_owned(),
                                reason: error.clone(),
                            });
                        }
                    }
                }
            }
        }
        Err(error) if error == "github_repository_scope_unconfigured" => {
            result.unavailable.push(PrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis: "github_repository_title_branch_scan".to_owned(),
                reason: error,
            });
        }
        Err(error) => {
            for ticket in &tickets {
                for lane in ticket_lanes.get(ticket).into_iter().flatten() {
                    result.unavailable.push(PrUnavailable {
                        lane: Some(lane.clone()),
                        ticket: Some(ticket.clone()),
                        pr: None,
                        source_basis: "github_repository_title_branch_scan".to_owned(),
                        reason: error.clone(),
                    });
                }
            }
        }
    }
    Ok(result)
}

/// The live lane PR read. With a selected program it also stores the tick's open-PR scan as the
/// program's open-PR record.
#[implements("FR-041-AC-25", "FR-038-AC-35", "FR-069-AC-5")]
pub(super) fn read_live(
    timeout: Duration,
    config: &crate::fleet::FleetConfig,
    current_lanes: &[(String, String)],
    reads: &PullRequestReads,
) -> Result<PrRead, String> {
    let mut source_unavailable = Vec::new();
    let mut block_lanes = BTreeMap::<String, Vec<String>>::new();
    let assignments = match read_current_assignments(timeout) {
        Ok(read) => owned_lists(config, read, &mut block_lanes, &mut source_unavailable),
        Err(error) => {
            source_unavailable.push(PrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis: "relay_assignment_lists".to_owned(),
                reason: error,
            });
            BTreeMap::new()
        }
    };
    let mut assignment_map = BTreeMap::<String, Vec<String>>::new();
    // Only roster lanes own PRs here; a retired lane's leftover scope or history is ignored.
    for (lane, tickets) in assignments
        .into_iter()
        .filter(|(lane, _)| config.on_roster(lane))
    {
        for ticket in tickets {
            assignment_map
                .entry(ticket_key(&ticket))
                .or_default()
                .push(lane.clone());
        }
    }
    match crate::fleet::ledger::resolve_path(config) {
        Ok(path) => match ledger_assignments(&path) {
            Ok(history) => {
                for (lane, ticket) in history
                    .into_iter()
                    .filter(|(lane, _)| config.on_roster(lane))
                {
                    assignment_map.entry(ticket).or_default().push(lane);
                }
            }
            Err(error) => source_unavailable.push(PrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis: "fleet_ledger_assignment_history".to_owned(),
                reason: error,
            }),
        },
        Err(error) => source_unavailable.push(PrUnavailable {
            lane: None,
            ticket: None,
            pr: None,
            source_basis: "fleet_ledger_assignment_history".to_owned(),
            reason: error.to_string(),
        }),
    }
    let mut available_from_ms = None;
    let current_lanes = current_lanes
        .iter()
        .map(|(_, lane)| lane.to_lowercase())
        .collect::<std::collections::BTreeSet<_>>();
    match read_work_events(
        i64::try_from(config.saturation_window.as_millis()).unwrap_or(i64::MAX),
        timeout,
    ) {
        Ok((events, available_from)) => {
            available_from_ms = Some(available_from);
            for (lane, ticket) in events {
                if current_lanes.contains(&lane.to_lowercase()) && config.on_roster(&lane) {
                    assignment_map.entry(ticket).or_default().push(lane);
                }
            }
        }
        Err(error) => source_unavailable.push(PrUnavailable {
            lane: None,
            ticket: None,
            pr: None,
            source_basis: "agent_msg_work_events".to_owned(),
            reason: error,
        }),
    }
    let mut facts = LivePullRequestFacts {
        repositories: config.github_repositories.clone(),
        reads,
        scanned: std::cell::RefCell::new(None),
    };
    let mut read = read_lane_prs(&assignment_map, &block_lanes, &mut facts)?;
    if let (Some(program), Some(prs)) = (&config.program, facts.scanned.into_inner()) {
        let record = crate::fleet::open_prs::OpenPrRecord {
            at_ms: crate::work_scope::now_ms(),
            repositories: config.github_repositories.clone(),
            complete: true,
            prs: prs.into_iter().map(Into::into).collect(),
        };
        let bound = crate::fleet::open_prs::record_bound(config);
        if let Err(error) = crate::fleet::open_prs::write(program, &record, bound) {
            read.unavailable.push(PrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis: "open_pr_record_write".to_owned(),
                reason: error,
            });
        }
    }
    read.unavailable.extend(source_unavailable);
    read.available_from_ms = available_from_ms;
    Ok(read)
}

/// The roster lanes' ticket lists and Block lanes from one scope read. A lane whose scope was
/// not read is named unavailable, so that its open pull request actions are kept.
#[implements("FR-041-AC-25", "FR-034-AC-54")]
fn owned_lists(
    config: &crate::fleet::FleetConfig,
    read: crate::fleet::lane_scope::ScopeRead,
    block_lanes: &mut BTreeMap<String, Vec<String>>,
    unavailable: &mut Vec<PrUnavailable>,
) -> BTreeMap<String, Vec<String>> {
    for (lane, reason) in read.unread {
        if config.on_roster(&lane) {
            unavailable.push(PrUnavailable {
                lane: Some(lane),
                ticket: None,
                pr: None,
                source_basis: "relay_assignment_lists".to_owned(),
                reason,
            });
        }
    }
    let mut lists = BTreeMap::new();
    for (lane, scope) in read
        .scopes
        .into_iter()
        .filter(|(lane, _)| config.on_roster(lane))
    {
        if let Some(slug) = scope
            .description
            .as_deref()
            .and_then(crate::block::BlockSlug::from_description)
        {
            block_lanes
                .entry(slug.as_str().to_owned())
                .or_default()
                .push(lane.clone());
        }
        lists.insert(lane, scope.tickets());
    }
    lists
}

#[implements("FR-041-AC-25")]
fn read_current_assignments(
    timeout: Duration,
) -> Result<crate::fleet::lane_scope::ScopeRead, String> {
    let mut relay = crate::fleet::lane_scope::connect(timeout)?;
    let store = crate::fleet::lane_scope::ScopeStore::configured()?;
    crate::fleet::lane_scope::read_isolated(&mut relay, &store, timeout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[trace("FR-041-AC-25")]
    fn ledger_assignments_reads_the_current_ledger_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ledger.sqlite3");
        drop(
            crate::fleet::ledger::Ledger::open(&path, &crate::fleet::FleetConfig::default())
                .unwrap(),
        );
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute(
                "INSERT INTO assignment_history(lane, ticket, assigned_at) VALUES ('Luna:QSL:A', 'qsl-1, QSL-2', 1)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO assignment_history(lane, ticket, assigned_at, replaced_at) VALUES ('luna:QSL:b', 'QSL-3', 1, 2)",
                [],
            )
            .unwrap();
        assert_eq!(
            ledger_assignments(&path).unwrap(),
            vec![
                ("luna:qsl:a".to_owned(), "QSL-1".to_owned()),
                ("luna:qsl:a".to_owned(), "QSL-2".to_owned()),
            ]
        );
    }
    use crate::Issue;
    use crate::{IssueId, ProjectId, TeamKey, WorkflowStateType};
    use ix_trace_rs::trace;

    struct Facts(Vec<Issue>);

    impl PullRequestFacts for Facts {
        fn issues(&mut self, _: &[String]) -> Result<Vec<Issue>, String> {
            Ok(self.0.clone())
        }
        fn activities(
            &self,
            urls: &[&str],
        ) -> BTreeMap<String, Result<PullRequestActivity, String>> {
            urls.iter()
                .map(|url| {
                    let activity = if url.ends_with("/999") {
                        Err("mock GitHub item unavailable".to_owned())
                    } else {
                        Ok(PullRequestActivity {
                            last_activity_ms: 12_345,
                            open: !url.ends_with("/998"),
                        })
                    };
                    ((*url).to_owned(), activity)
                })
                .collect()
        }
    }

    struct RepositoryScanUnavailable;

    impl PullRequestFacts for RepositoryScanUnavailable {
        fn issues(&mut self, _: &[String]) -> Result<Vec<Issue>, String> {
            Ok(Vec::new())
        }

        fn activities(
            &self,
            urls: &[&str],
        ) -> BTreeMap<String, Result<PullRequestActivity, String>> {
            assert!(urls.is_empty(), "there are no PRs without issue data");
            BTreeMap::new()
        }

        fn scan_open_pull_requests(&self) -> Result<Vec<OpenPullRequest>, String> {
            Err("GitHub pull request scan failed".to_owned())
        }
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn missing_lane_ticket_mapping_remains_unavailable() {
        let result =
            read_lane_prs(&BTreeMap::new(), &BTreeMap::new(), &mut Facts(Vec::new())).unwrap();
        assert!(result.items.is_empty());
        assert_eq!(result.unavailable.len(), 1);
        assert!(result.unavailable[0].lane.is_none());
        assert!(result.unavailable[0].pr.is_none());
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn repository_scope_failure_is_attached_to_each_mapped_lane() {
        let assignments =
            BTreeMap::from([("QSL-1".to_owned(), vec!["host-a:QSL:builder".to_owned()])]);
        let read = read_lane_prs(
            &assignments,
            &BTreeMap::new(),
            &mut RepositoryScanUnavailable,
        )
        .unwrap();
        assert!(read.unavailable.iter().any(|unavailable| {
            unavailable.lane.as_deref() == Some("host-a:QSL:builder")
                && unavailable.pr.is_none()
                && unavailable.source_basis == "github_repository_title_branch_scan"
        }));
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn production_repository_scan_reads_each_repository_once_per_page() {
        let first = serde_json::json!({"data": {
            "r0": {"pullRequests": {
                "pageInfo": {"hasNextPage": true, "endCursor": "cursor-1"},
                "nodes": [{
                    "url": "https://github.com/agent-ix/ix-board/pull/102",
                    "title": "feature without ticket in title",
                    "headRefName": "feature/SWM-252-capacity"
                }]
            }},
            "r1": {"pullRequests": {
                "pageInfo": {"hasNextPage": false, "endCursor": null},
                "nodes": [{
                    "url": "https://github.com/agent-ix/quire/pull/7",
                    "title": "SWM-253: title match",
                    "headRefName": "main-fix"
                }]
            }}
        }})
        .to_string();
        let second = serde_json::json!({"data": {"r0": {"pullRequests": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [{
                "url": "https://github.com/agent-ix/ix-board/pull/90",
                "title": "unrelated",
                "headRefName": "other"
            }]
        }}}})
        .to_string();
        let (address, server) = crate::fleet::github::fixture::serve(vec![first, second]);
        let reads = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        );
        let facts = LivePullRequestFacts {
            repositories: vec!["agent-ix/ix-board".to_owned(), "agent-ix/quire".to_owned()],
            reads: &reads,
            scanned: std::cell::RefCell::new(None),
        };
        let scanned = facts.scan_open_pull_requests().unwrap();
        assert_eq!(
            facts.scanned.borrow().as_ref(),
            Some(&scanned),
            "the scan is kept for the open-PR record"
        );
        let mut matches = Vec::new();
        for ticket in ["SWM-252", "SWM-253"] {
            for pr in &scanned {
                if contains_ticket(&pr.title, ticket) || contains_ticket(&pr.head_ref_name, ticket)
                {
                    matches.push((ticket.to_owned(), pr.url.clone()));
                }
            }
        }
        assert_eq!(
            matches,
            vec![
                (
                    "SWM-252".to_owned(),
                    "https://github.com/agent-ix/ix-board/pull/102".to_owned()
                ),
                (
                    "SWM-253".to_owned(),
                    "https://github.com/agent-ix/quire/pull/7".to_owned()
                ),
            ]
        );
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with("POST /graphql"));
        assert!(requests[0].contains("pullRequests(states: OPEN, first: 100)"));
        assert!(requests[0].contains("agent-ix") && requests[0].contains("quire"));
        assert!(requests[1].contains(r#"after: \"cursor-1\""#));
        assert!(!requests[1].contains("quire"));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("user-agent: ix-board")
        );
        assert!(requests[0].contains("authorization: Bearer test-token"));
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn assigned_lane_open_pr_becomes_live_stale_pr_evidence() {
        let mut issue = crate::Issue {
            id: IssueId("uuid".to_owned()),
            identifier: "SWM-252".to_owned(),
            title: "test".to_owned(),
            description: None,
            state: "Started".to_owned(),
            state_name: "In Progress".to_owned(),
            state_type: WorkflowStateType::Started,
            parent_id: None,
            team_key: TeamKey("SWM".to_owned()),
            assignee_id: None,
            assignee_name: None,
            project_id: Some(ProjectId("project".to_owned())),
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: vec!["https://github.com/agent-ix/ix-board/pull/102".to_owned()],
            attachments_complete: true,
            labels: Vec::new(),
            labels_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: vec![crate::PullRequestFact {
                url: "https://github.com/agent-ix/ix-board/pull/102".to_owned(),
                repo: "agent-ix/ix-board".to_owned(),
                number: 102,
                status: PullRequestStatus::Open,
                draft: false,
                created_at: None,
                merged_at: None,
                updated_at: None,
            }],
        };
        issue.pull_requests.push(crate::PullRequestFact {
            url: "https://github.com/agent-ix/ix-board/pull/999".to_owned(),
            repo: "agent-ix/ix-board".to_owned(),
            number: 999,
            status: PullRequestStatus::Open,
            draft: false,
            created_at: None,
            merged_at: None,
            updated_at: None,
        });
        let assignments = BTreeMap::from([
            (
                "SWM-252".to_owned(),
                vec!["host-a:workspace:build".to_owned()],
            ),
            (
                "SWM-999".to_owned(),
                vec!["host-c:workspace:build".to_owned()],
            ),
        ]);
        let prs = read_lane_prs(&assignments, &BTreeMap::new(), &mut Facts(vec![issue])).unwrap();
        assert_eq!(prs.items.len(), 1);
        assert_eq!(prs.items[0].lane, "host-a:workspace:build");
        assert_eq!(prs.items[0].last_activity_ms, 12_345);
        assert_eq!(prs.unavailable.len(), 2);
        assert!(
            prs.unavailable
                .iter()
                .any(|item| item.ticket.as_deref() == Some("SWM-999"))
        );
        assert!(prs.unavailable.iter().any(
            |item| item.pr.as_deref() == Some("https://github.com/agent-ix/ix-board/pull/999")
        ));
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn merged_or_closed_attached_pull_request_is_never_stale_pr_evidence() {
        let issue = open_issue(
            "SWM-253",
            &[
                "https://github.com/agent-ix/ix-board/pull/102",
                "https://github.com/agent-ix/ix-board/pull/998",
            ],
        );
        let assignments = BTreeMap::from([(
            "SWM-253".to_owned(),
            vec!["host-a:workspace:build".to_owned()],
        )]);
        let prs = read_lane_prs(&assignments, &BTreeMap::new(), &mut Facts(vec![issue])).unwrap();
        assert_eq!(
            prs.items
                .iter()
                .map(|item| item.pr.as_str())
                .collect::<Vec<_>>(),
            vec!["https://github.com/agent-ix/ix-board/pull/102"]
        );
        assert!(prs.unavailable.is_empty());
    }

    struct LinearFixture<'a> {
        issues: Vec<Issue>,
        live: LivePullRequestFacts<'a>,
    }

    impl PullRequestFacts for LinearFixture<'_> {
        fn issues(&mut self, _: &[String]) -> Result<Vec<Issue>, String> {
            Ok(self.issues.clone())
        }
        fn activities(
            &self,
            urls: &[&str],
        ) -> BTreeMap<String, Result<PullRequestActivity, String>> {
            self.live.activities(urls)
        }
        fn scan_open_pull_requests(&self) -> Result<Vec<OpenPullRequest>, String> {
            self.live.scan_open_pull_requests()
        }
    }

    fn open_issue(identifier: &str, urls: &[&str]) -> Issue {
        Issue {
            id: IssueId(identifier.to_owned()),
            identifier: identifier.to_owned(),
            title: "test".to_owned(),
            description: None,
            state: "Started".to_owned(),
            state_name: "In Progress".to_owned(),
            state_type: WorkflowStateType::Started,
            parent_id: None,
            team_key: TeamKey("SWM".to_owned()),
            assignee_id: None,
            assignee_name: None,
            project_id: Some(ProjectId("project".to_owned())),
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: urls.iter().map(|url| (*url).to_owned()).collect(),
            attachments_complete: true,
            labels: Vec::new(),
            labels_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: urls
                .iter()
                .map(|url| crate::PullRequestFact {
                    url: (*url).to_owned(),
                    repo: "agent-ix/ix-board".to_owned(),
                    number: url
                        .rsplit('/')
                        .next()
                        .and_then(|number| number.parse().ok())
                        .unwrap_or_default(),
                    status: PullRequestStatus::Open,
                    draft: false,
                    created_at: None,
                    merged_at: None,
                    updated_at: None,
                })
                .collect(),
        }
    }

    fn pr_node(head: &str, committed: &str) -> serde_json::Value {
        serde_json::json!({
            "headRefOid": head,
            "state": "OPEN",
            "mergedAt": null,
            "commits": {"totalCount": 1, "nodes": [{"commit": {
                "oid": head, "authoredDate": committed, "committedDate": committed
            }}]},
            "reviews": {"totalCount": 0, "nodes": []}
        })
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn attached_and_scanned_pull_requests_share_one_batched_activity_query() {
        let scan = serde_json::json!({"data": {"r0": {"pullRequests": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [{
                "url": "https://github.com/agent-ix/ix-board/pull/103",
                "title": "unrelated title",
                "headRefName": "swm-253-branch"
            }]
        }}}})
        .to_string();
        let activity = serde_json::json!({"data": {"r0": {
            "p0": pr_node("aaa", "2026-11-25T10:00:00Z"),
            "p1": pr_node("bbb", "2026-11-25T11:00:00Z"),
            "p2": null
        }}})
        .to_string();
        let (address, server) = crate::fleet::github::fixture::serve(vec![scan, activity]);
        let reads = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        );
        let mut facts = LinearFixture {
            issues: vec![
                open_issue(
                    "SWM-252",
                    &[
                        "https://github.com/agent-ix/ix-board/pull/102",
                        "https://github.com/agent-ix/ix-board/pull/104",
                    ],
                ),
                open_issue("SWM-253", &[]),
            ],
            live: LivePullRequestFacts {
                repositories: vec!["agent-ix/ix-board".to_owned()],
                reads: &reads,
                scanned: std::cell::RefCell::new(None),
            },
        };
        let assignments = BTreeMap::from([
            ("SWM-252".to_owned(), vec!["host-a:qsl:build".to_owned()]),
            ("SWM-253".to_owned(), vec!["host-a:qsl:review".to_owned()]),
        ]);
        let read = read_lane_prs(&assignments, &BTreeMap::new(), &mut facts).unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2, "one scan query and one activity query");
        assert!(requests[1].contains("pullRequest(number: 102)"));
        assert!(requests[1].contains("pullRequest(number: 103)"));
        assert!(requests[1].contains("pullRequest(number: 104)"));
        assert_eq!(
            read.items,
            vec![
                LanePr {
                    lane: "host-a:qsl:build".to_owned(),
                    pr: "https://github.com/agent-ix/ix-board/pull/102".to_owned(),
                    last_activity_ms: chrono::DateTime::parse_from_rfc3339("2026-11-25T10:00:00Z")
                        .unwrap()
                        .timestamp_millis(),
                },
                LanePr {
                    lane: "host-a:qsl:review".to_owned(),
                    pr: "https://github.com/agent-ix/ix-board/pull/103".to_owned(),
                    last_activity_ms: chrono::DateTime::parse_from_rfc3339("2026-11-25T11:00:00Z")
                        .unwrap()
                        .timestamp_millis(),
                },
            ]
        );
        assert_eq!(read.unavailable.len(), 1);
        assert_eq!(
            read.unavailable[0].pr.as_deref(),
            Some("https://github.com/agent-ix/ix-board/pull/104")
        );
        assert_eq!(
            read.unavailable[0].source_basis,
            "github_pull_request_head_and_reviews"
        );
        assert_eq!(
            read.unavailable[0].reason,
            "GitHub GraphQL response omitted the pull request"
        );
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn merged_pull_request_with_unreadable_activity_is_not_a_source_gap() {
        let scan = serde_json::json!({"data": {"r0": {"pullRequests": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": []
        }}}})
        .to_string();
        let mut merged = pr_node("ccc", "2026-11-25T10:00:00Z");
        merged["state"] = "MERGED".into();
        // More reviews than the query reads: the activity time of an open PR is unavailable.
        merged["reviews"] = serde_json::json!({"totalCount": 30, "nodes": []});
        let activity = serde_json::json!({"data": {"r0": {"p0": merged}}}).to_string();
        let (address, server) = crate::fleet::github::fixture::serve(vec![scan, activity]);
        let reads = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        );
        let mut facts = LinearFixture {
            issues: vec![open_issue(
                "SWM-254",
                &["https://github.com/agent-ix/ix-board/pull/105"],
            )],
            live: LivePullRequestFacts {
                repositories: vec!["agent-ix/ix-board".to_owned()],
                reads: &reads,
                scanned: std::cell::RefCell::new(None),
            },
        };
        let assignments =
            BTreeMap::from([("SWM-254".to_owned(), vec!["host-a:qsl:build".to_owned()])]);
        let read = read_lane_prs(&assignments, &BTreeMap::new(), &mut facts).unwrap();
        server.join().unwrap();
        assert!(read.items.is_empty());
        assert!(read.unavailable.is_empty(), "{:?}", read.unavailable);
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn work_event_reader_pages_lane_ticket_mapping_and_preserves_coverage_boundary() {
        let mut cursors = Vec::new();
        let pages = [
            serde_json::json!({
                "available_from_ms": 1700000000000_i64,
                "has_more": true,
                "next_cursor": "cursor-1",
                "truncated": false,
                "events": [{
                    "at_ms": 1700000001000_i64,
                    "binding": {"machine":"host-a", "pane":"p1", "session":"session-1", "address":"host-a:QSL:arch"},
                    "change": {"kind":"agent", "agent":{"ticket":"QSL-2128", "role":"coder", "status":"running", "reported_at_ms":1700000001000_i64}}
                }]
            }),
            serde_json::json!({
                "available_from_ms": 1700000000000_i64,
                "has_more": false,
                "next_cursor": null,
                "truncated": false,
                "events": [{
                    "at_ms": 1700000002000_i64,
                    "binding": {"machine":"host-c", "pane":"p2", "session":"session-2", "address":"host-c:QSL:review"},
                    "change": {"kind":"agent", "agent":{"ticket":"SWM-281", "role":"reviewer", "status":"running", "reported_at_ms":1700000002000_i64}}
                }]
            }),
        ];
        let mut index = 0;
        let (mapping, boundary) = collect_work_events(i64::MAX, |limit, cursor| {
            assert_eq!(limit, 200);
            cursors.push(cursor.map(str::to_owned));
            let page = pages[index].clone();
            index += 1;
            serde_json::from_value(page).map_err(|error| error.to_string())
        })
        .unwrap();
        assert_eq!(boundary, 1700000000000);
        assert_eq!(
            mapping,
            vec![
                ("host-a:qsl:arch".to_owned(), "QSL-2128".to_owned()),
                ("host-c:qsl:review".to_owned(), "SWM-281".to_owned()),
            ]
        );
        assert_eq!(cursors, vec![None, Some("cursor-1".to_owned())]);
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn work_event_lookback_keeps_mapping_inside_the_saturation_window() {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let page_for = |at_ms| {
            serde_json::json!({
                "available_from_ms": at_ms - 1,
                "has_more": false,
                "next_cursor": null,
                "truncated": false,
                "events": [{
                    "at_ms": at_ms,
                    "binding": {"address":"host-a:QSL:arch"},
                    "change": {"agent": {
                        "ticket":"QSL-2128", "name":"coder", "status":"running"
                    }}
                }]
            })
        };
        let within_window = now_ms - 10 * 60 * 1000;
        let (recent, _) = collect_work_events(24 * 60 * 60 * 1000, |_, _| {
            serde_json::from_value(page_for(within_window)).map_err(|error| error.to_string())
        })
        .unwrap();
        assert_eq!(recent.len(), 1);

        let outside_window = now_ms - 25 * 60 * 60 * 1000;
        let (old, _) = collect_work_events(24 * 60 * 60 * 1000, |_, _| {
            serde_json::from_value(page_for(outside_window)).map_err(|error| error.to_string())
        })
        .unwrap();
        assert!(old.is_empty());
    }

    struct ScanFacts(Vec<Issue>, Vec<OpenPullRequest>);

    impl PullRequestFacts for ScanFacts {
        fn issues(&mut self, _: &[String]) -> Result<Vec<Issue>, String> {
            Ok(self.0.clone())
        }
        fn activities(
            &self,
            urls: &[&str],
        ) -> BTreeMap<String, Result<PullRequestActivity, String>> {
            urls.iter()
                .map(|url| {
                    let activity = PullRequestActivity {
                        last_activity_ms: 7,
                        open: true,
                    };
                    ((*url).to_owned(), Ok(activity))
                })
                .collect()
        }
        fn scan_open_pull_requests(&self) -> Result<Vec<OpenPullRequest>, String> {
            Ok(self.1.clone())
        }
    }

    #[trace("FR-069-AC-4")]
    #[test]
    fn a_block_pr_belongs_to_the_block_lane_and_never_to_a_ticket_lane() {
        let pr = |n: u32, title: &str, branch: &str| OpenPullRequest {
            url: format!("https://github.com/example-org/example/pull/{n}"),
            title: title.to_owned(),
            head_ref_name: branch.to_owned(),
        };
        let scan = vec![
            pr(1, "[block/x] finish PROG-1", "block/x"),
            pr(2, "PROG-1 follow-up", "prog-1-follow-up"),
            pr(3, "[block/x] PROG-1 again", "block/y"),
        ];
        let assignments =
            BTreeMap::from([("PROG-1".to_owned(), vec!["host-a:p:ticket".to_owned()])]);
        let block_lanes = BTreeMap::from([("x".to_owned(), vec!["host-a:p:block".to_owned()])]);
        let mut facts = ScanFacts(vec![open_issue("PROG-1", &[])], scan);
        let read = read_lane_prs(&assignments, &block_lanes, &mut facts).unwrap();
        let mut owned = read
            .items
            .iter()
            .map(|item| (item.lane.as_str(), item.pr.rsplit('/').next().unwrap()))
            .collect::<Vec<_>>();
        owned.sort_unstable();
        assert_eq!(owned, [("host-a:p:block", "1"), ("host-a:p:ticket", "2")]);
    }

    #[test]
    #[trace("FR-041-AC-25", "FR-034-AC-54")]
    fn a_lane_with_an_unread_scope_is_named_unavailable_for_its_pull_requests() {
        let read = crate::fleet::lane_scope::ScopeRead {
            scopes: BTreeMap::from([("h:w:1".to_owned(), Default::default())]),
            unread: BTreeMap::from([("h:w:3".to_owned(), "did not decode".to_owned())]),
        };
        let mut unavailable = Vec::new();
        let lists = owned_lists(
            &crate::fleet::FleetConfig::default(),
            read,
            &mut BTreeMap::new(),
            &mut unavailable,
        );
        assert_eq!(lists.keys().collect::<Vec<_>>(), ["h:w:1"]);
        let named: Vec<_> = unavailable
            .iter()
            .map(|u| (u.lane.as_deref(), u.source_basis.as_str()))
            .collect();
        assert_eq!(named, [(Some("h:w:3"), "relay_assignment_lists")]);
    }
}
