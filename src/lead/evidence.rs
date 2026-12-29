// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A bounded, disposable GitHub projection. The tick, `coordinator check`, the non-Stop
//! `lead check` and its train read prefetch it; hooks, status, `lead list` and signal
//! annotation only read it.
use super::*;
use crate::PullRequestFact;
use ix_trace_rs::implements;
use std::collections::BTreeMap;

/// A record younger than this is fresh enough to decide on, and is never fetched again.
const TTL_MS: i64 = 60_000;
/// PRs per GitHub request: a page size, not a bound on lanes or PRs.
const MAX_PULLS: usize = 32;

/// Which records a read accepts: decisions need one younger than 60 s; displays accept any
/// record within its lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// The lead decision rule: younger than 60 s.
    Decision,
    /// A display: any record within this lifetime.
    Display(Duration),
}

impl Freshness {
    fn accept_ms(self) -> i64 {
        match self {
            Self::Decision => TTL_MS,
            Self::Display(bound) => i64::try_from(bound.as_millis())
                .unwrap_or(i64::MAX)
                .max(TTL_MS),
        }
    }
}

fn decision_ms() -> i64 {
    TTL_MS
}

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
    /// The age this read accepts; set by the read, never stored.
    #[serde(skip, default = "decision_ms")]
    accept_ms: i64,
}

impl Pull {
    #[implements("FR-057-AC-6")]
    pub(super) fn fresh(&self, now: i64) -> bool {
        fresh_ms(now, self.at, self.accept_ms - 1)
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
        accept_ms: TTL_MS,
    };
    pull.fresh(now).then_some(pull)
}

#[implements("FR-057-AC-6")]
fn fetch_missing(missing: &[(&str, &PullRequestFact)], now: i64, timeout: Duration) -> Pulls {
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
    let Some(result) =
        crate::agents::run_with_output_limit(&mut command, None, timeout, 256 * 1024)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
    else {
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

/// The PRs one lane's decision depends on.
#[implements("FR-057-AC-6", "FR-057-AC-13")]
pub(super) fn candidates<'a>(
    program: &'a ProgramScope,
    work: &Snapshot,
    snapshot: &'a WorkspaceSnapshot,
    now: i64,
    native: Option<&native::Evidence>,
) -> Vec<(&'a str, &'a PullRequestFact)> {
    let facts = Vec::new();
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
            {
                pulls.push((repo, pr));
            }
        }
    }
    pulls
}

/// The PRs any roster lane's decision can depend on: every registered PR of a started member
/// ticket or of a member ticket merged within the report window, and each bound lane's
/// requested PR. A superset of every lane's [`candidates`], read without any lane scope.
#[implements("FR-059-AC-6")]
pub(crate) fn program_candidates<'a>(
    program: &'a ProgramScope,
    snapshot: &'a WorkspaceSnapshot,
    now: i64,
) -> Vec<(&'a str, &'a PullRequestFact)> {
    let Some(scope) = &program.scope else {
        return Vec::new();
    };
    let members = scope.members(snapshot);
    let requested: BTreeSet<(String, u64)> = program
        .lanes
        .iter()
        .filter_map(|lane| {
            let binding = lane.binding.as_ref()?;
            let pr = binding.request.as_ref()?.pr?;
            Some((binding.domain.to_ascii_lowercase(), pr))
        })
        .collect();
    let mut pulls: Vec<(&str, &PullRequestFact)> = Vec::new();
    for issue in &snapshot.issues {
        if !issue.attachments_complete {
            continue;
        }
        let member = members.contains(&issue.identifier.to_ascii_uppercase());
        for pr in &issue.pull_requests {
            let Some(repo) = registered(program, pr) else {
                continue;
            };
            let wanted = (member && relevant(issue, 0, now))
                || requested.contains(&(repo.to_ascii_lowercase(), pr.number));
            if wanted && !pulls.iter().any(|(_, known)| known.url == pr.url) {
                pulls.push((repo, pr));
            }
        }
    }
    pulls
}

/// The lifetime of a written head record: twice the tick interval, so one missed tick
/// leaves displays their records.
#[implements("FR-059-AC-6")]
pub(crate) fn record_bound() -> Duration {
    let config = crate::settings_value()
        .ok()
        .and_then(|value| crate::fleet::FleetConfig::from_toml(value.as_ref(), None).ok())
        .unwrap_or_default();
    crate::fleet::open_prs::record_bound(&config)
}

/// What a prefetch did: PRs fetched and stored, and PRs left without a fresh record because
/// their chunk failed or the deadline passed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Prefetch {
    pub(crate) fetched: usize,
    pub(crate) missed: usize,
}

