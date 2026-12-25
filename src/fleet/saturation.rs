// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Fleet supply, duty, and ready-buffer saturation (FR-041).

use crate::fleet::live::PromQuery;
use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// A source value with its availability and basis, retained in the JSON contract.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Evidence<T> {
    /// Value; absent when unavailable.
    pub value: Option<T>,
    /// Stable source name or metric.
    pub source: String,
    /// Why the source value cannot be used.
    pub reason: Option<String>,
    /// Covered fraction of the requested interval.
    pub coverage: Option<f64>,
}

impl<T> Evidence<T> {
    /// Available source value.
    pub fn available(value: T, source: impl Into<String>, coverage: f64) -> Self {
        Self {
            value: Some(value),
            source: source.into(),
            reason: None,
            coverage: Some(coverage),
        }
    }

    /// Unavailable source value; it never substitutes zero.
    pub fn unavailable(
        source: impl Into<String>,
        reason: impl Into<String>,
        coverage: Option<f64>,
    ) -> Self {
        Self {
            value: None,
            source: source.into(),
            reason: Some(reason.into()),
            coverage,
        }
    }
}

/// Source observations for one live host.
#[derive(Clone, Debug, PartialEq)]
pub struct HostInput {
    /// Host name.
    pub host: String,
    /// Interim sustainable build slots from explicit ix-board host config.
    pub sustainable_slots: Evidence<u32>,
    /// Optional operator-entered limit on lane demand.
    pub lane_capacity: Evidence<u32>,
    /// IX-build occupied slots, if the real producer is present.
    pub build_slots_busy: Evidence<u32>,
    /// IX-build configured slots, if the real producer is present.
    pub build_slots_configured: Evidence<u32>,
    /// Arithmetic mean of per-lane compiler duty for lanes with sufficient observations.
    pub duty: Evidence<f64>,
    /// Reachable active lane count on this host.
    pub active_lanes: u32,
    /// Reachable lanes with at least one unfinished assigned ticket.
    pub supplied_lanes: u32,
    /// Reachable lanes without an unfinished assigned ticket.
    pub unsupplied_lanes: u32,
    /// Whether the relay assignment lists were read completely.
    pub assignment_evidence_available: bool,
    /// Whether the host's registry lease is stale.
    pub stale_host: bool,
    /// Whether the window is valid and the engine classes no lane on this host WORKING or WAITING,
    /// so duty is unavailable by definition rather than by a source failure.
    pub no_engaged_lanes: bool,
}

/// Saturation values for one host.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HostSaturation {
    /// Host name.
    pub host: String,
    /// Sustainable slots and their source basis.
    pub sustainable_slots: Evidence<u32>,
    /// Lane capacity and its source basis.
    pub lane_capacity: Evidence<u32>,
    /// Broker's occupied build slots.
    pub build_slots_busy: Evidence<u32>,
    /// Broker's configured build slots.
    pub build_slots_configured: Evidence<u32>,
    /// Compiler duty over observed lane time.
    pub duty: Evidence<f64>,
    /// Number of lanes needed to occupy sustainable slots.
    pub lanes_needed: Evidence<u32>,
    /// Whether `lanes_needed` is unavailable only because no lane on the host is engaged; the
    /// idle lanes are routed as idle lanes, not reported as a source defect.
    pub no_engaged_lanes: bool,
    /// Whether `lanes_needed` is unavailable only because every engaged lane compiled nothing
    /// over the window (duty 0); the host builds nothing, so its missing demand is not a source
    /// defect either.
    pub zero_duty: bool,
    /// Active reachable lanes counted from the relay.
    pub active_lanes: u32,
    /// Reachable lanes with at least one unfinished assigned ticket.
    pub supplied_lanes: Option<u32>,
    /// Reachable lanes without an unfinished assigned ticket.
    pub unsupplied_lanes: Option<u32>,
    /// Finite share of the global ready buffer reserved for this host's unsupplied lanes.
    pub ready_share: Evidence<u32>,
    /// Distinct unfinished assignment tickets queued behind reachable lane heads.
    pub queued_behind_first: Evidence<u32>,
    /// Global ready tickets plus eligible lane-queue tails available for zero-lane discovery.
    pub bootstrap_ticket_pool: Evidence<u32>,
    /// Whether this host has a current registry lease.
    pub registry_current: bool,
    /// Target ready tickets for this host.
    pub target_ready: Evidence<u32>,
    /// Its ready share, or the bootstrap ticket pool when the host has no reachable lanes.
    pub ready_buffer: Evidence<u32>,
    /// Positive shortage for this host; unavailable inputs remain null.
    pub ready_buffer_deficit: Evidence<u32>,
}

/// Ready queue count and host lane share for one owning project.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectBuffer {
    /// Project identifier or exact name.
    pub project: String,
    /// Owning planner session address, when configured.
    pub planner: Option<String>,
    /// Ready, unassigned tickets.
    pub ready: u32,
    /// Reachable lanes attributed to this project.
    pub lanes: u32,
    /// Additional tickets this planner should supply.
    pub need: u32,
}

/// JSON contract for `ix-board fleet saturation --json`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SaturationReport {
    /// JSON schema version.
    pub schema_version: u32,
    /// Whether every value required for the deficit is available.
    pub complete: bool,
    /// Whether every value required for the deficit is available apart from the demand of hosts
    /// with no engaged lane, which is unavailable by definition rather than by a source gap.
    #[serde(skip)]
    pub complete_apart_from_idle_hosts: bool,
    /// Relay time in Unix milliseconds.
    pub observed_at_ms: i64,
    /// Requested trailing interval in seconds.
    pub window_secs: u64,
    /// Queue depth per lane.
    pub queue_depth: u32,
    /// Host-level supply and deficit values.
    pub hosts: Vec<HostSaturation>,
    /// Project-level ready counts and planner shares.
    pub projects: Vec<ProjectBuffer>,
    /// Total ready tickets.
    pub ready_buffer: Evidence<u32>,
    /// Total target buffer.
    pub target_ready: Evidence<u32>,
    /// Total shortage; null if required inputs are unavailable.
    pub ready_buffer_deficit: Evidence<u32>,
    /// The program's assignment mode; only `ready_queue` has a deficit.
    pub assignment: crate::program_review::AssignmentMode,
}

/// Input for deterministic saturation evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct SaturationInput {
    /// Observation time from relay.
    pub observed_at_ms: i64,
    /// Trailing-window length.
    pub window_secs: u64,
    /// Target tickets held per needed lane.
    pub queue_depth: u32,
    /// One source observation per reachable configured host.
    pub hosts: Vec<HostInput>,
    /// Ready, unassigned ticket counts, keyed by project.
    pub project_ready: Option<BTreeMap<String, u32>>,
    /// Distinct unfinished tickets queued after the head of reachable lane assignment lists.
    pub queued_behind_first: Option<u32>,
    /// Owning planner address by project.
    pub planners: BTreeMap<String, String>,
    /// Reachable lane count by owning project.
    pub project_lanes: BTreeMap<String, u32>,
}

fn value<T: Copy>(evidence: &Evidence<T>) -> Option<T> {
    evidence
        .coverage
        .filter(|coverage| *coverage >= 0.9)
        .and(evidence.value)
}

fn unavailable<T>(source: &str, reason: &str) -> Evidence<T> {
    Evidence::unavailable(source, reason, None)
}

fn query_sum(query: &dyn PromQuery, expression: &str) -> Result<Option<f64>, String> {
    let body = query.query(expression).map_err(|error| error.to_string())?;
    let response: Value = serde_json::from_str(&body).map_err(|error| error.to_string())?;
    if response["status"] != "success" {
        return Err("Prometheus query did not succeed".to_owned());
    }
    let results = response["data"]["result"]
        .as_array()
        .ok_or_else(|| "Prometheus response has no result vector".to_owned())?;
    let mut total = 0.0;
    for result in results {
        let value = result["value"][1]
            .as_str()
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(|| "Prometheus value is not finite numeric data".to_owned())?;
        total += value;
    }
    Ok((!results.is_empty()).then_some(total))
}

fn escape_label(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[implements("FR-041-AC-5")]
fn query_lane_values(
    query: &dyn PromQuery,
    expression: &str,
    host: &str,
) -> Result<BTreeMap<String, Option<f64>>, String> {
    let body = query.query(expression).map_err(|error| error.to_string())?;
    let response: Value = serde_json::from_str(&body).map_err(|error| error.to_string())?;
    if response["status"] != "success" {
        return Err("Prometheus duty query did not succeed".to_owned());
    }
    let rows = response["data"]["result"]
        .as_array()
        .filter(|rows| rows.len() <= 10_000)
        .ok_or("Prometheus duty vector missing or oversized")?;
    let mut values = BTreeMap::new();
    for row in rows {
        if row["metric"]["host"].as_str() != Some(host) {
            return Err("Prometheus duty host mismatch".to_owned());
        }
        let lane = row["metric"]["lane"].as_str().ok_or("duty lane absent")?;
        let value = row["value"][1]
            .as_str()
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0);
        if values.insert(lane.to_owned(), value).is_some() {
            values.insert(lane.to_owned(), None);
        }
    }
    Ok(values)
}

#[implements("FR-041-AC-2")]
fn fr001_ready_candidate(
    issue: &crate::Issue,
    project_started: bool,
    blockers_complete: bool,
    reachable_assignment: bool,
) -> bool {
    project_started
        && matches!(issue.state.as_str(), "Specced" | "Specify" | "Backlog")
        && !matches!(
            issue.state_type,
            crate::WorkflowStateType::Completed
                | crate::WorkflowStateType::Canceled
                | crate::WorkflowStateType::Duplicate
        )
        && issue.assignee_id.is_none()
        && blockers_complete
        && !reachable_assignment
}

/// The host's lanes the engine classes WORKING or WAITING, lower-cased.
#[implements("FR-041-AC-5")]
fn engaged_lanes(report: &crate::fleet::FleetReport, host: &str) -> Vec<String> {
    use crate::fleet::classify::ClassKind;
    report
        .rows
        .iter()
        .filter(|row| row.host.eq_ignore_ascii_case(host))
        .filter(|row| matches!(row.class, ClassKind::Working | ClassKind::Waiting))
        .map(|row| row.lane.to_lowercase())
        .collect()
}

