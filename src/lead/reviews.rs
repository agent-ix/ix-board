// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Linear verdicts and integrator queues. Only check and recovery read comments.
//! No comment body, finding text or test command enters a reminder or the cache.
use super::{ProgramScope, Snapshot, duty::Task, evidence, fresh_ms, native};
use crate::{
    Deadline, Issue, LinearGraphQlSource, PullRequestFact, PullRequestStatus, SystemClock,
    WorkflowStateType, WorkspaceSnapshot,
    program_review::{DutyBinding, DutyRole, LaneRef},
};
use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

const QUERY: &str = r#"query LeadRecords($ids:[ID!]!, $since:DateTimeOrDuration!) {
  comments(first:100,orderBy:createdAt,filter:{
    issue:{id:{in:$ids}},createdAt:{gte:$since},
    or:[{body:{startsWith:"<!-- reviewer "}}, {body:{startsWith:"<!-- reviewer-dispositions "}},
        {body:{startsWith:"READY "}}, {body:{startsWith:"LANDED "}},
        {body:{startsWith:"RETURNED "}}, {body:{startsWith:"WITHDRAW"}},
        {body:{startsWith:"DROP"}}]}) {
    nodes { id createdAt issue { id identifier } body }
    pageInfo { hasNextPage }
  }
}"#;

#[derive(Deserialize)]
struct Data {
    comments: Page,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    nodes: Vec<Comment>,
    page_info: Info,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    has_next_page: bool,
}
#[derive(Deserialize)]
struct Ticket {
    id: String,
    identifier: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Comment {
    id: String,
    created_at: String,
    issue: Ticket,
    body: String,
}

#[derive(Default)]
pub(super) struct Records {
    // An explicit empty queue is different from the absence of a queue binding.
    duties: BTreeMap<String, Result<Vec<Task>, &'static str>>,
}

#[implements("FR-064-AC-2")]
fn queue(entry: &LaneRef) -> Option<&DutyBinding> {
    let binding = entry.binding.as_ref()?;
    let request = binding.request.as_ref()?;
    (binding.role == DutyRole::Integrator && request.id == "train-queue" && request.pr.is_none())
        .then_some(binding)
}

impl Records {
    #[implements("FR-064-AC-3")]
    pub(super) fn task(
        &self,
        issue: &Issue,
        entry: &LaneRef,
    ) -> Option<Result<Vec<Task>, &'static str>> {
        let id = issue.identifier.to_ascii_uppercase();
        match self.duties.get(&id) {
            Some(result) => Some(result.clone()),
            None if queue(entry).is_some() => Some(Err("train queue requires a fresh check")),
            None => None,
        }
    }
}

#[implements("FR-064-AC-1")]
fn verdict(
    body: &str,
    repo: &str,
    pr: &PullRequestFact,
    sha: &str,
) -> Option<(&'static str, String)> {
    let mut lines = body.lines();
    let marker = lines.next()?;
    let (kind, fields) = crate::retro::metrics::marker_fields(marker)?;
    if fields.len()
        != marker
            .split_whitespace()
            .filter(|s| s.contains('='))
            .count()
        || *fields.get("repo")? != repo
        || *fields.get("head")? != sha
    {
        return None;
    }
    let artifact = *fields.get("id")?;
    artifact.strip_prefix("SR-")?.parse::<u64>().ok()?;
    let title = lines
        .find(|l| !l.trim().is_empty())?
        .trim()
        .trim_matches('*');
    let parts: Vec<_> = title.split('·').map(str::trim).collect();
    let failed = parts.contains(&"FAIL");
    if failed == parts.contains(&"PASS")
        || !parts
            .iter()
            .any(|p| p.split_whitespace().next() == Some(artifact))
    {
        return None;
    }
    let number = format!("#{}", pr.number);
    if let Some(key) = fields.get("pr") {
        if **key != format!("{}{number}", pr.repo) && **key != format!("{repo}{number}") {
            return None;
        }
    } else if kind != "reviewer-dispositions" || !parts.contains(&number.as_str()) {
        return None;
    }
    if parts.iter().any(|p| p.starts_with('#') && *p != number) {
        return None;
    }
    if kind == "reviewer-dispositions" {
        fields.get("round")?.parse::<u64>().ok()?;
        if fields.get("mergeable") != Some(&if failed { "no" } else { "yes" }) {
            return None;
        }
    }
    Some((
        if failed {
            "RESOLVE_FINDINGS"
        } else {
            "CHECK_REVIEW"
        },
        artifact.into(),
    ))
}