/// Fetch PRs with missing or stale records within the shared deadline. Fetch active links before
/// historical links in separate requests so an unreadable historical repository cannot hide a live head.
#[implements("FR-057-AC-15", "FR-059-AC-6", "FR-062-AC-3")]
pub(crate) fn prefetch(
    pulls: &[(&str, &PullRequestFact)],
    now: i64,
    bound: Duration,
    deadline: std::time::Instant,
) -> Prefetch {
    if pulls.is_empty() {
        return Prefetch::default();
    }
    let Some((prefix, mut conn)) = cache() else {
        return Prefetch {
            fetched: 0,
            missed: pulls.len(),
        };
    };
    let held = batch_with(&prefix, &mut conn, pulls.to_vec(), now, Freshness::Decision);
    let stale = pulls
        .iter()
        .filter(|(_, pr)| !held.contains_key(&pr.url))
        .copied();
    let bound_ms = u64::try_from(bound.as_millis()).unwrap_or(u64::MAX).max(1);
    prefetch_stale(stale, deadline, |chunk, timeout| {
        let updates = fetch_missing(chunk, now, timeout);
        let mut writes = redis::pipe();
        for (url, pull) in &updates {
            writes
                .cmd("SET")
                .arg(format!("{prefix}{url}"))
                .arg(json!(pull).to_string())
                .arg("PX")
                .arg(bound_ms)
                .ignore();
        }
        if !updates.is_empty() && writes.query::<()>(&mut conn).is_ok() {
            updates.len()
        } else {
            0
        }
    })
}

#[implements("FR-057-AC-15", "FR-059-AC-6", "FR-062-AC-3")]
fn prefetch_stale<'a>(
    stale: impl IntoIterator<Item = (&'a str, &'a PullRequestFact)>,
    deadline: std::time::Instant,
    mut fetch_and_store: impl FnMut(&[(&str, &PullRequestFact)], Duration) -> usize,
) -> Prefetch {
    let (active, history): (Vec<_>, Vec<_>) = stale.into_iter().partition(|(_, pr)| {
        !matches!(
            pr.status,
            crate::PullRequestStatus::Closed | crate::PullRequestStatus::Merged
        )
    });
    let mut outcome = Prefetch::default();
    for chunk in active.chunks(MAX_PULLS).chain(history.chunks(MAX_PULLS)) {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            outcome.missed += chunk.len();
            continue;
        }
        let fetched = fetch_and_store(chunk, left.min(Duration::from_secs(3)));
        outcome.fetched += fetched;
        outcome.missed += chunk.len() - fetched;
    }
    outcome
}

/// Prefetches every PR a roster lane's decision can depend on, for the tick and
/// `coordinator check`, before they decide.
#[implements("FR-059-AC-6")]
pub fn prefetch_program(
    program: &ProgramScope,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    deadline: std::time::Instant,
) {
    let pulls = program_candidates(program, snapshot, now);
    prefetch(&pulls, now, record_bound(), deadline);
}

/// A stored head record, when `freshness` accepts its age at `now`.
#[implements("FR-059-AC-3")]
pub(super) fn accepted(stored: &str, now: i64, freshness: Freshness) -> Option<Pull> {
    let mut pull = serde_json::from_str::<Pull>(stored).ok()?;
    pull.accept_ms = freshness.accept_ms();
    pull.fresh(now).then_some(pull)
}

/// The stored head records of `pulls` that `freshness` accepts. Never fetches.
#[implements("FR-057-AC-6", "FR-062-AC-3", "FR-059-AC-3")]
pub(super) fn batch(pulls: Vec<(&str, &PullRequestFact)>, now: i64, freshness: Freshness) -> Pulls {
    if pulls.is_empty() {
        return Pulls::new();
    }
    let Some((prefix, mut conn)) = cache() else {
        return Pulls::new();
    };
    batch_with(&prefix, &mut conn, pulls, now, freshness)
}

fn batch_with(
    prefix: &str,
    conn: &mut redis::Connection,
    pulls: Vec<(&str, &PullRequestFact)>,
    now: i64,
    freshness: Freshness,
) -> Pulls {
    let mut facts = Pulls::new();
    let keys: Vec<_> = pulls
        .iter()
        .map(|(_, pr)| format!("{prefix}{}", pr.url))
        .collect();
    let Ok(records) = redis::cmd("MGET")
        .arg(&keys)
        .query::<Vec<Option<String>>>(conn)
    else {
        return facts;
    };
    for ((_, pr), record) in pulls.into_iter().zip(records) {
        if let Some(pull) = record.and_then(|s| accepted(&s, now, freshness)) {
            facts.insert(pr.url.clone(), pull);
        }
    }
    facts
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-15", "FR-059-AC-6")]
    fn historical_prefetch_failure_does_not_hide_the_live_head() {
        let (_, _, mut snapshot, _) = crate::lead::tests::pr_fixture(5707);
        let active = snapshot.issues[1].pull_requests.pop().unwrap();
        let historical = PullRequestFact {
            url: "https://github.com/agent-ix/history/pull/5706".into(),
            repo: "history".into(),
            number: 5706,
            status: crate::PullRequestStatus::Merged,
            ..active.clone()
        };
        let mut batches = Vec::new();
        let result = prefetch_stale(
            [
                ("agent-ix/history", &historical),
                ("agent-ix/example", &active),
            ],
            std::time::Instant::now() + Duration::from_secs(60),
            |chunk, _| {
                batches.push(chunk.iter().map(|(_, pr)| pr.number).collect::<Vec<_>>());
                if chunk.iter().any(|(repo, _)| *repo == "agent-ix/history") {
                    return 0;
                }
                chunk.len()
            },
        );
        assert_eq!(batches, [vec![5707], vec![5706]]);
        assert_eq!((result.fetched, result.missed), (1, 1));
    }
}