/// Lanes that count as capacity: every row except DEAD, UNREACHABLE and PAUSED, lower-cased.
#[implements("FR-041-AC-8", "FR-034-AC-45")]
fn capacity_lanes(report: &crate::fleet::FleetReport) -> BTreeSet<String> {
    use crate::fleet::classify::ClassKind;

    report
        .rows
        .iter()
        .filter(|row| {
            !matches!(
                row.class,
                ClassKind::Dead | ClassKind::Unreachable | ClassKind::Paused
            )
        })
        .map(|row| row.lane.to_lowercase())
        .collect()
}

#[implements("FR-041-AC-8", "FR-034-AC-45")]
fn reachable_assignment_ticket_keys(
    report: &crate::fleet::FleetReport,
    assignments: &[(String, Vec<String>)],
) -> BTreeSet<String> {
    let reachable_lanes = capacity_lanes(report);
    assignments
        .iter()
        .filter(|(lane, _)| reachable_lanes.contains(&lane.to_lowercase()))
        .flat_map(|(_, tickets)| tickets.iter().map(|ticket| ticket.to_lowercase()))
        .collect()
}

#[implements("FR-041-AC-11")]
fn is_unfinished_assignment(issue: &crate::Issue) -> bool {
    !matches!(
        issue.state_type,
        crate::WorkflowStateType::Completed
            | crate::WorkflowStateType::Canceled
            | crate::WorkflowStateType::Duplicate
    )
}

#[implements("FR-041-AC-6")]
fn allocate_idle_lane_shares(
    project_lanes: &mut BTreeMap<String, u32>,
    project_ready: &BTreeMap<String, u32>,
    idle_lanes: usize,
) {
    for _ in 0..idle_lanes {
        let Some(receiver) = project_lanes
            .keys()
            .min_by(|a, b| {
                project_lanes
                    .get(*a)
                    .copied()
                    .unwrap_or_default()
                    .cmp(&project_lanes.get(*b).copied().unwrap_or_default())
                    .then_with(|| project_ready.get(*a).cmp(&project_ready.get(*b)))
                    .then_with(|| a.cmp(b))
            })
            .cloned()
        else {
            break;
        };
        let count = project_lanes.get_mut(&receiver).expect("receiver exists");
        *count = count.saturating_add(1);
    }
}

#[implements("FR-041-AC-2")]
fn host_has_current_registry_lease(
    relay: &crate::fleet::report::RelaySnapshot,
    host: &str,
) -> bool {
    relay.lists.iter().any(|list| {
        list.machine.to_string().eq_ignore_ascii_case(host) && !list.expired(relay.now_ms)
    })
}

#[implements("FR-041-AC-1")]
fn slot_count(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 0.0 && value.fract() == 0.0 && value <= f64::from(u32::MAX))
        .then_some(value as u32)
}

/// Why compiler duty is unavailable before any series is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DutyGap {
    /// The window or push interval is zero.
    InvalidWindow,
    /// The engine classes no lane of the host WORKING or WAITING.
    NoEngagedLane,
}

impl DutyGap {
    /// The unavailable reason recorded for this gap.
    pub fn reason(self) -> &'static str {
        match self {
            Self::InvalidWindow => "invalid_window",
            Self::NoEngagedLane => "no_engaged_lane",
        }
    }
}

/// The gap that makes duty unavailable before any series is read, if any.
#[implements("FR-041-AC-5")]
pub fn duty_gap(
    engaged_lanes: &[String],
    window_secs: u64,
    push_interval_secs: u64,
) -> Option<DutyGap> {
    if window_secs == 0 || push_interval_secs == 0 {
        Some(DutyGap::InvalidWindow)
    } else if engaged_lanes.is_empty() {
        Some(DutyGap::NoEngagedLane)
    } else {
        None
    }
}

/// Whether a host's duty is unavailable with [`DutyGap::NoEngagedLane`]: duty is read (a
/// Prometheus source is configured) and the gap is no engaged lane, not an invalid window.
#[implements("FR-041-AC-5")]
fn host_has_no_engaged_lane(
    duty_read: bool,
    engaged_lanes: &[String],
    window_secs: u64,
    push_interval_secs: u64,
) -> bool {
    duty_read
        && duty_gap(engaged_lanes, window_secs, push_interval_secs) == Some(DutyGap::NoEngagedLane)
}

/// Reads compiler duty for the lanes the fleet engine classes as engaged on `host`.
///
/// Each engaged lane's duty is its compile seconds over the window divided by the window; a lane
/// with no compiler series built nothing. A lane whose compiler series covers less than 90% of
/// the window is excluded. The arithmetic mean covers the remaining engaged lanes. The engaged
/// set comes from the engine's lane classes, never from a watcher state series.
#[implements("FR-041-AC-5")]
pub fn live_duty(
    query: &dyn PromQuery,
    host: &str,
    engaged_lanes: &[String],
    window_secs: u64,
    push_interval_secs: u64,
) -> Evidence<f64> {
    let source = "prometheus.ix_fleet_lane_compile_seconds_total{job=ix-relay-watcher}/fleet_engine_engaged_lanes";
    if let Some(gap) = duty_gap(engaged_lanes, window_secs, push_interval_secs) {
        return unavailable(source, gap.reason());
    }
    let span = format!("{window_secs}s");
    let selector = format!(
        "ix_fleet_lane_compile_seconds_total{{host=\"{}\",job=\"ix-relay-watcher\"}}",
        escape_label(host)
    );
    let lower = |values: BTreeMap<String, Option<f64>>| {
        values
            .into_iter()
            .map(|(lane, value)| (lane.to_lowercase(), value))
            .collect::<BTreeMap<_, _>>()
    };
    let readings = [
        format!("sum by (host,lane) (increase({selector}[{span}]))"),
        format!("sum by (host,lane) (count_over_time({selector}[{span}]))"),
    ]
    .map(|expression| query_lane_values(query, &expression, host).map(lower));
    let [Ok(compiler), Ok(samples)] = readings else {
        return unavailable(source, "compiler_duty_vector_unavailable");
    };
    let mut duties = Vec::new();
    let mut coverage = 1.0_f64;
    let mut excluded = 0usize;
    for lane in engaged_lanes {
        let lane = lane.to_lowercase();
        match (compiler.get(&lane), samples.get(&lane)) {
            (None, None) => duties.push(0.0),
            (Some(Some(seconds)), Some(Some(count))) => {
                let lane_coverage =
                    (count * push_interval_secs as f64 / window_secs as f64).min(1.0);
                if lane_coverage < 0.9 {
                    excluded += 1;
                    continue;
                }
                coverage = coverage.min(lane_coverage);
                duties.push((seconds / window_secs as f64).clamp(0.0, 1.0));
            }
            _ => excluded += 1,
        }
    }
    if duties.is_empty() {
        return unavailable(source, "no_engaged_lane_with_usable_compiler_coverage");
    }
    let mut evidence = Evidence::available(
        duties.iter().sum::<f64>() / duties.len() as f64,
        source,
        coverage,
    );
    if excluded > 0 {
        evidence.reason = Some(format!(
            "excluded_{excluded}_of_{}_lanes_for_compiler_coverage",
            engaged_lanes.len()
        ));
    }
    evidence
}

/// Determines whether a drain is complete from the lane's engine class and its compiler activity:
/// the lane is not WORKING and built nothing during the window. A lane the engine did not
/// classify, or classified UNKNOWN, leaves the drain undecided.
#[implements("FR-041-AC-15")]
pub fn live_drain_done(
    query: &dyn PromQuery,
    host: &str,
    lane: &str,
    class: Option<crate::fleet::classify::ClassKind>,
    window_secs: u64,
) -> Evidence<bool> {
    use crate::fleet::classify::ClassKind;
    let source = "fleet_engine.lane_class+ix_fleet_lane_compile_seconds_total";
    if window_secs == 0 {
        return Evidence::unavailable(source, "invalid_interval", None);
    }
    let Some(class) = class.filter(|class| *class != ClassKind::Unknown) else {
        return Evidence::unavailable(source, "lane_class_unknown", None);
    };
    let compile_selector = format!(
        "ix_fleet_lane_compile_seconds_total{{host=\"{}\",lane=\"{}\",job=\"ix-relay-watcher\"}}",
        escape_label(host),
        escape_label(lane)
    );
    match query_sum(
        query,
        &format!("sum(increase({compile_selector}[{window_secs}s]))"),
    ) {
        Ok(compile) => Evidence::available(
            class != ClassKind::Working && compile.unwrap_or(0.0) <= 0.0,
            source,
            1.0,
        ),
        Err(error) => Evidence::unavailable(source, error, None),
    }
}

/// Reads admission-blocked share for one complete tick interval.
#[implements("FR-041-AC-16")]
pub fn live_admission_blocked_share(
    query: &dyn PromQuery,
    host: &str,
    interval_secs: u64,
    push_interval_secs: u64,
) -> Evidence<f64> {
    let source = "prometheus.ix_build_admission_blocked_seconds_total";
    if interval_secs == 0 || push_interval_secs == 0 {
        return Evidence::unavailable(source, "invalid_interval", None);
    }
    let selector = format!(
        "ix_build_admission_blocked_seconds_total{{host=\"{}\"}}",
        escape_label(host)
    );
    let span = format!("{interval_secs}s");
    let blocked = query_sum(query, &format!("sum(increase({selector}[{span}]))"));
    let samples = query_sum(query, &format!("sum(count_over_time({selector}[{span}]))"));
    let coverage = samples
        .as_ref()
        .ok()
        .and_then(|samples| *samples)
        .map(|samples| (samples * push_interval_secs as f64 / interval_secs as f64).min(1.0));
    match (blocked, samples) {
        (Ok(Some(blocked)), Ok(Some(_))) if coverage.is_some_and(|value| value >= 0.9) => {
            Evidence::available(
                (blocked / interval_secs as f64).clamp(0.0, 1.0),
                source,
                coverage.unwrap_or_default(),
            )
        }
        (Ok(Some(_)), Ok(Some(_))) => {
            Evidence::unavailable(source, "coverage_below_90_percent", coverage)
        }
        (Err(error), _) | (_, Err(error)) => Evidence::unavailable(source, error, coverage),
        _ => Evidence::unavailable(source, "series_missing", coverage),
    }
}