#[implements("FR-064-AC-1")]
fn review(
    issue: &Issue,
    comments: &[(i64, &str)],
    pulls: &evidence::Pulls,
    now: i64,
) -> Option<bool> {
    let [pr] = issue.pull_requests.as_slice() else {
        return None;
    };
    let current = pulls.get(&pr.url)?;
    let repo = pr
        .url
        .strip_prefix("https://github.com/")?
        .strip_suffix(&format!("/pull/{}", pr.number))?;
    if !current.fresh(now)
        || current.draft != pr.draft
        || !matches!(
            (current.state.as_str(), pr.status),
            ("OPEN", PullRequestStatus::Open | PullRequestStatus::Draft)
                | ("MERGED", PullRequestStatus::Merged)
        )
        || repo.split_once('/')?.1 != pr.repo
    {
        return None;
    }
    let mut latest = BTreeMap::new();
    for (at, body) in comments {
        if let Some((action, artifact)) = verdict(body, repo, pr, &current.head)
            && latest
                .insert(artifact, (*at, action))
                .is_some_and(|(prev, a)| prev == *at && a != action)
        {
            return None;
        }
    }
    if latest.is_empty() {
        return None;
    }
    let failed = latest.values().any(|(_, a)| *a == "RESOLVE_FINDINGS");
    (failed || clean_review_compatible(current)).then_some(failed)
}

#[implements("FR-057-AC-18", "FR-064-AC-1")]
fn clean_review_compatible(pull: &evidence::Pull) -> bool {
    pull.review.as_deref() != Some("CHANGES_REQUESTED")
        && !matches!(pull.checks.as_deref(), Some("FAILURE" | "ERROR"))
}

#[implements("FR-064-AC-2")]
fn pr_number(s: &str) -> Option<u64> {
    s.trim_end_matches([',', ';', ':', '.'])
        .strip_prefix('#')?
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
}

/// Consume the first line only. A return closes an earlier READY even if it
/// mentions the old head. A later repost of the same head starts a new epoch.
#[implements("FR-064-AC-2")]
fn queue_rows(comments: &[(i64, &str)]) -> Vec<(u64, String, i64)> {
    let mut rows = BTreeMap::new();
    let mut closed = BTreeMap::new();
    for (at, body) in comments {
        let mut words = body
            .lines()
            .next()
            .unwrap_or_default()
            .split_ascii_whitespace();
        match words.next() {
            Some("READY") => {
                let Some(number) = words.next().and_then(pr_number) else {
                    continue;
                };
                let Some(head) = words.next() else { continue };
                if head.len() != 40
                    || !head.bytes().all(|b| b.is_ascii_hexdigit())
                    || !matches!(words.next(), Some("risk=normal" | "risk=high"))
                    || !words.any(|w| w.strip_prefix("tests=").is_some_and(|s| !s.is_empty()))
                    || closed.get(&number).is_some_and(|t| t >= at)
                {
                    continue;
                }
                let row = rows.entry(number).or_insert((*at, head.to_owned()));
                if row.1 != head {
                    *row = (*at, head.to_owned());
                }
            }
            Some("RETURNED" | "LANDED" | "WITHDRAW" | "WITHDRAWN" | "DROP" | "DROPPED") => {
                for n in words.filter_map(pr_number) {
                    rows.remove(&n);
                    closed.insert(n, *at);
                }
            }
            _ => {}
        }
    }
    let mut ordered: Vec<_> = rows.into_iter().map(|(n, (t, h))| (n, h, t)).collect();
    ordered.sort_by_key(|(n, _, t)| (*t, *n));
    ordered
}

#[derive(serde::Serialize, Deserialize)]
enum Signal {
    Review {
        since: i64,
        url: String,
        head: String,
        failed: bool,
    },
    Train(Vec<(u64, String, i64)>),
}

#[derive(serde::Serialize, Deserialize)]
pub(super) struct Observation {
    at: i64,
    session: String,
    binding: serde_json::Value,
    entries: BTreeMap<String, Signal>,
    links: Vec<PullRequestFact>,
}

