// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A bounded, disposable GitHub projection. Hooks and fleet displays only
//! read it. The scheduled reconciliation and explicit checks fill misses.
use super::*;
use crate::PullRequestFact;
use ix_trace_rs::implements;
use std::collections::BTreeMap;

const TTL_MS: i64 = 60_000;
const MAX_PULLS: usize = 32;

pub(super) type Pulls = BTreeMap<String, Pull>;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Pull {
    pub(super) at: i64,
    pub(super) head: String,
    pub(super) state: String,
    pub(super) draft: bool,
    pub(super) review: Option<String>,
    pub(super) checks: Option<String>,
    pub(super) mergeable: String,
}

impl Pull {
    #[implements("FR-057-AC-6")]
    pub(super) fn fresh(&self, now: i64) -> bool {
        fresh_ms(now, self.at, TTL_MS - 1)
            && self.head.len() == 40
            && self.head.bytes().all(|c| c.is_ascii_hexdigit())
    }
}

#[implements("FR-057-AC-6")]
fn registered<'a>(program: &'a ProgramScope, pr: &PullRequestFact) -> Option<&'a str> {
    program
        .repos
        .iter()
        .find(|r| {
            pr.number > 0 && format!("https://github.com/{}/pull/{}", r.name, pr.number) == pr.url
        })
        .map(|r| r.name.as_str())
}

#[implements("FR-057-AC-6")]
pub(super) fn parse_node(node: &Value, url: &str, now: i64) -> Option<Pull> {
    if node["url"] != url {
        return None;
    }
    let head = node["headRefOid"].as_str()?;
    let commit = &node["commits"]["nodes"][0]["commit"];
    if commit["oid"] != head {
        return None;
    }
    let pull = Pull {
        at: now,
        head: head.into(),
        state: node["state"].as_str()?.into(),
        draft: node["isDraft"].as_bool()?,
        review: node["reviewDecision"].as_str().map(str::to_owned),
        checks: commit["statusCheckRollup"]["state"]
            .as_str()
            .map(str::to_owned),
        mergeable: node["mergeable"].as_str()?.into(),
    };
    pull.fresh(now).then_some(pull)
}

#[implements("FR-057-AC-6")]
fn fetch_missing(missing: &[(&str, &PullRequestFact)], now: i64) -> Pulls {
    use std::fmt::Write;
    let mut query = String::from("query {");
    for (index, (repo, pr)) in missing.iter().enumerate() {
        // Only validated program repository paths and numeric PRs enter GraphQL.
        let Some((owner, name)) = repo.split_once('/') else {
            return Pulls::new();
        };
        let _ = write!(
            query,
            r#"p{index}:repository(owner:"{owner}",name:"{name}"){{pullRequest(number:{}){{url state headRefOid isDraft reviewDecision mergeable commits(last:1){{nodes{{commit{{oid statusCheckRollup{{state}}}}}}}}}}}} "#,
            pr.number
        );
    }
    query.push('}');
    let mut command = std::process::Command::new("gh");
    command.args([
        "api",
        "--hostname",
        "github.com",
        "graphql",
        "-f",
        &format!("query={query}"),
    ]);
    let Some(result) = crate::agents::run_with_output_limit(
        &mut command,
        None,
        Duration::from_secs(3),
        256 * 1024,
    )
    .ok()
    .and_then(|s| serde_json::from_str::<Value>(&s).ok()) else {
        return Pulls::new();
    };
    if !result["errors"].is_null() {
        return Pulls::new();
    }
    missing
        .iter()
        .enumerate()
        .filter_map(|(i, (_, pr))| {
            let node = &result["data"][format!("p{i}")]["pullRequest"];
            Some((pr.url.clone(), parse_node(node, &pr.url, now)?))
        })
        .collect()
}

#[implements("FR-057-AC-6")]
fn cache() -> Option<(String, redis::Connection)> {
    let settings = relay_core::config::load_core(Default::default()).ok()?;
    let timeout = Duration::from_millis(300);
    let conn = redis::Client::open(settings.url.value.as_str())
        .ok()?
        .get_connection_with_timeout(timeout)
        .ok()?;
    conn.set_read_timeout(Some(timeout)).ok()?;
    conn.set_write_timeout(Some(timeout)).ok()?;
    Some((format!("{}board:lead:pr:v1:", settings.prefix.value), conn))
}