/// Allocates ready tickets across unsupplied lanes using largest remainders and host ID tie-breaks.
#[implements("FR-041-AC-11")]
fn allocate_ready_shares(hosts: &[HostInput], ready: u32) -> BTreeMap<String, u32> {
    let mut shares = BTreeMap::new();
    let total_unsupplied = hosts
        .iter()
        .map(|host| u64::from(host.unsupplied_lanes))
        .sum::<u64>();
    if total_unsupplied == 0 {
        return shares;
    }

    let allocatable = u64::from(ready).min(total_unsupplied);
    let mut remainders = Vec::new();
    let mut assigned = 0u64;
    for host in hosts {
        if host.unsupplied_lanes == 0 {
            continue;
        }
        let numerator = allocatable * u64::from(host.unsupplied_lanes);
        let share = numerator / total_unsupplied;
        let remainder = numerator % total_unsupplied;
        let share = u32::try_from(share).unwrap_or(u32::MAX);
        shares.insert(host.host.to_lowercase(), share);
        assigned += u64::from(share);
        remainders.push((remainder, host.host.to_lowercase(), host.unsupplied_lanes));
    }
    remainders.sort_by(
        |(left_remainder, left_host, _), (right_remainder, right_host, _)| {
            right_remainder
                .cmp(left_remainder)
                .then_with(|| left_host.cmp(right_host))
        },
    );
    let mut remaining = allocatable.saturating_sub(assigned);
    for (_, host, capacity) in remainders {
        if remaining == 0 {
            break;
        }
        let share = shares.entry(host).or_default();
        if *share < capacity {
            *share += 1;
            remaining -= 1;
        }
    }
    shares
}

#[implements("FR-041-AC-11")]
fn allocate_ready_by_targets(targets: &[(String, u32)], ready: u32) -> BTreeMap<String, u32> {
    let total = targets
        .iter()
        .map(|(_, target)| u64::from(*target))
        .sum::<u64>();
    let allocatable = u64::from(ready).min(total);
    if total == 0 || allocatable == 0 {
        return targets
            .iter()
            .map(|(host, _)| (host.to_lowercase(), 0))
            .collect();
    }
    let mut allocated = BTreeMap::new();
    let mut remainders = Vec::new();
    let mut assigned = 0_u64;
    for (host, target) in targets {
        let numerator = allocatable * u64::from(*target);
        let share = numerator / total;
        let remainder = numerator % total;
        allocated.insert(
            host.to_lowercase(),
            u32::try_from(share).unwrap_or(u32::MAX),
        );
        assigned += share;
        remainders.push((remainder, host.to_lowercase(), *target));
    }
    remainders.sort_by(|(left_rem, left_host, _), (right_rem, right_host, _)| {
        right_rem
            .cmp(left_rem)
            .then_with(|| left_host.cmp(right_host))
    });
    let mut remaining = allocatable.saturating_sub(assigned);
    for (_, host, target) in remainders {
        if remaining == 0 {
            break;
        }
        let share = allocated.entry(host).or_default();
        if *share < target {
            *share += 1;
            remaining -= 1;
        }
    }
    allocated
}

#[implements("FR-041-AC-11")]
fn bootstrap_ticket_pool(hosts: &[HostInput], ready: u32, queued_behind_first: u32) -> u32 {
    let total_unsupplied = hosts
        .iter()
        .map(|host| host.unsupplied_lanes)
        .fold(0u32, u32::saturating_add);
    ready
        .saturating_sub(total_unsupplied)
        .saturating_add(queued_behind_first)
}