#[implements("FR-064-AC-4")]
fn key(prefix: &str, program: &str, lane: &str, scope: i64) -> String {
    format!(
        "{prefix}board:lead:records:v1:{program}:{}:{scope}",
        lane.to_ascii_lowercase()
    )
}

#[implements("FR-064-AC-4")]
fn cached(program: &str, lane: &str, scope: i64, now: i64) -> Option<Observation> {
    cached_with(program, lane, scope, now, load_cached)
}

pub(super) fn load_cached(key: &str) -> Option<String> {
    let (prefix, mut conn) = super::sources::journal::connect()?;
    redis::Commands::get(&mut conn, format!("{prefix}{key}")).ok()
}

#[implements("FR-064-AC-4")]
fn cached_with(
    program: &str,
    lane: &str,
    scope: i64,
    now: i64,
    load: impl FnOnce(&str) -> Option<String>,
) -> Option<Observation> {
    let data = load(&key("", program, lane, scope))?;
    let observation: Observation = serde_json::from_str(&data).ok()?;
    fresh_ms(now, observation.at, 59_999).then_some(observation)
}

impl Observation {
    #[implements("FR-057-AC-18", "FR-064-AC-4")]
    pub(super) fn verifies_stop(
        &self,
        ticket: &str,
        pr: &PullRequestFact,
        pull: &evidence::Pull,
        epoch: i64,
        now: i64,
        require_clean: bool,
    ) -> bool {
        matches!(self.entries.get(ticket), Some(Signal::Review { since, url, head, failed })
            if *since == epoch && *url == pr.url && *head == pull.head
                && (!require_clean || !failed) && (*failed || clean_review_compatible(pull)))
            && fresh_ms(now, self.at, 59_999)
            && pull.fresh(now)
    }
}

#[implements("FR-057-AC-18", "FR-064-AC-4")]
pub(super) fn cached_for_stop(
    program: &ProgramScope,
    work: &Snapshot,
    now: i64,
    load: impl FnOnce(&str) -> Option<String>,
) -> Option<Observation> {
    let lane = &work.binding.address;
    let entry = program
        .lanes
        .iter()
        .find(|entry| entry.address.eq_ignore_ascii_case(lane))?;
    let scope = work.scope.as_ref()?;
    cached_with(&program.program, lane, scope.set_at_ms, now, load).filter(|observation| {
        observation.session == work.binding.session && observation.binding == json!(entry.binding)
    })
}

#[implements("FR-064-AC-4")]
pub(super) fn labels(
    program: &str,
    lane: &LaneRef,
    scope_ms: i64,
    now_ms: i64,
    session: Option<&str>,
    freshness: evidence::Freshness,
) -> BTreeMap<String, String> {
    let Some(c) = cached(program, &lane.address, scope_ms, now_ms)
        .filter(|c| Some(c.session.as_str()) == session && c.binding == json!(lane.binding))
    else {
        return BTreeMap::new();
    };
    let pulls = evidence::batch(
        c.links.iter().map(|p| (p.repo.as_str(), p)).collect(),
        now_ms,
        freshness,
    );
    c.entries
        .iter()
        .filter_map(|(id, signal)| {
            let label = match signal {
                Signal::Review {
                    url, head, failed, ..
                } if lane.binding.is_none() => {
                    let pr = c.links.iter().find(|p| p.url == *url)?;
                    review_label(pr, &pulls, head, *failed, now_ms)?
                }
                Signal::Train(rows) => {
                    let b = queue(lane)?;
                    let (_, label) =
                        ready_tasks(b.request.as_ref()?, &b.domain, rows, &pulls, now_ms).ok()?;
                    label
                }
                _ => return None,
            };
            Some((id.clone(), label))
        })
        .collect()
}

#[implements("FR-064-AC-1", "FR-064-AC-4")]
fn review_label(
    pr: &PullRequestFact,
    pulls: &evidence::Pulls,
    head: &str,
    failed: bool,
    now: i64,
) -> Option<String> {
    let p = pulls.get(&pr.url)?;
    (p.fresh(now)
        && p.state == "OPEN"
        && matches!(
            pr.status,
            PullRequestStatus::Open | PullRequestStatus::Draft
        )
        && p.head == head
        && p.draft == pr.draft
        && (failed || clean_review_compatible(p)))
    .then(|| {
        format!(
            "Review {} #{}",
            if failed { "failed" } else { "passed" },
            pr.number
        )
    })
}