#[implements("FR-057-AC-6")]
pub(super) fn relevant(issue: &crate::Issue, assigned: i64, now: i64) -> bool {
    if issue.state_type == WorkflowStateType::Started {
        return true;
    }
    // Historical completed tickets remain in scope for accounting. A fresh
    // cache read of an old merge must not manufacture a cleanup obligation.
    issue.state_type == WorkflowStateType::Completed
        && issue.pull_requests.iter().any(|pr| {
            pr.status == crate::PullRequestStatus::Merged
                && pr
                    .merged_at
                    .as_deref()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .is_some_and(|time| {
                        time.timestamp_millis() >= assigned
                            && (0..=REPORT_AGE_MS)
                                .contains(&now.saturating_sub(time.timestamp_millis()))
                    })
        })
}

#[implements("FR-057-AC-6", "FR-057-AC-13", "FR-062-AC-3")]
pub(super) fn read(
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    refresh: bool,
    native: Option<&native::Evidence>,
) -> Pulls {
    let facts = Pulls::new();
    let Some(scope) = &work.scope else {
        return facts;
    };
    if work.paused.is_some()
        || !fresh_ms(now, work.observed_at_ms, 10_000)
        || !(0..=crate::CACHE_TTL_SECONDS)
            .contains(&(now / 1000).saturating_sub(snapshot.fetched_at))
    {
        return facts;
    }
    let Some(entry) = program
        .lanes
        .iter()
        .find(|l| l.address.eq_ignore_ascii_case(&work.binding.address))
    else {
        return facts;
    };
    let Some(program_scope) = &program.scope else {
        return facts;
    };
    let members = program_scope.members(snapshot);
    let mut pulls = Vec::new();
    for item in &scope.refs {
        if item.kind != ScopeRefKind::Ticket || !members.contains(&item.id.to_ascii_uppercase()) {
            return facts;
        }
        if let Some(binding) = &entry.binding
            && binding.request.as_ref().is_none_or(|r| {
                r.scope_set_at_ms != scope.set_at_ms || !r.ticket.eq_ignore_ascii_case(&item.id)
            })
        {
            continue;
        }
        let Some(issue) = snapshot
            .issues
            .iter()
            .find(|i| i.identifier.eq_ignore_ascii_case(&item.id))
        else {
            return facts;
        };
        let since = native.map_or(scope.set_at_ms, |n| {
            n.epochs.since(&item.id, scope.set_at_ms)
        });
        if !issue.attachments_complete || (entry.binding.is_none() && !relevant(issue, since, now))
        {
            continue;
        }
        for pr in &issue.pull_requests {
            if let Some(repo) = registered(program, pr)
                && entry.binding.as_ref().is_none_or(|b| {
                    b.domain.eq_ignore_ascii_case(repo)
                        && b.request.as_ref().and_then(|r| r.pr) == Some(pr.number)
                })
                && pulls.len() < MAX_PULLS
            {
                pulls.push((repo, pr));
            }
        }
    }
    batch(pulls, now, refresh)
}

#[implements("FR-057-AC-6", "FR-062-AC-3")]
pub(super) fn batch(pulls: Vec<(&str, &PullRequestFact)>, now: i64, refresh: bool) -> Pulls {
    let mut facts = Pulls::new();
    if pulls.is_empty() {
        return facts;
    }
    let Some((prefix, mut conn)) = cache() else {
        return facts;
    };
    let keys: Vec<_> = pulls
        .iter()
        .map(|(_, pr)| format!("{prefix}{}", pr.url))
        .collect();
    let Ok(records) = redis::cmd("MGET")
        .arg(&keys)
        .query::<Vec<Option<String>>>(&mut conn)
    else {
        return facts;
    };
    let mut missing = Vec::new();
    for ((repo, pr), record) in pulls.into_iter().zip(records) {
        if let Some(pull) = record
            .and_then(|s| serde_json::from_str::<Pull>(&s).ok())
            .filter(|p| p.fresh(now))
        {
            facts.insert(pr.url.clone(), pull);
        } else if refresh {
            missing.push((repo, pr));
        }
    }
    if !missing.is_empty() {
        let updates = fetch_missing(&missing, now);
        let mut writes = redis::pipe();
        for (url, pull) in &updates {
            writes
                .cmd("SET")
                .arg(format!("{prefix}{url}"))
                .arg(json!(pull).to_string())
                .arg("PX")
                .arg(TTL_MS)
                .arg("NX")
                .ignore();
        }
        if !updates.is_empty() && writes.query::<()>(&mut conn).is_ok() {
            facts.extend(updates)
        }
    }
    facts
}