/// Computes supply, mean duty, target, buffer, and planner shares with no external reads.
#[implements("FR-041-AC-1")]
#[implements("FR-041-AC-3")]
#[implements("FR-041-AC-4")]
#[implements("FR-041-AC-5")]
#[implements("FR-041-AC-6")]
#[implements("FR-041-AC-11")]
pub fn evaluate(input: SaturationInput) -> SaturationReport {
    let total_ready = input
        .project_ready
        .as_ref()
        .map(|ready| ready.values().copied().sum::<u32>());
    let assignments_available = input
        .hosts
        .iter()
        .all(|host| host.assignment_evidence_available);
    let ready_shares = total_ready
        .filter(|_| assignments_available)
        .map(|ready| allocate_ready_shares(&input.hosts, ready));
    let bootstrap_ticket_pool = total_ready
        .zip(input.queued_behind_first)
        .filter(|_| assignments_available)
        .map(|(ready, queued)| {
            Evidence::available(
                bootstrap_ticket_pool(&input.hosts, ready, queued),
                "linear.ready_queue.remaining_after_unsupplied_lanes+relay.assignment_queue_tails",
                1.0,
            )
        })
        .unwrap_or_else(|| {
            unavailable(
                "linear.ready_queue+relay.assignment_queue_tails",
                if total_ready.is_none() {
                    "project_ready_unavailable"
                } else {
                    "assignment_evidence_unavailable"
                },
            )
        });
    let queued_behind_first = input.queued_behind_first.map_or_else(
        || {
            unavailable(
                "relay.assignments.queue_tails",
                "assignment_evidence_unavailable",
            )
        },
        |count| Evidence::available(count, "relay.assignments.queue_tails", 1.0),
    );
    let mut hosts = Vec::new();
    let mut host_targets = BTreeMap::new();
    let mut complete = true;
    // `complete` as it would be without the idle hosts' own missing demand.
    let mut complete_apart_from_idle_hosts = true;
    let mut active_hosts = 0usize;
    for source in input.hosts {
        if source.active_lanes == 0 {
            let ready_share = if !source.assignment_evidence_available {
                unavailable("relay.assignments", "assignment_evidence_unavailable")
            } else {
                Evidence::available(0, "no_unsupplied_lanes", 1.0)
            };
            hosts.push(HostSaturation {
                host: source.host,
                sustainable_slots: source.sustainable_slots,
                lane_capacity: source.lane_capacity,
                build_slots_busy: source.build_slots_busy,
                build_slots_configured: source.build_slots_configured,
                duty: source.duty,
                lanes_needed: Evidence::unavailable(
                    "relay.current_lane_state",
                    "no_current_reachable_lanes",
                    None,
                ),
                no_engaged_lanes: false,
                zero_duty: false,
                active_lanes: 0,
                supplied_lanes: source.assignment_evidence_available.then_some(0),
                unsupplied_lanes: source.assignment_evidence_available.then_some(0),
                ready_share: ready_share.clone(),
                queued_behind_first: queued_behind_first.clone(),
                bootstrap_ticket_pool: bootstrap_ticket_pool.clone(),
                registry_current: !source.stale_host,
                target_ready: Evidence::unavailable(
                    "fleet.capacity",
                    "no_current_reachable_lanes",
                    None,
                ),
                ready_buffer: bootstrap_ticket_pool.clone(),
                ready_buffer_deficit: unavailable("fleet.capacity", "host_target_unavailable"),
            });
            continue;
        }
        active_hosts += 1;
        let duty = source.duty.clone();
        // Demand is missing only because the host builds nothing: no lane is engaged, or every
        // engaged lane compiled zero seconds over the window. Slots are known; duty has the gap.
        let idle_host = (source.no_engaged_lanes || value(&duty) == Some(0.0))
            && value(&source.sustainable_slots).is_some();
        let needed = match (value(&source.sustainable_slots), value(&duty)) {
            (Some(slots), Some(duty)) if duty > 0.0 => {
                let count = (f64::from(slots) / duty).ceil() as u32;
                Some(value(&source.lane_capacity).map_or(count, |capacity| count.min(capacity)))
            }
            _ => None,
        };
        let lanes_needed = if let Some(needed) = needed {
            Evidence::available(
                needed,
                "ceil(ix_board_config.fleet.capacity_limits.build_slots/mean_relay_watcher_lane_duty), bounded by operator lane capacity when present",
                1.0,
            )
        } else {
            complete = false;
            complete_apart_from_idle_hosts &= idle_host;
            Evidence::unavailable(
                "ceil(ix_board_config.fleet.capacity_limits.build_slots/mean_relay_watcher_lane_duty)",
                if value(&source.sustainable_slots).is_none() {
                    source
                        .sustainable_slots
                        .reason
                        .clone()
                        .unwrap_or_else(|| "sustainable_slots_unavailable".to_owned())
                } else if value(&duty).is_none() {
                    duty.reason
                        .clone()
                        .unwrap_or_else(|| "duty_unavailable".to_owned())
                } else {
                    "zero_duty".to_owned()
                },
                source
                    .sustainable_slots
                    .coverage
                    .zip(duty.coverage)
                    .map(|(a, b)| a.min(b)),
            )
        };
        let target = lanes_needed
            .value
            .map(|needed| needed.saturating_mul(input.queue_depth));
        let target_ready = target.map_or_else(
            || unavailable("fleet.capacity", "lanes_needed_unavailable"),
            |target| Evidence::available(target, "fleet.queue_depth", 1.0),
        );
        let ready_share = if !source.assignment_evidence_available {
            unavailable("relay.assignments", "assignment_evidence_unavailable")
        } else {
            ready_shares.as_ref().map_or_else(
                || unavailable("linear.ready_queue.share", "project_buffer_pending"),
                |shares| {
                    Evidence::available(
                        shares
                            .get(&source.host.to_lowercase())
                            .copied()
                            .unwrap_or_default(),
                        "linear.ready_queue.share_by_unsupplied_lanes",
                        1.0,
                    )
                },
            )
        };
        let ready_buffer_deficit = unavailable("fleet.capacity", "project_buffer_pending");
        if let Some(target) = target {
            host_targets.insert(source.host.clone(), target);
        }
        hosts.push(HostSaturation {
            host: source.host,
            sustainable_slots: source.sustainable_slots,
            lane_capacity: source.lane_capacity,
            build_slots_busy: source.build_slots_busy,
            build_slots_configured: source.build_slots_configured,
            no_engaged_lanes: source.no_engaged_lanes
                && idle_host
                && lanes_needed.value.is_none(),
            zero_duty: !source.no_engaged_lanes && idle_host && lanes_needed.value.is_none(),
            duty,
            lanes_needed,
            active_lanes: source.active_lanes,
            supplied_lanes: source
                .assignment_evidence_available
                .then_some(source.supplied_lanes),
            unsupplied_lanes: source
                .assignment_evidence_available
                .then_some(source.unsupplied_lanes),
            ready_share: ready_share.clone(),
            queued_behind_first: queued_behind_first.clone(),
            bootstrap_ticket_pool: bootstrap_ticket_pool.clone(),
            registry_current: !source.stale_host,
            target_ready,
            ready_buffer: ready_share,
            ready_buffer_deficit,
        });
    }
    complete &= active_hosts > 0;
    complete &= assignments_available;
    complete &= total_ready.is_some();
    complete_apart_from_idle_hosts &= active_hosts > 0;
    complete_apart_from_idle_hosts &= assignments_available;
    complete_apart_from_idle_hosts &= total_ready.is_some();
    let known_target_total = host_targets.values().copied().sum::<u32>();
    let target_total = (complete || !host_targets.is_empty()).then_some(known_target_total);
    let deficit_total = target_total
        .zip(total_ready)
        .map(|(target, ready)| target.saturating_sub(ready));
    if let Some(ready) = total_ready {
        let targets = hosts
            .iter()
            .filter_map(|host| {
                host.target_ready
                    .value
                    .map(|target| (host.host.clone(), target))
            })
            .collect::<Vec<_>>();
        let allocations = allocate_ready_by_targets(&targets, ready);
        for host in &mut hosts {
            if let Some(target) = host.target_ready.value {
                let allocated = allocations
                    .get(&host.host.to_lowercase())
                    .copied()
                    .unwrap_or_default();
                host.ready_buffer =
                    Evidence::available(allocated, "linear.ready_queue.target_share", 1.0);
                host.ready_buffer_deficit =
                    Evidence::available(target.saturating_sub(allocated), "fleet.capacity", 1.0);
            }
        }
    }
    let mut project_names: BTreeMap<String, u32> = input
        .project_lanes
        .iter()
        .map(|(name, lanes)| (name.clone(), *lanes))
        .collect();
    if let Some(ready) = &input.project_ready {
        for project in ready.keys() {
            project_names.entry(project.clone()).or_default();
        }
    }
    let mut projects: Vec<ProjectBuffer> = project_names
        .into_iter()
        .map(|(project, lanes)| ProjectBuffer {
            ready: input
                .project_ready
                .as_ref()
                .and_then(|ready| ready.get(&project).copied())
                .unwrap_or(0),
            planner: input
                .planners
                .get(&project.to_lowercase())
                .cloned()
                .or_else(|| {
                    input
                        .planners
                        .iter()
                        .find(|(key, _)| key.eq_ignore_ascii_case(&project))
                        .map(|(_, planner)| planner.clone())
                }),
            project,
            lanes,
            need: 0,
        })
        .collect();
    if let Some(deficit) = deficit_total {
        let total_lanes = projects.iter().map(|p| p.lanes).sum::<u32>();
        let mut assigned = 0u32;
        for project in &mut projects {
            project.need = deficit
                .saturating_mul(project.lanes)
                .checked_div(total_lanes)
                .unwrap_or_default();
            assigned = assigned.saturating_add(project.need);
        }
        if total_lanes > 0 {
            if let Some(receiver) = projects
                .iter_mut()
                .filter(|project| project.lanes > 0)
                .min_by(|a, b| {
                    a.ready
                        .cmp(&b.ready)
                        .then_with(|| a.project.cmp(&b.project))
                })
            {
                receiver.need = receiver
                    .need
                    .saturating_add(deficit.saturating_sub(assigned));
            }
        } else if deficit > 0 {
            complete = false;
            complete_apart_from_idle_hosts = false;
        }
    }
    let planners_complete = projects
        .iter()
        .all(|project| project.need == 0 || project.planner.is_some());
    complete &= planners_complete;
    complete_apart_from_idle_hosts &= planners_complete;
    let ready_buffer = total_ready.map_or_else(
        || unavailable("linear.ready_queue", "project_ready_unavailable"),
        |ready| Evidence::available(ready, "linear.ready_queue", 1.0),
    );
    let mut target_ready = target_total.map_or_else(
        || unavailable("fleet.capacity", "required_supply_or_duty_unavailable"),
        |target| {
            Evidence::available(
                target,
                if complete {
                    "fleet.capacity"
                } else {
                    "fleet.capacity.known_hosts_only"
                },
                if complete {
                    1.0
                } else {
                    host_targets.len() as f64 / active_hosts.max(1) as f64
                },
            )
        },
    );
    let mut ready_buffer_deficit = deficit_total.map_or_else(
        || unavailable("fleet.capacity", "required_supply_or_duty_unavailable"),
        |deficit| {
            Evidence::available(
                deficit,
                if complete {
                    "fleet.capacity"
                } else {
                    "fleet.capacity.known_hosts_only"
                },
                if complete {
                    1.0
                } else {
                    host_targets.len() as f64 / active_hosts.max(1) as f64
                },
            )
        },
    );
    if !complete && target_total.is_some() {
        target_ready.reason = Some("one_or_more_hosts_or_planners_unavailable".to_owned());
        ready_buffer_deficit.reason =
            Some("partial_deficit_from_hosts_with_usable_supply_and_duty".to_owned());
    }
    SaturationReport {
        schema_version: 1,
        complete,
        complete_apart_from_idle_hosts,
        observed_at_ms: input.observed_at_ms,
        window_secs: input.window_secs,
        queue_depth: input.queue_depth,
        hosts,
        projects,
        ready_buffer,
        target_ready,
        ready_buffer_deficit,
        assignment: crate::program_review::AssignmentMode::ReadyQueue,
    }
}

/// Reads production relay, Linear and Prometheus sources and evaluates live fleet saturation.
///
/// Runs the fleet engine once, then evaluates saturation over that report with
/// [`read_with_report`].
pub fn read_live(
    config: &crate::fleet::FleetConfig,
    settings: &crate::fleet::tick::TickSettings,
) -> Result<SaturationReport, crate::fleet::FleetError> {
    use crate::fleet::live::{self, PromHttp};
    use crate::fleet::{SeriesSource, Sources};
    use std::sync::Arc;

    if config.saturation_projects.is_empty() {
        return Err(saturation_projects_missing());
    }
    let series: Option<Arc<dyn SeriesSource>> = config
        .prometheus_url
        .as_deref()
        .map(|url| PromHttp::new(url, config.host_timeout))
        .transpose()
        .map_err(|error| crate::fleet::FleetError::Tick(error.to_string()))?
        .map(|query| Arc::new(live::PrometheusSeries { query }) as Arc<dyn SeriesSource>);
    let relay_snapshot = live::read_relay(config.host_timeout);
    let leases = relay_snapshot.as_ref().ok().cloned();
    let sources = Sources {
        relay: relay_snapshot,
        series,
    };
    // Saturation reads lane classes from the one fleet engine.
    let report = crate::fleet::status_report(config, &sources, now_ms());
    read_with_report(config, settings, &report, leases.as_ref(), None)
}

fn saturation_projects_missing() -> crate::fleet::FleetError {
    crate::fleet::FleetError::Config(
        "the program scope must name the initiatives or projects that supply the ready buffer; pass --program P"
            .to_owned(),
    )
}