#[implements("FR-064-AC-4")]
fn save(program: &str, lane: &str, scope: i64, observation: &Observation) {
    let Some((prefix, mut conn)) = super::sources::journal::connect() else {
        return;
    };
    let Ok(bytes) = serde_json::to_string(observation) else {
        return;
    };
    // A delayed check cannot overwrite a newer withdrawal or cleared verdict.
    let _: redis::RedisResult<i32> = redis::cmd("EVAL")
        .arg(
            r#"
            local old = redis.call('GET',KEYS[1])
            if old and cjson.decode(old).at > tonumber(ARGV[1]) then return 0 end
            redis.call('SET',KEYS[1],ARGV[2],'EX',60)
            return 1
        "#,
        )
        .arg(1)
        .arg(key(&prefix, program, lane, scope))
        .arg(observation.at)
        .arg(bytes)
        .query(&mut conn);
}

#[implements("FR-064-AC-1", "FR-064-AC-2", "FR-064-AC-3")]
fn fetch(
    source: &LinearGraphQlSource,
    targets: &[(&Issue, i64)],
    now: i64,
) -> Option<Vec<Comment>> {
    let since = targets.iter().map(|(_, at)| *at).min()?;
    let ids: Vec<_> = targets.iter().map(|(i, _)| &i.id.0).collect();
    let since = chrono::DateTime::from_timestamp_millis(since)?.to_rfc3339();
    let deadline = Deadline::start(&SystemClock, Duration::from_secs(3));
    let data: Data = source
        .request_within(Some(&deadline), QUERY, json!({"ids":ids,"since":since}))
        .ok()?;
    let mut seen = BTreeSet::new();
    if data.comments.page_info.has_next_page
        || data.comments.nodes.len() > 100
        || data.comments.nodes.iter().any(|c| {
            c.id.is_empty()
                || !seen.insert(&c.id)
                || !targets
                    .iter()
                    .any(|(i, _)| i.id.0 == c.issue.id && i.identifier == c.issue.identifier)
                || !chrono::DateTime::parse_from_rfc3339(&c.created_at)
                    .is_ok_and(|t| t.timestamp_millis() <= now)
        })
    {
        return None;
    }
    Some(data.comments.nodes)
}

#[implements("FR-064-AC-1", "FR-064-AC-2", "FR-064-AC-3", "FR-066-AC-9")]
fn signals(
    comments: &[Comment],
    targets: &[(&Issue, i64)],
    train: bool,
    pulls: &evidence::Pulls,
    now: i64,
) -> BTreeMap<String, Signal> {
    let mut entries = BTreeMap::new();
    for &(issue, since) in targets {
        let on_ticket: Vec<_> = comments
            .iter()
            .filter(|c| c.issue.id == issue.id.0)
            .collect();
        // A reviewer record that lost its SR id to an earlier one is ignored.
        let losers = crate::review::sr_id_losers(on_ticket.iter().filter_map(|c| {
            Some(crate::review::Carrier {
                ticket: "",
                at_ms: chrono::DateTime::parse_from_rfc3339(&c.created_at)
                    .ok()?
                    .timestamp_millis(),
                comment_id: &c.id,
                body: &c.body,
            })
        }));
        let mut lines: Vec<_> = on_ticket
            .iter()
            .filter(|c| !losers.contains_key(c.id.as_str()))
            .filter_map(|c| {
                let at = chrono::DateTime::parse_from_rfc3339(&c.created_at)
                    .ok()?
                    .timestamp_millis();
                (at >= since && at <= now).then_some((at, c.body.as_str()))
            })
            .collect();
        lines.sort_by_key(|(t, _)| *t);
        let signal = if train {
            Signal::Train(queue_rows(&lines))
        } else if let Some(failed) = review(issue, &lines, pulls, now) {
            let url = issue.pull_requests[0].url.clone();
            Signal::Review {
                since,
                head: pulls[&url].head.clone(),
                url,
                failed,
            }
        } else {
            continue;
        };
        entries.insert(issue.identifier.to_ascii_uppercase(), signal);
    }
    entries
}

#[implements("FR-064-AC-2", "FR-064-AC-3")]
fn train_tasks(
    binding: &DutyBinding,
    attached: &mut Vec<PullRequestFact>,
    rows: &[(u64, String, i64)],
    snapshot: &WorkspaceSnapshot,
    members: &BTreeSet<String>,
    now: i64,
    refresh: bool,
) -> Result<Vec<Task>, &'static str> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    if rows.len() > 32 {
        return Err("train queue exceeds evidence bound");
    }
    let requested = binding.request.as_ref().ok_or("missing train request")?;
    let repo = binding.domain.as_str();
    let links = train_links(repo, rows, snapshot, members);
    attached.extend(links.iter().map(|(_, pr)| (*pr).clone()));
    if refresh {
        evidence::prefetch(
            &links,
            now,
            evidence::record_bound(),
            std::time::Instant::now() + std::time::Duration::from_secs(3),
        );
    }
    let facts = evidence::batch(links, now, evidence::Freshness::Decision);
    ready_tasks(requested, repo, rows, &facts, now).map(|(tasks, _)| tasks)
}

#[implements("FR-064-AC-2", "FR-064-AC-3")]
fn train_links<'a>(
    repo: &'a str,
    rows: &[(u64, String, i64)],
    snapshot: &'a WorkspaceSnapshot,
    members: &BTreeSet<String>,
) -> Vec<(&'a str, &'a PullRequestFact)> {
    let issues = snapshot.issues.iter().map(|i| (&i.id, i)).collect();
    let mut links = Vec::new();
    for (n, _, _) in rows {
        let url = format!("https://github.com/{repo}/pull/{n}");
        let link = snapshot
            .issues
            .iter()
            .filter(|i| {
                i.attachments_complete
                    && i.state_type == WorkflowStateType::Started
                    && snapshot
                        .projects
                        .iter()
                        .any(|p| Some(&p.id) == i.project_id.as_ref() && p.status == "Started")
                    && members.contains(&i.identifier.to_ascii_uppercase())
                    && crate::unresolved_blockers(i, &issues).is_ok_and(|b| b.is_empty())
            })
            .flat_map(|i| &i.pull_requests)
            .find(|p| {
                p.url == url && p.number == *n && p.status == PullRequestStatus::Open && !p.draft
            });
        if let Some(pr) = link {
            links.push((repo, pr))
        }
    }
    links
}

#[implements("FR-064-AC-2", "FR-064-AC-3")]
fn ready_tasks(
    request: &crate::program_review::ServiceRequest,
    repo: &str,
    rows: &[(u64, String, i64)],
    facts: &evidence::Pulls,
    now: i64,
) -> Result<(Vec<Task>, String), &'static str> {
    let eligible: Vec<_> = rows
        .iter()
        .filter_map(|(number, sha, at)| {
            let url = format!("https://github.com/{repo}/pull/{number}");
            let pull = facts.get(&url)?;
            (pull.fresh(now)
                && pull.state == "OPEN"
                && !pull.draft
                && pull.head == *sha
                && pull.review.as_deref() != Some("CHANGES_REQUESTED")
                && !matches!(pull.checks.as_deref(), Some("FAILURE" | "ERROR")))
            .then_some((*number, format!("{url}@{sha}:{}:{at}", request.id)))
        })
        .collect();
    let Some((number, _)) = eligible.first() else {
        return Err("no READY head verified");
    };
    let label = format!("{} READY (#{number})", eligible.len());
    let tasks = eligible
        .into_iter()
        .map(|(_, subject)| Task {
            ticket: request.ticket.to_ascii_uppercase(),
            action: "RESUME_BATCH",
            subject,
        })
        .collect();
    Ok((tasks, label))
}