/// Evaluates live fleet saturation over an engine `report` the caller already built, with the
/// relay snapshot that report was built from for registry-lease evidence. Reads relay
/// assignments, Linear and Prometheus; never runs the fleet engine again.
///
/// Source failures stay attached to the affected fields as unavailable evidence.
///
/// # Errors
///
/// No configured saturation project, an unreadable relay registry, or an unreadable relay
/// assignment list, Linear workspace or Prometheus client.
#[implements("FR-041-AC-5")]
#[implements("FR-041-AC-2")]
#[implements("FR-041-AC-8")]
#[implements("FR-041-AC-9")]
#[implements("FR-041-AC-24")]
#[implements("FR-041-AC-11")]
pub fn read_with_report(
    config: &crate::fleet::FleetConfig,
    settings: &crate::fleet::tick::TickSettings,
    report: &crate::fleet::FleetReport,
    leases: Option<&crate::fleet::RelaySnapshot>,
    deadline: Option<std::time::Instant>,
) -> Result<SaturationReport, crate::fleet::FleetError> {
    use crate::fleet::Coverage;
    use crate::fleet::live::PromHttp;
    use crate::{LinearGraphQlSource, ReadService, WorkflowStateType};
    use std::collections::{BTreeSet, HashMap};

    if config.saturation_projects.is_empty() {
        return Err(saturation_projects_missing());
    }
    let prometheus = config
        .prometheus_url
        .as_deref()
        .map(|url| PromHttp::new(url, config.host_timeout))
        .transpose()
        .map_err(|error| crate::fleet::FleetError::Tick(error.to_string()))?;
    let lease_current: HashMap<String, bool> = leases
        .map(|relay| {
            crate::fleet::covered_hosts(report)
                .iter()
                .map(|host| {
                    let current = host_has_current_registry_lease(relay, host);
                    (host.to_lowercase(), current)
                })
                .collect()
        })
        .unwrap_or_default();
    if report.relay_unavailable || report.coverage() == Coverage::Failed {
        return Err(crate::fleet::FleetError::Tick(
            "relay lane registry unavailable for saturation".to_owned(),
        ));
    }

    let mut relay = crate::fleet::lane_scope::connect(config.host_timeout)
        .map_err(crate::fleet::FleetError::Tick)?;
    let assignments = crate::fleet::lane_scope::read_ticket_lists(&mut relay)
        .map_err(crate::fleet::FleetError::Tick)?;
    let assignment_evidence_available = true;

    let source = LinearGraphQlSource::from_env()
        .map_err(|error| crate::fleet::FleetError::Tick(error.to_string()))?;
    let mut service = ReadService::open_default(source)
        .map_err(|error| crate::fleet::FleetError::Tick(error.to_string()))?;
    let workspace = crate::fleet::capacity::workspace_snapshot_within(&mut service, deadline)
        .map_err(|error| crate::fleet::FleetError::Tick(error.to_string()))?;
    let (selected_ids, missing_projects) =
        crate::work_scope::expand_selectors(&workspace, &config.saturation_projects);
    if !missing_projects.is_empty() {
        return Err(crate::fleet::FleetError::Config(format!(
            "program scope references not found in the Linear workspace: {}",
            missing_projects.join(", ")
        )));
    }
    let mut project_keys = HashMap::new();
    for project in &workspace.projects {
        if selected_ids.contains(&project.id) {
            let key = project
                .identifier
                .as_deref()
                .unwrap_or(&project.name)
                .to_owned();
            project_keys.insert(project.id.0.clone(), key);
        }
    }
    let issue_map: HashMap<String, _> = workspace
        .issues
        .iter()
        .map(|issue| (issue.identifier.to_lowercase(), issue))
        .collect();
    let issues_by_id: HashMap<String, _> = workspace
        .issues
        .iter()
        .map(|issue| (issue.id.0.clone(), issue))
        .collect();

    let reachable_lanes = capacity_lanes(report);
    let assignment_keys = assignments
        .iter()
        .map(|(lane, tickets)| {
            (
                lane.clone(),
                tickets.iter().map(|t| t.trim().to_lowercase()).collect(),
            )
        })
        .collect::<Vec<_>>();
    let reachable_assigned = reachable_assignment_ticket_keys(report, &assignment_keys);
    let mut supplied_lanes = BTreeSet::new();
    let mut queued_behind_first = BTreeSet::new();
    let mut lane_project: BTreeMap<String, String> = BTreeMap::new();
    for (lane, tickets) in assignments {
        if !reachable_lanes.contains(&lane) {
            continue;
        }
        for (position, ticket) in tickets.into_iter().enumerate() {
            let key = ticket.trim().to_lowercase();
            let issue = issue_map.get(&key);
            if issue.is_some_and(|issue| is_unfinished_assignment(issue)) {
                supplied_lanes.insert(lane.clone());
                if position > 0 {
                    queued_behind_first.insert(key.clone());
                }
            }
            if let Some(project) = issue
                .and_then(|issue| issue.project_id.as_ref())
                .and_then(|project| project_keys.get(&project.0))
            {
                lane_project
                    .entry(lane.clone())
                    .or_insert_with(|| project.clone());
            }
        }
    }
    let mut project_ready: BTreeMap<String, u32> = project_keys
        .values()
        .cloned()
        .map(|project| (project, 0))
        .collect();
    for issue in &workspace.issues {
        let Some(project_id) = issue.project_id.as_ref() else {
            continue;
        };
        let Some(project) = project_keys.get(&project_id.0) else {
            continue;
        };
        let Some(project_record) = workspace.projects.iter().find(|p| p.id == *project_id) else {
            continue;
        };
        let blockers_complete = {
            let mut pending: Vec<String> = issue.blocked_by.iter().map(|id| id.0.clone()).collect();
            let mut visited = BTreeSet::new();
            let mut complete = true;
            while let Some(blocker_id) = pending.pop() {
                if !visited.insert(blocker_id.clone()) {
                    continue;
                }
                let Some(blocker) = issues_by_id.get(&blocker_id) else {
                    complete = false;
                    break;
                };
                if blocker.state_type != WorkflowStateType::Completed {
                    complete = false;
                    break;
                }
                pending.extend(blocker.blocked_by.iter().map(|id| id.0.clone()));
            }
            complete
        };
        let ready_and_unassigned = fr001_ready_candidate(
            issue,
            project_record.status == "Started",
            blockers_complete,
            reachable_assigned.contains(&issue.identifier.to_lowercase()),
        );
        if ready_and_unassigned && let Some(ready) = project_ready.get_mut(project) {
            *ready = ready.saturating_add(1);
        }
    }
    let mut planners = BTreeMap::new();
    for project in &workspace.projects {
        let Some(key) = project_keys.get(&project.id.0) else {
            continue;
        };
        if let Some(planner) = &settings.planner {
            planners.insert(key.to_lowercase(), planner.clone());
        }
    }
    let mut project_lanes = BTreeMap::<String, u32>::new();
    for project in project_keys.values() {
        project_lanes.entry(project.clone()).or_default();
    }
    for project in lane_project.values() {
        let count = project_lanes.entry(project.clone()).or_default();
        *count = count.saturating_add(1);
    }
    // Idle lanes with no FR-072 assignments are shared supply. Give each one to the project with
    // the smallest current lane share, then the shortest ready buffer, then stable project key.
    let mut free_lanes: Vec<_> = reachable_lanes
        .difference(&supplied_lanes)
        .filter(|lane| !lane_project.contains_key(*lane))
        .cloned()
        .collect();
    free_lanes.sort();
    allocate_idle_lane_shares(&mut project_lanes, &project_ready, free_lanes.len());

    let now = report.run_ms;
    let window = config.saturation_window.as_secs();
    let mut hosts = Vec::new();
    for host in &crate::fleet::covered_hosts(report) {
        let host_key = host.to_lowercase();
        let lanes: Vec<String> = reachable_lanes
            .iter()
            .filter(|lane| {
                lane.split(':')
                    .next()
                    .is_some_and(|name| name == host_key.as_str())
            })
            .cloned()
            .collect();
        let current_lease = lease_current.get(&host_key).copied().unwrap_or(false);
        let stale_host = !current_lease
            || report.defects.iter().any(|defect| {
                defect.kind == crate::fleet::DefectKind::StaleHostRegistry
                    && defect
                        .host
                        .as_deref()
                        .is_some_and(|defect_host| defect_host.eq_ignore_ascii_case(&host_key))
            });
        let sustainable_slots = if stale_host {
            Evidence::available(
                0,
                format!(
                    "ix_board_config:fleet.capacity_limits.{host_key}.build_slots;stale_host_registry_lease"
                ),
                1.0,
            )
        } else {
            config
                .capacity_limits
                .get(&host_key)
                .and_then(|limits| limits.build_slots)
                .map_or_else(
                    || {
                        Evidence::unavailable(
                            format!("ix_board_config:fleet.capacity_limits.{host_key}.build_slots"),
                            "build_slots_not_configured",
                            None,
                        )
                    },
                    |slots| {
                        Evidence::available(
                            slots,
                            format!("ix_board_config:fleet.capacity_limits.{host_key}.build_slots"),
                            1.0,
                        )
                    },
                )
        };
        let lane_capacity = if stale_host {
            Evidence::available(
                0,
                "ix_board_config:fleet.capacity_limits.lane_capacity;stale_host_registry_lease",
                1.0,
            )
        } else {
            config
                .capacity_limits
                .get(&host_key)
                .and_then(|limits| limits.lane_capacity)
                .map_or_else(
                    || {
                        Evidence::unavailable(
                            format!(
                                "ix_board_config:fleet.capacity_limits.{host_key}.lane_capacity"
                            ),
                            "lane_capacity_not_configured",
                            None,
                        )
                    },
                    |lanes| {
                        Evidence::available(
                            lanes,
                            format!(
                                "ix_board_config:fleet.capacity_limits.{host_key}.lane_capacity"
                            ),
                            1.0,
                        )
                    },
                )
        };
        let engaged = engaged_lanes(report, &host_key);
        let no_engaged_lanes = host_has_no_engaged_lane(
            prometheus.is_some(),
            &engaged,
            window,
            config.push_interval.as_secs(),
        );
        let duty = prometheus
            .as_ref()
            .map(|query| {
                live_duty(
                    query,
                    &host_key,
                    &engaged,
                    window,
                    config.push_interval.as_secs(),
                )
            })
            .unwrap_or_else(|| {
                Evidence::unavailable(
                    "prometheus.ix_fleet_lane_compile_seconds_total",
                    "prometheus_url_unconfigured",
                    None,
                )
            });
        let build_slots_busy = prometheus
            .as_ref()
            .and_then(|query| {
                query_sum(
                    query,
                    &format!(
                        "sum(ix_build_running{{host=\"{}\"}})",
                        escape_label(&host_key)
                    ),
                )
                .ok()
                .flatten()
            })
            .and_then(slot_count)
            .map_or_else(
                || Evidence::unavailable("prometheus.ix_build_running", "series_missing", None),
                |value| Evidence::available(value, "prometheus.ix_build_running", 1.0),
            );
        let configured_source =
            format!("ix_board_config:fleet.capacity_limits.{host_key}.build_slots");
        let build_slots_configured = config
            .capacity_limits
            .get(&host_key)
            .and_then(|limits| limits.build_slots)
            .map_or_else(
                || {
                    Evidence::unavailable(
                        configured_source.clone(),
                        "build_slots_not_configured",
                        None,
                    )
                },
                |slots| Evidence::available(slots, configured_source.clone(), 1.0),
            );
        let active_lanes = u32::try_from(lanes.len()).unwrap_or(u32::MAX);
        let supplied_count = u32::try_from(
            lanes
                .iter()
                .filter(|lane| supplied_lanes.contains(*lane))
                .count(),
        )
        .unwrap_or(u32::MAX);
        hosts.push(HostInput {
            host: host_key,
            sustainable_slots,
            lane_capacity,
            build_slots_busy,
            build_slots_configured,
            duty,
            active_lanes,
            supplied_lanes: supplied_count,
            unsupplied_lanes: active_lanes.saturating_sub(supplied_count),
            assignment_evidence_available,
            stale_host,
            no_engaged_lanes,
        });
    }
    let mut report = evaluate(SaturationInput {
        observed_at_ms: now,
        window_secs: window,
        queue_depth: config.saturation_queue_depth,
        hosts,
        project_ready: Some(project_ready),
        queued_behind_first: Some(u32::try_from(queued_behind_first.len()).unwrap_or(u32::MAX)),
        planners,
        project_lanes,
    });
    without_ready_queue_deficit(&mut report, config.assignment);
    Ok(report)
}

/// Outside the ready queue lanes are assigned work by the orchestrator, so no planner owes
/// tickets: every deficit is a known zero.
#[implements("FR-041-AC-27")]
pub fn without_ready_queue_deficit(
    report: &mut SaturationReport,
    mode: crate::program_review::AssignmentMode,
) {
    report.assignment = mode;
    if mode.is_ready_queue() {
        return;
    }
    let zero = || Evidence::available(0, "program.assignment", 1.0);
    report.ready_buffer_deficit = zero();
    for host in &mut report.hosts {
        host.ready_buffer_deficit = zero();
    }
    for project in &mut report.projects {
        project.need = 0;
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0_i64, |duration| {
            i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::SourceError;
    use crate::program_review::AssignmentMode;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-041-AC-11")]
    fn configured_host_with_no_reachable_lanes_is_not_registry_current() {
        let report = evaluate(SaturationInput {
            observed_at_ms: 1_000,
            window_secs: 3_600,
            queue_depth: 1,
            hosts: vec![HostInput {
                host: "host-a".to_owned(),
                sustainable_slots: Evidence::available(2, "config", 1.0),
                lane_capacity: Evidence::unavailable(
                    "config",
                    "lane_capacity_not_configured",
                    None,
                ),
                build_slots_busy: Evidence::unavailable("broker", "series_missing", None),
                build_slots_configured: Evidence::unavailable("broker", "series_missing", None),
                duty: Evidence::unavailable("watcher", "no_current_lanes", None),
                active_lanes: 0,
                supplied_lanes: 0,
                unsupplied_lanes: 0,
                assignment_evidence_available: true,
                stale_host: true,
                no_engaged_lanes: false,
            }],
            project_ready: Some(BTreeMap::new()),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::new(),
        });
        assert!(!report.hosts[0].registry_current);
    }

    use std::sync::Mutex;

    fn ready_issue(state: &str, state_type: crate::WorkflowStateType) -> crate::Issue {
        crate::Issue {
            id: crate::IssueId("issue-1".to_owned()),
            identifier: "QSL-1".to_owned(),
            title: "ready candidate".to_owned(),
            description: None,
            state: state.to_owned(),
            state_name: state.to_owned(),
            state_type,
            parent_id: None,
            team_key: crate::TeamKey("QSL".to_owned()),
            assignee_id: None,
            assignee_name: None,
            project_id: Some(crate::ProjectId("project-1".to_owned())),
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: Vec::new(),
            attachments_complete: true,
            labels: Vec::new(),
            labels_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: Vec::new(),
        }
    }

    struct AdmissionPrometheus {
        blocked: Option<f64>,
        samples: Option<f64>,
        queries: Mutex<Vec<String>>,
    }

    impl PromQuery for AdmissionPrometheus {
        fn query(&self, expression: &str) -> Result<String, SourceError> {
            self.queries.lock().unwrap().push(expression.to_owned());
            let value = if expression.contains("increase(ix_build_admission_blocked_seconds_total")
            {
                self.blocked
            } else {
                self.samples
            };
            Ok(match value {
                Some(value) => format!(
                    r#"{{"status":"success","data":{{"result":[{{"value":[0,"{value}"]}}]}}}}"#
                ),
                None => r#"{"status":"success","data":{"result":[]}}"#.to_owned(),
            })
        }
    }

    #[trace("FR-041-AC-16")]
    #[test]
    fn live_throttle_share_uses_admission_blocked_seconds_and_coverage() {
        let source = AdmissionPrometheus {
            blocked: Some(30.0),
            samples: Some(9.0),
            queries: Mutex::new(Vec::new()),
        };
        let evidence = live_admission_blocked_share(&source, "host-a", 300, 30);
        assert_eq!(evidence.value, Some(0.1));
        assert_eq!(evidence.coverage, Some(0.9));
        let queries = source.queries.lock().unwrap();
        assert!(
            queries
                .iter()
                .any(|q| q.contains("increase(ix_build_admission_blocked_seconds_total"))
        );
        assert!(
            queries
                .iter()
                .any(|q| q.contains("count_over_time(ix_build_admission_blocked_seconds_total"))
        );
    }

    #[trace("FR-041-AC-16")]
    #[test]
    fn live_throttle_share_is_unavailable_below_ninety_percent_coverage() {
        let source = AdmissionPrometheus {
            blocked: Some(30.0),
            samples: Some(8.0),
            queries: Mutex::new(Vec::new()),
        };
        let evidence = live_admission_blocked_share(&source, "host-a", 300, 30);
        assert_eq!(evidence.value, None);
        assert_eq!(
            evidence.reason.as_deref(),
            Some("coverage_below_90_percent")
        );
    }

    #[trace("FR-041-AC-1", "FR-041-AC-27")]
    #[test]
    fn absent_operator_lane_capacity_does_not_block_demand_or_deficit() {
        let report = evaluate(SaturationInput {
            observed_at_ms: 1,
            window_secs: 3_600,
            queue_depth: 2,
            hosts: vec![HostInput {
                host: "host-a".to_owned(),
                sustainable_slots: Evidence::available(2, "config", 1.0),
                lane_capacity: Evidence::unavailable(
                    "ix_board_config.fleet.capacity_limits.host-a.lane_capacity",
                    "lane_capacity_not_configured",
                    None,
                ),
                build_slots_busy: Evidence::unavailable("broker", "missing", None),
                build_slots_configured: Evidence::unavailable("broker", "missing", None),
                duty: Evidence::available(0.5, "watcher", 1.0),
                active_lanes: 1,
                supplied_lanes: 0,
                unsupplied_lanes: 1,
                assignment_evidence_available: true,
                stale_host: false,
                no_engaged_lanes: false,
            }],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 2)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::from([("QSL".to_owned(), 1)]),
        });

        assert_eq!(report.hosts[0].lanes_needed.value, Some(4));
        assert_eq!(report.hosts[0].target_ready.value, Some(8));
        assert_eq!(report.hosts[0].ready_buffer_deficit.value, Some(6));
        assert_eq!(report.assignment, AssignmentMode::ReadyQueue);

        let mut ready_queue = report.clone();
        without_ready_queue_deficit(&mut ready_queue, AssignmentMode::ReadyQueue);
        assert_eq!(ready_queue, report, "the ready queue keeps its deficit");
        for mode in [AssignmentMode::Blocks, AssignmentMode::Chunks] {
            let mut assigned = report.clone();
            without_ready_queue_deficit(&mut assigned, mode);
            assert_eq!(assigned.assignment, mode);
            assert_eq!(assigned.ready_buffer_deficit.value, Some(0));
            assert_eq!(assigned.hosts[0].ready_buffer_deficit.value, Some(0));
            assert!(assigned.projects.iter().all(|project| project.need == 0));
        }
    }

    #[trace("FR-041-AC-2")]
    #[test]
    fn zero_lane_start_uses_shared_bootstrap_pool_when_lease_is_current() {
        let make_host = |host: &str, stale_host| HostInput {
            host: host.to_owned(),
            sustainable_slots: Evidence::available(2, "config", 1.0),
            lane_capacity: Evidence::unavailable(
                "ix_board_config.lane_capacity",
                "lane_capacity_not_configured",
                None,
            ),
            build_slots_busy: Evidence::unavailable("broker", "series_missing", None),
            build_slots_configured: Evidence::unavailable("broker", "series_missing", None),
            duty: Evidence::unavailable("watcher", "no_current_reachable_lanes", None),
            active_lanes: 0,
            supplied_lanes: 0,
            unsupplied_lanes: 0,
            assignment_evidence_available: true,
            stale_host,
            no_engaged_lanes: false,
        };
        let mut assigned = make_host("host-d", false);
        assigned.active_lanes = 4;
        assigned.unsupplied_lanes = 4;
        let report = evaluate(SaturationInput {
            observed_at_ms: 1,
            window_secs: 3_600,
            queue_depth: 2,
            hosts: vec![
                assigned,
                make_host("host-b", true),
                make_host("host-c", false),
                make_host("host-a", false),
            ],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 1)])),
            queued_behind_first: Some(3),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::new(),
        });
        for host in &report.hosts[1..] {
            assert_eq!(host.bootstrap_ticket_pool.value, Some(3));
        }
        assert!(!report.hosts[1].registry_current);
        assert!(report.hosts[2].registry_current);
        assert!(report.hosts[3].registry_current);
    }

    #[trace("FR-041-AC-2")]
    #[test]
    fn a_never_registered_host_has_no_current_registry_lease() {
        assert!(!host_has_current_registry_lease(
            &crate::fleet::report::RelaySnapshot::default(),
            "host-a",
        ));
    }

    #[test]
    #[trace("FR-041-AC-11")]
    fn any_nonterminal_assignment_state_supplies_a_lane() {
        for state in [
            crate::WorkflowStateType::Triage,
            crate::WorkflowStateType::Backlog,
            crate::WorkflowStateType::Unstarted,
            crate::WorkflowStateType::Started,
        ] {
            assert!(is_unfinished_assignment(&ready_issue("Assigned", state)));
        }
        for state in [
            crate::WorkflowStateType::Completed,
            crate::WorkflowStateType::Canceled,
            crate::WorkflowStateType::Duplicate,
        ] {
            assert!(!is_unfinished_assignment(&ready_issue("Closed", state)));
        }
    }

    #[trace("FR-041-AC-11")]
    #[test]
    fn ready_shares_use_largest_remainder_and_never_duplicate_tickets() {
        let make_host = |host: &str| HostInput {
            host: host.to_owned(),
            sustainable_slots: Evidence::available(1, "config", 1.0),
            lane_capacity: Evidence::unavailable("config", "lane_capacity_not_configured", None),
            build_slots_busy: Evidence::unavailable("broker", "series_missing", None),
            build_slots_configured: Evidence::unavailable("broker", "series_missing", None),
            duty: Evidence::available(1.0, "watcher", 1.0),
            active_lanes: 1,
            supplied_lanes: 0,
            unsupplied_lanes: 1,
            assignment_evidence_available: true,
            stale_host: false,
            no_engaged_lanes: false,
        };
        let report = evaluate(SaturationInput {
            observed_at_ms: 1,
            window_secs: 3_600,
            queue_depth: 1,
            hosts: vec![make_host("host-c"), make_host("host-a")],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 1)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::new(),
        });
        let shares: BTreeMap<_, _> = report
            .hosts
            .iter()
            .map(|host| (host.host.as_str(), host.ready_share.value.unwrap()))
            .collect();
        assert_eq!(shares.get("host-a"), Some(&1));
        assert_eq!(shares.get("host-c"), Some(&0));
        assert_eq!(shares.values().sum::<u32>(), 1);
    }

    #[test]
    #[trace("FR-041-AC-11")]
    fn per_host_ready_buffers_and_deficits_sum_to_the_global_values() {
        let hosts = ["host-a", "host-c", "host-d"]
            .into_iter()
            .map(|host| HostInput {
                host: host.to_owned(),
                sustainable_slots: Evidence::available(1, "config", 1.0),
                lane_capacity: Evidence::unavailable(
                    "config",
                    "lane_capacity_not_configured",
                    None,
                ),
                build_slots_busy: Evidence::unavailable("broker", "series_missing", None),
                build_slots_configured: Evidence::unavailable("broker", "series_missing", None),
                duty: Evidence::available(0.25, "watcher", 1.0),
                active_lanes: 1,
                supplied_lanes: 0,
                unsupplied_lanes: 1,
                assignment_evidence_available: true,
                stale_host: false,
                no_engaged_lanes: false,
            })
            .collect();
        let report = evaluate(SaturationInput {
            observed_at_ms: 1_000,
            window_secs: 3_600,
            queue_depth: 1,
            hosts,
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 2)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::from([("QSL".to_owned(), 3)]),
        });
        assert_eq!(report.ready_buffer.value, Some(2));
        assert_eq!(report.ready_buffer_deficit.value, Some(10));
        assert_eq!(
            report
                .hosts
                .iter()
                .map(|host| host.ready_buffer.value.unwrap())
                .sum::<u32>(),
            2
        );
        assert_eq!(
            report
                .hosts
                .iter()
                .map(|host| host.ready_buffer_deficit.value.unwrap())
                .sum::<u32>(),
            10
        );
    }

    #[trace("FR-041-AC-11")]
    #[test]
    fn missing_assignment_history_keeps_demand_evidence_unavailable() {
        let report = evaluate(SaturationInput {
            observed_at_ms: 1,
            window_secs: 3_600,
            queue_depth: 1,
            hosts: vec![HostInput {
                host: "host-a".to_owned(),
                sustainable_slots: Evidence::available(1, "config", 1.0),
                lane_capacity: Evidence::unavailable(
                    "config",
                    "lane_capacity_not_configured",
                    None,
                ),
                build_slots_busy: Evidence::unavailable("broker", "series_missing", None),
                build_slots_configured: Evidence::unavailable("broker", "series_missing", None),
                duty: Evidence::available(1.0, "watcher", 1.0),
                active_lanes: 1,
                supplied_lanes: 0,
                unsupplied_lanes: 1,
                assignment_evidence_available: false,
                stale_host: false,
                no_engaged_lanes: false,
            }],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 2)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::new(),
        });
        assert!(!report.complete);
        assert_eq!(report.hosts[0].supplied_lanes, None);
        assert_eq!(report.hosts[0].ready_share.value, None);
        assert_eq!(
            report.hosts[0].ready_share.reason.as_deref(),
            Some("assignment_evidence_unavailable")
        );
    }

    #[trace("FR-041-AC-1")]
    #[test]
    fn entered_operator_lane_capacity_bounds_demand() {
        let report = evaluate(SaturationInput {
            observed_at_ms: 1,
            window_secs: 3_600,
            queue_depth: 2,
            hosts: vec![HostInput {
                host: "host-a".to_owned(),
                sustainable_slots: Evidence::available(2, "config", 1.0),
                lane_capacity: Evidence::available(3, "ix_board_config.lane_capacity", 1.0),
                build_slots_busy: Evidence::unavailable("broker", "missing", None),
                build_slots_configured: Evidence::unavailable("broker", "missing", None),
                duty: Evidence::available(0.5, "watcher", 1.0),
                active_lanes: 1,
                supplied_lanes: 0,
                unsupplied_lanes: 1,
                assignment_evidence_available: true,
                stale_host: false,
                no_engaged_lanes: false,
            }],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 2)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::new(),
            project_lanes: BTreeMap::from([("QSL".to_owned(), 1)]),
        });

        assert_eq!(report.hosts[0].lanes_needed.value, Some(3));
        assert_eq!(report.hosts[0].target_ready.value, Some(6));
        assert_eq!(report.hosts[0].ready_buffer_deficit.value, Some(4));
    }

    #[trace("FR-041-AC-2")]
    #[test]
    fn ready_buffer_uses_fr001_project_state_blockers_and_spec_state() {
        let issue = ready_issue("Specced", crate::WorkflowStateType::Unstarted);
        assert!(fr001_ready_candidate(&issue, true, true, false));
        let backlog_issue = ready_issue("Backlog", crate::WorkflowStateType::Backlog);
        assert!(fr001_ready_candidate(&backlog_issue, true, true, false));
        assert!(!fr001_ready_candidate(&issue, false, true, false));
        assert!(!fr001_ready_candidate(&issue, true, false, false));
        assert!(!fr001_ready_candidate(&issue, true, true, true));
        let ineligible_spec = ready_issue("In Progress", crate::WorkflowStateType::Started);
        assert!(!fr001_ready_candidate(&ineligible_spec, true, true, false));
        let closed_issue = ready_issue("Backlog", crate::WorkflowStateType::Completed);
        assert!(!fr001_ready_candidate(&closed_issue, true, true, false));
    }

    #[trace("FR-041-AC-8")]
    #[test]
    fn unreachable_lane_assignment_does_not_remove_a_ticket_from_ready_buffer() {
        let issue = ready_issue("Backlog", crate::WorkflowStateType::Unstarted);
        assert!(fr001_ready_candidate(&issue, true, true, false));
        assert!(!fr001_ready_candidate(&issue, true, true, true));
    }

    #[trace("FR-041-AC-8")]
    #[test]
    fn ready_buffer_assembly_uses_only_assignments_on_reachable_report_lanes() {
        let report = crate::fleet::FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: true,
            run_ms: 1_000,
            rows: vec![crate::fleet::report::LaneRow {
                activity: None,
                lane: "host-a:ws:ready".to_owned(),
                session_id: None,
                state_evidence: None,
                host: "host-a".to_owned(),
                class: crate::fleet::classify::ClassKind::Working,
                reason: None,
                contradictions: Vec::new(),
                state_age_secs: None,
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                observed: None,
                scope: None,
                pause: None,
                thresholds_defaulted: false,
                evidence_complete: true,
                schema_version: 1,
            }],
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let assignments = vec![
            ("host-a:ws:ready".to_owned(), vec!["qsl-1".to_owned()]),
            ("host-c:ws:unreachable".to_owned(), vec!["qsl-2".to_owned()]),
        ];
        let assigned = reachable_assignment_ticket_keys(&report, &assignments);
        let reachable_issue = ready_issue("Backlog", crate::WorkflowStateType::Unstarted);
        let mut unreachable_issue = reachable_issue.clone();
        unreachable_issue.identifier = "QSL-2".to_owned();

        assert!(!fr001_ready_candidate(
            &reachable_issue,
            true,
            true,
            assigned.contains("qsl-1")
        ));
        assert!(fr001_ready_candidate(
            &unreachable_issue,
            true,
            true,
            assigned.contains("qsl-2")
        ));
    }

    #[trace("FR-034-AC-45", "FR-041-AC-8")]
    #[test]
    fn a_paused_lane_is_not_capacity_and_its_assignments_are_not_held() {
        let row = |lane: &str, class| crate::fleet::report::LaneRow {
            activity: None,
            lane: lane.to_owned(),
            session_id: None,
            state_evidence: None,
            host: "host-a".to_owned(),
            class,
            reason: None,
            contradictions: Vec::new(),
            state_age_secs: None,
            last_event_ms: None,
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: None,
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: 1,
        };
        let report = crate::fleet::FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: true,
            run_ms: 1_000,
            rows: vec![
                row("host-a:ws:idle", crate::fleet::classify::ClassKind::Idle),
                row(
                    "host-a:ws:paused",
                    crate::fleet::classify::ClassKind::Paused,
                ),
            ],
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        assert_eq!(
            capacity_lanes(&report),
            BTreeSet::from(["host-a:ws:idle".to_owned()])
        );
        let assignments = vec![
            ("host-a:ws:idle".to_owned(), vec!["qsl-1".to_owned()]),
            ("host-a:ws:paused".to_owned(), vec!["qsl-2".to_owned()]),
        ];
        assert_eq!(
            reachable_assignment_ticket_keys(&report, &assignments),
            BTreeSet::from(["qsl-1".to_owned()])
        );
    }

    #[trace("FR-041-AC-6")]
    #[test]
    fn idle_unassigned_lanes_contribute_to_project_shares() {
        let mut lanes = BTreeMap::from([("Alpha".to_owned(), 0), ("Beta".to_owned(), 0)]);
        let ready = BTreeMap::from([("Alpha".to_owned(), 2), ("Beta".to_owned(), 0)]);
        allocate_idle_lane_shares(&mut lanes, &ready, 3);
        assert_eq!(
            lanes,
            BTreeMap::from([("Alpha".to_owned(), 1), ("Beta".to_owned(), 2)])
        );
    }

    #[trace("FR-041-AC-1", "FR-041-AC-6")]
    #[test]
    fn positive_deficit_is_split_across_projects_with_exact_total() {
        let input = SaturationInput {
            observed_at_ms: 1_000,
            window_secs: 86_400,
            queue_depth: 2,
            hosts: vec![HostInput {
                host: "host-a".to_owned(),
                sustainable_slots: Evidence::available(
                    4,
                    "fleet.capacity_limits.host-a.build_slots",
                    1.0,
                ),
                lane_capacity: Evidence::unavailable(
                    "ix_board_config.fleet.capacity_limits.host-a.lane_capacity",
                    "lane_capacity_not_configured",
                    None,
                ),
                build_slots_busy: Evidence::unavailable("ix_build_running", "series_missing", None),
                build_slots_configured: Evidence::unavailable(
                    "ix_board_config:fleet.capacity_limits.host-a.build_slots",
                    "series_missing",
                    None,
                ),
                duty: Evidence::available(
                    1.0,
                    "watcher.compiler_seconds/observed_lane_seconds",
                    1.0,
                ),
                active_lanes: 3,
                supplied_lanes: 0,
                unsupplied_lanes: 3,
                assignment_evidence_available: true,
                stale_host: false,
                no_engaged_lanes: false,
            }],
            project_ready: Some(BTreeMap::from([("p1".to_owned(), 1), ("p2".to_owned(), 2)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::from([
                ("p1".to_owned(), "host-a:w:p1".to_owned()),
                ("p2".to_owned(), "host-a:w:p2".to_owned()),
            ]),
            project_lanes: BTreeMap::from([("p1".to_owned(), 2), ("p2".to_owned(), 1)]),
        };
        let report = evaluate(input);
        assert_eq!(report.ready_buffer_deficit.value, Some(5));
        assert_eq!(
            report
                .projects
                .iter()
                .map(|project| project.need)
                .sum::<u32>(),
            5
        );
        assert!(report.complete);
    }

    #[test]
    fn missing_host_duty_keeps_known_host_deficit_with_partial_basis() {
        let host = |name: &str, duty: Evidence<f64>| HostInput {
            host: name.to_owned(),
            sustainable_slots: Evidence::available(4, format!("config.{name}.build_slots"), 1.0),
            lane_capacity: Evidence::available(8, "ix_board_config.lane_capacity", 1.0),
            build_slots_busy: Evidence::unavailable("ix_build_running", "series_missing", None),
            build_slots_configured: Evidence::unavailable(
                "ix_board_config:fleet.capacity_limits.host-a.build_slots",
                "series_missing",
                None,
            ),
            duty,
            active_lanes: 2,
            supplied_lanes: 0,
            unsupplied_lanes: 2,
            assignment_evidence_available: true,
            stale_host: false,
            no_engaged_lanes: false,
        };
        let report = evaluate(SaturationInput {
            observed_at_ms: 1_000,
            window_secs: 3_600,
            queue_depth: 2,
            hosts: vec![
                host("host-a", Evidence::available(1.0, "watcher", 1.0)),
                host(
                    "host-c",
                    Evidence::unavailable("watcher", "no_lane_with_usable_watcher_coverage", None),
                ),
            ],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 1)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::from([("qsl".to_owned(), "host-a:factory:minder".to_owned())]),
            project_lanes: BTreeMap::from([("QSL".to_owned(), 2)]),
        });
        assert!(!report.complete);
        assert_eq!(report.ready_buffer_deficit.value, Some(7));
        assert_eq!(
            report.ready_buffer_deficit.source,
            "fleet.capacity.known_hosts_only"
        );
        assert_eq!(
            report.ready_buffer_deficit.reason.as_deref(),
            Some("partial_deficit_from_hosts_with_usable_supply_and_duty")
        );
        assert_eq!(
            report.projects[0].planner.as_deref(),
            Some("host-a:factory:minder")
        );
    }

    #[trace("FR-041-AC-9")]
    #[test]
    fn host_without_current_reachable_lanes_does_not_block_other_hosts() {
        let report = evaluate(SaturationInput {
            observed_at_ms: 1_000,
            window_secs: 3_600,
            queue_depth: 2,
            hosts: vec![
                HostInput {
                    host: "stale".to_owned(),
                    sustainable_slots: Evidence::available(0, "stale_registry_lease", 1.0),
                    lane_capacity: Evidence::available(0, "stale_registry_lease", 1.0),
                    build_slots_busy: Evidence::unavailable("broker", "missing", None),
                    build_slots_configured: Evidence::unavailable("broker", "missing", None),
                    duty: Evidence::unavailable("watcher", "no_current_reachable_lanes", None),
                    active_lanes: 0,
                    supplied_lanes: 0,
                    unsupplied_lanes: 0,
                    assignment_evidence_available: true,
                    stale_host: true,
                    no_engaged_lanes: false,
                },
                HostInput {
                    host: "host-a".to_owned(),
                    sustainable_slots: Evidence::available(2, "config.host-a.build_slots", 1.0),
                    lane_capacity: Evidence::available(4, "ix_board_config.lane_capacity", 1.0),
                    build_slots_busy: Evidence::unavailable("broker", "missing", None),
                    build_slots_configured: Evidence::unavailable("broker", "missing", None),
                    duty: Evidence::available(1.0, "watcher", 1.0),
                    active_lanes: 1,
                    supplied_lanes: 0,
                    unsupplied_lanes: 1,
                    assignment_evidence_available: true,
                    stale_host: false,
                    no_engaged_lanes: false,
                },
            ],
            project_ready: Some(BTreeMap::from([("QSL".to_owned(), 0)])),
            queued_behind_first: Some(0),
            planners: BTreeMap::from([("qsl".to_owned(), "host-a:factory:minder".to_owned())]),
            project_lanes: BTreeMap::from([("QSL".to_owned(), 1)]),
        });
        assert!(report.complete);
        assert_eq!(report.ready_buffer_deficit.value, Some(4));
        assert_eq!(
            report.hosts[0].lanes_needed.reason.as_deref(),
            Some("no_current_reachable_lanes")
        );
        assert_eq!(report.hosts[0].sustainable_slots.value, Some(0));
        assert_eq!(report.hosts[0].lane_capacity.value, Some(0));
    }

    /// Canned compiler vectors keyed by a substring of the query.
    struct CompilePrometheus(Vec<(&'static str, &'static str)>);

    impl PromQuery for CompilePrometheus {
        fn query(&self, expression: &str) -> Result<String, SourceError> {
            let rows = self
                .0
                .iter()
                .find(|(key, _)| expression.contains(key))
                .map_or("", |(_, rows)| rows);
            Ok(format!(
                r#"{{"status":"success","data":{{"result":[{rows}]}}}}"#
            ))
        }
    }

    #[trace("FR-041-AC-5")]
    #[test]
    fn only_a_read_duty_with_no_engaged_lane_marks_a_host_idle() {
        assert!(host_has_no_engaged_lane(true, &[], 3_600, 30));
        // No Prometheus source: duty is unavailable for that reason, not for idle lanes.
        assert!(!host_has_no_engaged_lane(false, &[], 3_600, 30));
        assert!(!host_has_no_engaged_lane(true, &[], 0, 30));
        assert!(!host_has_no_engaged_lane(
            true,
            &["host-a:qsl:one".to_owned()],
            3_600,
            30
        ));
    }

    #[trace("FR-041-AC-5")]
    #[test]
    fn duty_separates_no_engaged_lane_from_an_invalid_window() {
        let source = CompilePrometheus(Vec::new());
        let lanes = ["host-a:qsl:one".to_owned()];
        assert_eq!(
            live_duty(&source, "host-a", &[], 3_600, 30)
                .reason
                .as_deref(),
            Some("no_engaged_lane")
        );
        assert_eq!(
            live_duty(&source, "host-a", &[], 0, 30).reason.as_deref(),
            Some("invalid_window")
        );
        assert_eq!(
            live_duty(&source, "host-a", &lanes, 3_600, 0)
                .reason
                .as_deref(),
            Some("invalid_window")
        );
    }

    #[trace("FR-041-AC-5")]
    #[test]
    fn duty_averages_compile_time_over_the_engine_engaged_lanes_only() {
        let source = CompilePrometheus(vec![
            (
                "increase(",
                r#"{"metric":{"host":"host-a","lane":"host-a:w:one"},"value":[1,"1800"]},{"metric":{"host":"host-a","lane":"host-a:w:idle"},"value":[1,"3600"]}"#,
            ),
            (
                "count_over_time(",
                r#"{"metric":{"host":"host-a","lane":"host-a:w:one"},"value":[1,"120"]},{"metric":{"host":"host-a","lane":"host-a:w:idle"},"value":[1,"120"]}"#,
            ),
        ]);
        // `idle` is not engaged; `two` has no compiler series and built nothing.
        let lanes = ["host-a:w:one".to_owned(), "host-a:w:two".to_owned()];
        let duty = live_duty(&source, "host-a", &lanes, 3_600, 30);
        assert_eq!(duty.value, Some(0.25));
        assert!(live_duty(&source, "host-a", &[], 3_600, 30).value.is_none());
    }

    #[trace("FR-041-AC-15")]
    #[test]
    fn drain_is_done_when_the_engine_class_is_not_working_and_nothing_compiled() {
        use crate::fleet::classify::ClassKind;
        let quiet = CompilePrometheus(Vec::new());
        let building = CompilePrometheus(vec![("increase(", r#"{"metric":{},"value":[1,"5"]}"#)]);
        let lane = "host-a:w:build";
        let done =
            |query: &dyn PromQuery, class| live_drain_done(query, "host-a", lane, class, 300);
        assert_eq!(done(&quiet, Some(ClassKind::Idle)).value, Some(true));
        assert_eq!(done(&quiet, Some(ClassKind::Working)).value, Some(false));
        assert_eq!(done(&building, Some(ClassKind::Idle)).value, Some(false));
        assert_eq!(done(&quiet, Some(ClassKind::Unknown)).value, None);
        assert_eq!(done(&quiet, None).value, None);
    }
}