#[implements(
    "FR-057-AC-18",
    "FR-064-AC-1",
    "FR-064-AC-2",
    "FR-064-AC-3",
    "FR-064-AC-4"
)]
pub(super) fn read(
    source: Option<&LinearGraphQlSource>,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    native: Option<&native::Evidence>,
    pulls: &evidence::Pulls,
    now: i64,
) -> Records {
    let mut records = Records::default();
    let lane = &work.binding.address;
    let Some(entry) = program
        .lanes
        .iter()
        .find(|l| l.address.eq_ignore_ascii_case(lane))
    else {
        return records;
    };
    let Some(scope) = work.scope.as_ref() else {
        return records;
    };
    let Some(plan) = program.scope.as_ref() else {
        return records;
    };
    let members = plan.members(snapshot);
    let train = program.lifecycle.is_none().then(|| queue(entry)).flatten();
    let review_binding = entry
        .binding
        .as_ref()
        .filter(|b| matches!(b.role, DutyRole::CodeLead | DutyRole::Reviewer));
    if work.paused.is_some()
        || !fresh_ms(now, work.observed_at_ms, 10_000)
        || !(0..=crate::CACHE_TTL_SECONDS)
            .contains(&(now / 1000).saturating_sub(snapshot.fetched_at))
        || entry.binding.is_some() && train.is_none() && review_binding.is_none()
        || scope
            .refs
            .iter()
            .any(|r| !members.contains(&r.id.to_ascii_uppercase()))
    {
        return records;
    }
    let targets: Vec<_> = snapshot
        .issues
        .iter()
        .filter(|i| {
            (i.state_type == WorkflowStateType::Started
                || entry.binding.as_ref().is_none_or(|binding| binding.role == DutyRole::CodeLead)
                    && i.state_type == WorkflowStateType::Completed
                    && matches!(i.pull_requests.as_slice(), [pr] if pr.status == PullRequestStatus::Merged))
                && i.attachments_complete
                && scope
                    .refs
                    .iter()
                    .any(|r| r.id.eq_ignore_ascii_case(&i.identifier))
                && match train {
                    Some(b) => b.request.as_ref().is_some_and(|r| {
                        r.scope_set_at_ms == scope.set_at_ms
                            && r.ticket.eq_ignore_ascii_case(&i.identifier)
                    }),
                    None => matches!(i.pull_requests.as_slice(), [pr]
                        if pulls.contains_key(&pr.url)
                            && review_binding.is_none_or(|binding| {
                                binding.request.as_ref().is_some_and(|request| {
                                    request.scope_set_at_ms == scope.set_at_ms
                                        && request.ticket.eq_ignore_ascii_case(&i.identifier)
                                        && request.pr == Some(pr.number)
                                        && pr.url == format!("https://github.com/{}/pull/{}", binding.domain, pr.number)
                                })
                            })),
                }
        })
        .map(|i| {
            (
                i,
                native.map_or(scope.set_at_ms, |n| {
                    n.epochs.since(&i.identifier, scope.set_at_ms)
                }),
            )
        })
        .collect();
    if targets.is_empty() || targets.len() > 32 {
        return records;
    }
    let binding = json!(entry.binding);
    let mut observation = Observation {
        at: now,
        session: work.binding.session.clone(),
        binding,
        entries: BTreeMap::new(),
        links: Vec::new(),
    };
    if let Some(source) = source {
        if let Some(comments) = fetch(source, &targets, now) {
            observation.entries = signals(&comments, &targets, train.is_some(), pulls, now);
        }
    } else if let Some(c) = cached(&program.program, lane, scope.set_at_ms, now)
        && c.session == observation.session
        && c.binding == observation.binding
    {
        observation.entries = c.entries;
    }
    for (i, since) in targets {
        let id = i.identifier.to_ascii_uppercase();
        let candidate = match observation.entries.get(&id) {
            Some(Signal::Train(rows))
                if let Some(b) = train
                    && rows.iter().all(|(_, _, at)| *at >= since && *at <= now) =>
            {
                train_tasks(
                    b,
                    &mut observation.links,
                    rows,
                    snapshot,
                    &members,
                    now,
                    source.is_some(),
                )
            }
            Some(Signal::Review {
                url,
                head,
                failed,
                since: epoch,
            }) if entry.binding.is_none()
                && since == *epoch
                && i.pull_requests[0].url == *url
                && review_label(&i.pull_requests[0], pulls, head, *failed, now).is_some() =>
            {
                let action = if *failed {
                    "RESOLVE_FINDINGS"
                } else {
                    "CHECK_REVIEW"
                };
                observation.links.push(i.pull_requests[0].clone());
                Ok(vec![Task {
                    ticket: id.clone(),
                    action,
                    subject: format!("{url}@{head}"),
                }])
            }
            _ => continue,
        };
        records.duties.insert(id, candidate);
    }
    if source.is_some() {
        save(&program.program, lane, scope.set_at_ms, &observation)
    }
    records
}

#[cfg(test)]
mod tests;
