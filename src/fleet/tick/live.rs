// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The live `fleet tick` run: `fleet status` evidence, the FR-072 lists through relay-core, one
//! ledger commit.

use super::{ReadyWork, StandingOrders, TickFacts, TickOutput, TickSettings, TickSources, Unread};
use crate::fleet::ledger::{self, Ledger, TickCommit};
use crate::fleet::{
    Coverage, FleetConfig, FleetError, FleetReport, RelaySnapshot, SeriesSource, SourceError,
    Sources, live, status_report,
};
use ix_trace_rs::implements;
use relay_core::Relay;
use relay_core::config::{CoreFlags, load_core};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The sources a live tick reads. The busy map comes from the same bounded host-series reads as
/// `fleet status`; each other unwired source reports why it is unread.
struct LiveSources {
    timeout: Duration,
    /// When the tick's source deadline passes; reads that run longer are discarded, so they stop
    /// at it instead.
    deadline: Instant,
    config: FleetConfig,
    settings: super::TickSettings,
    host_busy: BTreeMap<String, f64>,
    lanes: Vec<(String, String)>,
    classes: BTreeMap<String, crate::fleet::classify::ClassKind>,
    host_lane_counts: BTreeMap<String, u32>,
    /// The engine report this tick already built; saturation evaluates it instead of re-running
    /// the engine.
    report: Arc<FleetReport>,
    /// The relay snapshot `report` was built from, for registry-lease evidence.
    leases: Option<RelaySnapshot>,
    /// GitHub pull-request facts, read once per tick for every reader that needs them.
    github: Arc<crate::fleet::github::PullRequestReads>,
}

fn live_sources(
    report: &FleetReport,
    leases: Option<RelaySnapshot>,
    config: &FleetConfig,
    settings: &super::TickSettings,
) -> LiveSources {
    LiveSources {
        timeout: config.host_timeout,
        deadline: Instant::now() + config.host_timeout,
        config: config.clone(),
        settings: settings.clone(),
        host_busy: report.host_busy.clone(),
        lanes: report
            .rows
            .iter()
            .map(|row| (row.host.to_lowercase(), row.lane.to_lowercase()))
            .collect(),
        classes: report
            .rows
            .iter()
            .map(|row| (row.lane.to_lowercase(), row.class))
            .collect(),
        host_lane_counts: report
            .hosts
            .iter()
            .map(|host| {
                (
                    host.host.to_lowercase(),
                    u32::try_from(host.lanes).unwrap_or(u32::MAX),
                )
            })
            .collect(),
        report: Arc::new(report.clone()),
        leases,
        github: Arc::new(crate::fleet::github::PullRequestReads::live(
            config.host_timeout,
        )),
    }
}

impl LiveSources {
    /// Hosts with lanes in the relay registry.
    fn hosts(&self) -> Vec<String> {
        self.host_lane_counts.keys().cloned().collect()
    }

    /// A Prometheus client for one source read. All its requests share half the source budget, so
    /// a stalled Prometheus turns the rest of the reads into unavailable samples and leaves the
    /// other half for the source's non-Prometheus reads, before the source deadline drops every
    /// host's samples.
    fn prometheus(&self, url: &str) -> Result<DeadlinePrometheus, SourceError> {
        DeadlinePrometheus::new(url, Instant::now() + self.timeout / 2)
    }
}

/// Prometheus over [`live::PromHttp`] where every request is bounded by the time left until one
/// shared deadline; once it passes, requests fail at once.
struct DeadlinePrometheus {
    base: String,
    deadline: Instant,
}

impl DeadlinePrometheus {
    fn new(base: &str, deadline: Instant) -> Result<Self, SourceError> {
        live::PromHttp::new(base, Duration::from_secs(1))?;
        Ok(Self {
            base: base.to_owned(),
            deadline,
        })
    }

    fn client(&self) -> Result<live::PromHttp, SourceError> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(SourceError(
                "prometheus: source deadline reached".to_owned(),
            ));
        }
        live::PromHttp::new(&self.base, left)
    }
}

impl live::PromQuery for DeadlinePrometheus {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        self.client()?.query(expr)
    }

    fn query_at(&self, expr: &str, timestamp_ms: i64) -> Result<String, SourceError> {
        self.client()?.query_at(expr, timestamp_ms)
    }

    fn budget(&self) -> Option<Duration> {
        Some(self.deadline.saturating_duration_since(Instant::now()))
    }

    fn query_within(&self, expr: &str, limit: Duration) -> Result<String, SourceError> {
        self.client()?.query_within(expr, limit)
    }
}

impl TickSources for LiveSources {
    #[implements("FR-038-AC-35")]
    fn assignments(&self) -> Result<super::AssignmentRead, Unread> {
        let failed = |e: String| Unread::Failed(SourceError(e));
        let mut relay = connect(self.timeout).map_err(failed)?;
        let store = crate::fleet::lane_scope::ScopeStore::configured().map_err(failed)?;
        let read = crate::fleet::lane_scope::read_isolated(&mut relay, &store, self.timeout)
            .map_err(failed)?;
        let mut lists = crate::fleet::lane_scope::ticket_lists(&read.scopes);
        lists.retain(|lane, _| self.config.on_roster(lane));
        let mut unread = read.unread;
        unread.retain(|lane, _| self.config.on_roster(lane));
        Ok(super::AssignmentRead { lists, unread })
    }

    fn host_busy(&self) -> Result<BTreeMap<String, f64>, Unread> {
        Ok(self.host_busy.clone())
    }

    #[implements("FR-038-AC-5")]
    fn lane_prs(&self) -> Result<super::LanePrRead, Unread> {
        let read = super::pr::read_live(self.timeout, &self.config, &self.lanes, &self.github)
            .map_err(|error| Unread::Failed(SourceError(error)))?;
        Ok(super::LanePrRead {
            items: read.items,
            unavailable: read
                .unavailable
                .into_iter()
                .map(|unavailable| super::LanePrUnavailable {
                    lane: unavailable.lane,
                    ticket: unavailable.ticket,
                    pr: unavailable.pr,
                    source_basis: unavailable.source_basis,
                    reason: unavailable.reason,
                })
                .collect(),
            available_from_ms: read.available_from_ms,
        })
    }

    fn ready_work(&self) -> Result<ReadyWork, Unread> {
        Err(Unread::Unwired("SWM-212"))
    }

    #[implements("FR-041-AC-5")]
    #[implements("FR-041-AC-24", "FR-038-AC-34")]
    fn need_ready_tickets(&self) -> Result<super::NeedReadyTicketsRead, Unread> {
        // Outside the ready queue nobody asks a planner for tickets. A complete empty read also
        // resolves any open request left from an earlier mode.
        if !self.config.assignment.is_ready_queue() {
            return Ok(super::NeedReadyTicketsRead {
                projects: Vec::new(),
                complete: true,
                unavailable: Vec::new(),
            });
        }
        if self.config.saturation_projects.is_empty() {
            return Err(Unread::Failed(SourceError(
                "fleet.saturation_projects is empty".to_owned(),
            )));
        }
        let report = crate::fleet::saturation::read_with_report(
            &self.config,
            &self.settings,
            &self.report,
            self.leases.as_ref(),
            Some(self.deadline),
        )
        .map_err(|error| Unread::Failed(SourceError(error.to_string())))?;
        let mut needs = Vec::new();
        for project in report.projects.iter().filter(|project| project.need > 0) {
            let Some(planner) = project.planner.as_deref() else {
                continue;
            };
            needs.push(super::NeedReadyTickets {
                project: project.project.clone(),
                planner: planner.to_owned(),
                need: project.need,
                ready: project.ready,
                lanes: project.lanes,
            });
        }
        Ok(super::NeedReadyTicketsRead {
            projects: needs,
            complete: report.complete,
            unavailable: need_ready_unavailable(&report),
        })
    }

    #[implements("FR-041-AC-16")]
    fn capacity_throttle_samples(
        &self,
        at_ms: i64,
        interval_secs: u64,
    ) -> Vec<super::CapacityThrottleSample> {
        let prometheus = self
            .config
            .prometheus_url
            .as_deref()
            .map(|url| self.prometheus(url));
        per_host_concurrently(&self.hosts(), |host| {
            let evidence = match prometheus.as_ref() {
                Some(Ok(query)) => crate::fleet::saturation::live_admission_blocked_share(
                    query,
                    host,
                    interval_secs,
                    self.config.push_interval.as_secs(),
                ),
                Some(Err(error)) => crate::fleet::saturation::Evidence::unavailable(
                    "prometheus.ix_build_admission_blocked_seconds_total",
                    error.to_string(),
                    None,
                ),
                None => crate::fleet::saturation::Evidence::unavailable(
                    "prometheus.ix_build_admission_blocked_seconds_total",
                    "prometheus_url_unconfigured",
                    None,
                ),
            };
            super::CapacityThrottleSample {
                host: host.to_lowercase(),
                at_ms,
                interval_secs,
                share: evidence.value,
                coverage: evidence.coverage,
                unavailable_reason: evidence.reason,
            }
        })
    }

    #[implements("FR-041-AC-15")]
    fn drain_done(&self) -> Result<Vec<super::DrainDoneSample>, Unread> {
        let path = ledger::resolve_path(&self.config)
            .map_err(|error| Unread::Failed(SourceError(error.to_string())))?;
        let history = ledger::capacity::status(&path)
            .map_err(|error| Unread::Failed(SourceError(error.to_string())))?;
        let open_drains = history
            .hosts
            .iter()
            .flat_map(|host| {
                host.draining_lanes
                    .iter()
                    .map(|lane| (host.host.to_lowercase(), lane.to_lowercase()))
            })
            .collect::<Vec<_>>();
        if open_drains.is_empty() {
            return Ok(Vec::new());
        }
        let mut completed = Vec::new();
        let mut current_drains = Vec::new();
        for (host, lane) in open_drains {
            if !self
                .lanes
                .iter()
                .any(|current| current == &(host.clone(), lane.clone()))
            {
                completed.push(super::DrainDoneSample {
                    host,
                    lane,
                    source_basis: "relay_lane_assignment_disappeared".to_owned(),
                    lane_lost: true,
                });
                continue;
            }
            current_drains.push((host, lane));
        }
        let Some(url) = self.config.prometheus_url.as_deref() else {
            return Ok(completed);
        };
        let query = self
            .prometheus(url)
            .map_err(|error| Unread::Failed(SourceError(error.to_string())))?;
        for (host, lane) in current_drains {
            let evidence = crate::fleet::saturation::live_drain_done(
                &query,
                &host,
                &lane,
                self.classes.get(&lane.to_lowercase()).copied(),
                self.settings.drain_build_window.as_secs(),
            );
            match evidence.value {
                Some(true) => completed.push(super::DrainDoneSample {
                    host,
                    lane,
                    source_basis: format!(
                        "fleet_engine.lane_class;increase(ix_fleet_lane_compile_seconds_total[{}s])",
                        self.settings.drain_build_window.as_secs()
                    ),
                    lane_lost: false,
                }),
                Some(false) => {}
                None => {}
            }
        }
        Ok(completed)
    }

    fn host_output_samples(&self, at_ms: i64) -> Vec<super::HostOutputSample> {
        use crate::fleet::capacity::{LiveMeasurementSource, MeasurementSource, WindowRequest};
        let prometheus = self
            .config
            .prometheus_url
            .as_deref()
            .and_then(|url| self.prometheus(url).ok());
        let source = LiveMeasurementSource {
            config: &self.config,
            github: Some(&self.github),
            deadline: Some(self.deadline),
            prometheus: prometheus
                .as_ref()
                .map(|query| query as &dyn live::PromQuery),
        };
        let start_ms = at_ms.saturating_sub(3_600_000);
        let sample = |host: &String| {
            let host = host.to_lowercase();
            let lanes = self.host_lane_counts.get(&host).copied();
            let request = WindowRequest {
                host: host.clone(),
                lanes: lanes.unwrap_or(0),
                start_ms,
                end_ms: at_ms,
                rampup_end_ms: start_ms,
            };
            let measured = source.measure(&request).ok();
            let basis = measured.as_ref().map_or_else(
                || {
                    serde_json::json!({
                        "tickets_closed": {"availability":"unavailable", "reason":"measurement_failed"},
                        "prs_merged": {"availability":"unavailable", "reason":"measurement_failed"},
                        "commits_pushed": {"availability":"unavailable", "reason":"measurement_failed"}
                    })
                },
                |measurement| {
                    serde_json::json!({
                        "tickets_closed": measurement.tickets_closed,
                        "prs_merged": measurement.prs_merged,
                        "commits_pushed": measurement.commits_pushed
                    })
                },
            );
            super::HostOutputSample {
                host,
                at_ms,
                lanes,
                tickets_closed: measured.as_ref().and_then(|m| m.tickets_closed.value),
                prs_merged: measured.as_ref().and_then(|m| m.prs_merged.value),
                commits_pushed: measured.as_ref().and_then(|m| m.commits_pushed.value),
                source_basis: basis.to_string(),
            }
        };
        // Each host's window reads Linear and GitHub on its own; measure hosts concurrently so the
        // source finishes in the slowest host's time, not the sum.
        per_host_concurrently(&self.hosts(), sample)
    }

    #[implements("FR-041-AC-16")]
    fn overload_events(&self, at_ms: i64) -> Vec<super::OverloadEventSample> {
        let prometheus = self
            .config
            .prometheus_url
            .as_deref()
            .and_then(|url| self.prometheus(url).ok());
        overload_samples(
            &crate::fleet::capacity::LiveMeasurementSource {
                config: &self.config,
                github: None,
                deadline: None,
                prometheus: prometheus
                    .as_ref()
                    .map(|query| query as &dyn live::PromQuery),
            },
            &self.hosts(),
            at_ms,
        )
    }
}

/// Source gaps behind an incomplete ready-buffer deficit. A host with no WORKING or WAITING lane
/// has no duty by definition, and a host whose engaged lanes compiled nothing has duty 0, so
/// neither host's missing demand is a source gap.
#[implements("FR-041-AC-5")]
fn need_ready_unavailable(report: &crate::fleet::saturation::SaturationReport) -> Vec<String> {
    if report.complete {
        return Vec::new();
    }
    let mut reasons = report
        .hosts
        .iter()
        .filter(|host| !host.no_engaged_lanes && !host.zero_duty)
        .filter_map(|host| {
            host.lanes_needed
                .reason
                .as_ref()
                .map(|reason| format!("host {} duty/supply unavailable: {reason}", host.host))
        })
        .collect::<Vec<_>>();
    reasons.extend(
        report
            .projects
            .iter()
            .filter(|project| project.need > 0 && project.planner.is_none())
            .map(|project| {
                format!(
                    "project {} has ready deficit {} but no configured planner",
                    project.project, project.need
                )
            }),
    );
    // Only the idle hosts' own missing demand is left out; any other incompleteness is a gap.
    if reasons.is_empty() && !report.complete_apart_from_idle_hosts {
        reasons.push("saturation inputs incomplete; known host deficits only".to_owned());
    }
    reasons
}

/// Overload events from each host's memory and thermal headroom over the last five minutes. Only
/// the headroom series are read; output, PR and Linear sources play no part in overload.
#[implements("FR-041-AC-16")]
fn overload_samples(
    source: &crate::fleet::capacity::LiveMeasurementSource<'_>,
    hosts: &[String],
    at_ms: i64,
) -> Vec<super::OverloadEventSample> {
    let start_ms = at_ms.saturating_sub(300_000);
    per_host_concurrently(hosts, |host| {
        let host = host.to_lowercase();
        let request = crate::fleet::capacity::WindowRequest {
            host: host.clone(),
            lanes: 0,
            start_ms,
            end_ms: at_ms,
            rampup_end_ms: start_ms,
        };
        let mut events = Vec::new();
        let Ok(headroom) = source.headroom(&request) else {
            return events;
        };
        for (observation, cause, limit) in [
            (
                &headroom.memory,
                "memory_below_reserve",
                "memory_reserve_bytes",
            ),
            (
                &headroom.thermal,
                "thermal_limit_breach",
                "thermal_limit_celsius",
            ),
        ] {
            if let Some(value) = observation.value {
                events.push(super::OverloadEventSample {
                    host: host.clone(),
                    cause: cause.to_owned(),
                    active: value < 0.0,
                    source_basis: format!(
                        "{};fleet.capacity_limits.{host}.{limit}",
                        observation.source
                    ),
                });
            }
        }
        events
    })
    .into_iter()
    .flatten()
    .collect()
}

/// Reads each host on its own thread, so a source finishes in the slowest host's time rather than
/// the sum. A reader that panics panics the source, which the bounded read lists as unavailable.
fn per_host_concurrently<T: Send>(hosts: &[String], read: impl Fn(&String) -> T + Sync) -> Vec<T> {
    std::thread::scope(|scope| {
        let readers: Vec<_> = hosts
            .iter()
            .map(|host| scope.spawn(|| read(host)))
            .collect();
        readers
            .into_iter()
            .map(|reader| {
                reader
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

fn connect(timeout: Duration) -> Result<Relay, String> {
    let settings = load_core(CoreFlags::default()).map_err(|e| e.to_string())?;
    Ok(Relay::connect(&settings.url.value, timeout)
        .map_err(|e| format!("relay connect: {e}"))?
        .with_prefix(settings.prefix.value.clone()))
}

fn host_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// The `(team, job id)` pairs of the current cadence manifest for `program` (every job when no
/// program is configured). A manifest that does not exist has no jobs.
#[implements("FR-038-AC-28")]
fn cadence_jobs(program: Option<&str>) -> Result<Vec<crate::cadence::Job>, String> {
    let path = crate::cadence::manifest_path(None).map_err(|error| error.to_string())?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let programs = crate::program_registry::Programs::load().map_err(|error| error.to_string())?;
    let manifest =
        crate::cadence::load_manifest_from(&path, &programs).map_err(|error| error.to_string())?;
    Ok(manifest
        .jobs
        .into_iter()
        .filter(|job| program.is_none_or(|program| job.program.eq_ignore_ascii_case(program)))
        .collect())
}

/// Runs one tick against the live relay and commits it.
///
/// # Errors
///
/// A refused configuration, a relay that cannot be read, or a ledger failure; no tick is
/// committed then.
#[implements("FR-038-AC-24")]
pub fn run(file: Option<&toml::Value>, session: Option<&str>) -> Result<TickOutput, FleetError> {
    run_with_timeout(file, session, None, DEFAULT_TIMEOUT)
}

/// The default command deadline: the engine and the fact sources each get the default 20-second
/// host budget, plus the commit reserve.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(45);

/// The time a tick keeps for its commit: relay sends, the observed ticket read and the ledger write.
const COMMIT_RESERVE: Duration = Duration::from_secs(5);

/// How a tick spends its command deadline. The engine keeps the configured host budget, as
/// `fleet status` does; the fact sources share what the engine leaves, less the commit reserve;
/// the commit gets the rest.
#[derive(Clone, Copy, Debug)]
struct TickBudget {
    started: Instant,
    timeout: Duration,
    host_timeout: Duration,
}

impl TickBudget {
    /// The host budget the engine runs with: the configured one, never cut by the deadline.
    #[implements("FR-038-AC-25")]
    fn engine(&self) -> Duration {
        self.host_timeout
    }

    fn remaining(&self, now: Instant) -> Duration {
        self.timeout
            .saturating_sub(now.saturating_duration_since(self.started))
    }

    /// The shared deadline of the fact sources that start at `now`.
    #[implements("FR-038-AC-25")]
    fn sources(&self, now: Instant) -> Duration {
        self.remaining(now)
            .saturating_sub(COMMIT_RESERVE.min(self.timeout / 2))
            .max(Duration::from_millis(1))
    }

    /// The relay budget of a commit that starts at `now`.
    #[implements("FR-038-AC-25")]
    fn commit(&self, now: Instant) -> Duration {
        self.remaining(now)
            .min(self.host_timeout)
            .max(Duration::from_millis(1))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AssignmentState {
    Terminal,
    Pending,
    Actionable,
}

/// Resolve membership, closure and coding readiness from a single cached snapshot.
#[implements("FR-038-AC-26", "FR-038-AC-30")]
fn assignment_states(
    scope: &crate::work_scope::Scope,
    snapshot: &crate::WorkspaceSnapshot,
    now_ms: i64,
) -> Result<BTreeMap<String, AssignmentState>, String> {
    let age = now_ms.saturating_sub(snapshot.fetched_at.saturating_mul(1_000));
    if !(0..=crate::CACHE_TTL_SECONDS * 1_000).contains(&age) {
        return Err(format!(
            "stale or future assignment snapshot (age_ms={age})"
        ));
    }
    let members = scope.members(snapshot);
    let delivery = crate::delivery_queue(snapshot, &members)?;
    let mut states = BTreeMap::new();
    for issue in &snapshot.issues {
        let key = issue.identifier.to_ascii_uppercase();
        if !members.contains(&key) {
            continue;
        }
        let state = if !crate::issue_is_open(issue) {
            AssignmentState::Terminal
        } else if delivery.actionable.contains(&key) {
            AssignmentState::Actionable
        } else {
            AssignmentState::Pending
        };
        states.insert(key, state);
    }
    Ok(states)
}

/// The cached tracker snapshot, refreshed once within the tick's budget (at most 7 s) when it
/// is absent or older than the cache TTL. A failed refresh keeps the cached one, which the
/// decision then refuses as stale.
#[implements("FR-038-AC-26")]
fn refreshed_snapshot(
    service: &mut crate::ReadService<crate::LinearGraphQlSource>,
    now_ms: i64,
    budget: Duration,
) -> Result<crate::WorkspaceSnapshot, String> {
    let cached = service
        .cached_workspace_snapshot()
        .map_err(|error| error.to_string())
        .and_then(|snapshot| snapshot.ok_or_else(|| "no cached assignment snapshot".to_owned()));
    let current = cached.as_ref().is_ok_and(|snapshot| {
        (0..=crate::CACHE_TTL_SECONDS)
            .contains(&(now_ms / 1000).saturating_sub(snapshot.fetched_at))
    });
    if current || budget.is_zero() {
        return cached;
    }
    let policy = crate::ReadPolicy {
        max_age: Duration::from_secs(u64::try_from(crate::CACHE_TTL_SECONDS).unwrap_or(300)),
        deadline: budget.min(Duration::from_secs(7)),
    };
    service.workspace_snapshot_bounded(&policy).or(cached)
}

#[implements("FR-038-AC-26", "FR-059-AC-3", "FR-059-AC-6")]
fn cached_assignment_states(
    scope: Option<&crate::program_review::ProgramScope>,
    now_ms: i64,
    report: &mut FleetReport,
    budget: Duration,
) -> Result<BTreeMap<String, AssignmentState>, String> {
    let scope = scope.ok_or("program scope unavailable")?;
    let snapshot = crate::LinearGraphQlSource::from_env()
        .and_then(crate::ReadService::open_default)
        .map_err(|error| error.to_string())
        .and_then(|mut service| refreshed_snapshot(&mut service, now_ms, budget));
    // The tick refreshes the PR head records its decisions read, before deciding.
    if let Ok(snapshot) = snapshot.as_ref() {
        crate::lead::prefetch_program(scope, snapshot, now_ms, Instant::now() + budget);
    }
    crate::fleet::signals::annotate(
        report,
        scope,
        snapshot.as_ref().ok(),
        budget,
        crate::lead::Freshness::Decision,
    );
    let snapshot = snapshot?;
    assignment_states(
        scope.scope.as_ref().ok_or("program scope unavailable")?,
        &snapshot,
        now_ms,
    )
}

#[implements("FR-038-AC-20", "FR-038-AC-26", "FR-038-AC-30", "FR-059-AC-5")]
fn reconcile_assignments(
    facts: &mut TickFacts,
    report: &mut FleetReport,
    states: Result<BTreeMap<String, AssignmentState>, String>,
) {
    // A lane whose scope record did not decode is absent from the list read; it is unknown.
    // The report's own scope read may name a lane the assignment read did not.
    facts.assignment_unread.extend(
        report
            .defects
            .iter()
            .filter(|defect| defect.source == "relay.lane_scope")
            .filter_map(|defect| defect.lane.as_ref())
            .map(|lane| lane.to_lowercase()),
    );
    let Some(assignments) = &facts.assignments else {
        return;
    };
    let mut progress = BTreeMap::new();
    let mut defects = Vec::new();
    for row in &report.rows {
        let key = row.lane.to_lowercase();
        let Some(tickets) = assignments.get(&key).filter(|list| !list.is_empty()) else {
            continue;
        };
        let mut lane = super::AssignmentProgress::default();
        let result = tickets.iter().enumerate().try_for_each(|(index, ticket)| {
            let members = states.as_ref().map_err(Clone::clone)?;
            match members.get(&ticket.to_ascii_uppercase()) {
                Some(AssignmentState::Actionable) => {
                    lane.remaining += 1;
                    if row.activity.as_ref().is_none_or(|a| {
                        a.signals
                            .next_duty()
                            .is_some_and(|(selected, _)| ticket.eq_ignore_ascii_case(selected))
                    }) {
                        lane.next_position.get_or_insert(index);
                    }
                }
                Some(AssignmentState::Pending) => lane.remaining += 1,
                Some(AssignmentState::Terminal) => {}
                None => return Err(format!("{ticket} missing or outside program scope")),
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                progress.insert(key, lane);
            }
            Err(reason) if row.class == crate::fleet::ClassKind::Idle => {
                defects.push((row.lane.clone(), reason));
            }
            Err(_) => {}
        }
    }
    facts.assignment_progress = Some(progress);
    for (lane, reason) in defects {
        report.add_unreadable_lane_source("tick.assignment_states", &lane, reason);
    }
}

/// Run a tick within `timeout`. The engine runs with the configured host budget; the fact sources
/// and the commit share what remains (see [`TickBudget`]). The CLI process supervisor also bounds
/// library calls and the final commit.
#[implements("FR-038-AC-25")]
#[implements("FR-038-AC-26", "FR-059-AC-3")]
pub fn run_with_timeout(
    file: Option<&toml::Value>,
    session: Option<&str>,
    program: Option<&str>,
    timeout: Duration,
) -> Result<TickOutput, FleetError> {
    run_with_recovery(file, session, program, timeout, None, None)
}

/// Run the regular tick, optionally reconciling idle leads in an explicit program.
///
/// # Errors
/// Returns a tick error for missing program, invalid configuration or failure to commit, and
/// refuses a caller that is not the program's minder or a `fleet_tick` cadence job (see
/// [`super::admit`]) before any source is read or the ledger is opened.
#[implements("FR-038-AC-25", "FR-038-AC-26", "FR-058-AC-3")]
#[implements("FR-038-AC-31", "FR-038-AC-32", "FR-039-AC-14")]
pub fn run_with_recovery(
    file: Option<&toml::Value>,
    session: Option<&str>,
    program: Option<&str>,
    timeout: Duration,
    recovery: Option<super::RecoveryMode>,
    scheduled_job: Option<&str>,
) -> Result<TickOutput, FleetError> {
    if recovery.is_some() && program.is_none() {
        return Err(FleetError::Config(
            "recovery requires an explicit program".into(),
        ));
    }
    let started = Instant::now();
    let (mut config, selected) = FleetConfig::for_program(
        file,
        std::env::var("IX_PROMETHEUS_URL").ok(),
        program,
        crate::fleet::WhenRelayUnreachable::Refuse,
    )?;
    let jobs = cadence_jobs(config.program.as_deref());
    config.cadence_jobs = jobs.as_ref().map_err(Clone::clone).map(|jobs| {
        jobs.iter()
            .map(|job| (job.team.clone(), job.id.clone()))
            .collect()
    });
    let tick_jobs = jobs.map(|jobs| {
        jobs.into_iter()
            .filter(|job| job.kind == crate::cadence::JobKind::FleetTick)
            .map(|job| job.id)
            .collect::<Vec<_>>()
    });
    let budget = TickBudget {
        started,
        timeout,
        host_timeout: config.host_timeout,
    };
    config.host_timeout = budget.engine();
    let mut settings = TickSettings::from_toml(file)?;
    if let Some(selected) = &selected {
        settings.apply_program(selected);
    }
    // The caller is checked before any source is read or the ledger is opened.
    let caller = {
        let mut relay = connect(config.host_timeout).map_err(FleetError::Tick)?;
        let machine =
            relay_core::machine_name().map_err(|error| FleetError::Tick(error.to_string()))?;
        live::caller_identity(&mut relay, &machine)
    };
    let admission = super::caller::admit(&settings, &caller, session, scheduled_job, &tick_jobs)?;
    let series: Option<Arc<dyn SeriesSource>> = config.prometheus_url.as_ref().map(|url| {
        match live::PromHttp::new(url, config.host_timeout) {
            Ok(query) => Arc::new(live::PrometheusSeries { query }) as Arc<dyn SeriesSource>,
            Err(error) => Arc::new(live::UnavailablePrometheus(error.to_string())),
        }
    });
    let relay = live::read_relay(config.host_timeout);
    let role_observations = relay
        .as_ref()
        .ok()
        .map(|snapshot| snapshot.events.clone())
        .unwrap_or_default();
    let leases = relay.as_ref().ok().cloned();
    let sources = Sources {
        relay,
        series: series.clone(),
    };
    let mut report = status_report(&config, &sources, host_now_ms());
    if report.relay_unavailable || report.coverage() == Coverage::Failed {
        let why = report
            .defects
            .first()
            .map_or_else(|| "no lane could be read".to_owned(), |d| d.reason.clone());
        return Err(FleetError::Tick(why));
    }
    live::record_session_turn_page(&config, &settings, &role_observations, &mut report);
    let mut source_config = config.clone();
    let start = Instant::now();
    source_config.host_timeout = budget.sources(start);
    let now_ms = report.run_ms;
    let mut annotated = report.clone();
    let annotation_budget = source_config.host_timeout;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let states = cached_assignment_states(
            selected.as_ref().map(|program| program.scope()),
            now_ms,
            &mut annotated,
            annotation_budget,
        );
        let _ = tx.send((states, annotated));
    });
    let mut facts = TickFacts::read_bounded(
        Arc::new(live_sources(&report, leases, &source_config, &settings)),
        report.run_ms,
        config.tick_interval.as_secs(),
        source_config.host_timeout,
    );
    let states = rx
        .recv_timeout(source_config.host_timeout.saturating_sub(start.elapsed()))
        .map(|(states, annotated)| {
            report = annotated;
            states
        })
        .unwrap_or_else(|error| Err(format!("assignment snapshot unavailable: {error}")));
    reconcile_assignments(&mut facts, &mut report, states);
    if recovery == Some(super::RecoveryMode::Wake)
        && let Some(progress) = &mut facts.assignment_progress
    {
        // The recovery path owns prompts in this mode. A separate PushNextTicket
        // action would bypass the atomic claim during the same tick.
        for lane in progress.values_mut() {
            lane.next_position = None;
        }
    }
    config.host_timeout = budget.commit(Instant::now());
    let orders = StandingOrders::load(settings.standing_orders_path.as_deref());
    let mut bus = connect(config.host_timeout).map_err(FleetError::Tick)?;
    let session = admission.session.as_deref();
    let mut output = commit_with_sends(
        &config,
        &mut report,
        &TickInputs {
            settings: &settings,
            facts: &facts,
            orders: &orders,
            session,
        },
        &mut bus,
    )?;
    if let (Some(mode), Some(program)) = (recovery, program) {
        output.recovery = crate::lead::recovery::recover_rows(&report, program, None, mode);
        output.evidence_complete &= output.recovery.iter().all(|r| r.outcome != "UNKNOWN");
    }
    Ok(output)
}

/// The FR-037 observed ticket of each lane, read in one relay stream pass. Missing or unreadable
/// activity is kept unavailable and never treated as a successful push.
/// What a tick commits besides its report.
pub struct TickInputs<'a> {
    /// Tick settings.
    pub settings: &'a TickSettings,
    /// Facts from the other sources.
    pub facts: &'a TickFacts,
    /// Standing-order file state.
    pub orders: &'a StandingOrders,
    /// The session that ran the tick.
    pub session: Option<&'a str>,
}

/// Records the relay sends that answer open actions through the shared `fleet status` step, then
/// commits the tick.
///
/// # Errors
///
/// A ledger failure; no tick is committed then.
#[implements("FR-039-AC-13", "FR-037-AC-1", "FR-037-AC-2", "FR-038-AC-28")]
pub fn commit_with_sends(
    config: &FleetConfig,
    report: &mut crate::fleet::FleetReport,
    inputs: &TickInputs<'_>,
    bus: &mut impl crate::fleet::assign::AssignBus,
) -> Result<TickOutput, FleetError> {
    ledger::action_sends(config, inputs.settings, report, bus);
    let empty_assignments = BTreeMap::new();
    let observed = match crate::fleet::observed::read_states(
        config,
        report,
        inputs
            .facts
            .assignments
            .as_ref()
            .unwrap_or(&empty_assignments),
        bus,
    ) {
        Ok(observed) => observed,
        Err(error) => {
            report.add_unreadable_source(crate::fleet::UnscopedSource::RelayActivityRead, error);
            BTreeMap::new()
        }
    };
    let path = ledger::resolve_path(config).map_err(|e| FleetError::Ledger(e.to_string()))?;
    let mut ledger = Ledger::open(&path, config).map_err(|e| FleetError::Ledger(e.to_string()))?;
    match &config.cadence_jobs {
        Ok(jobs) => ledger
            .add_failed_cadence_runs(report, jobs)
            .map_err(|e| FleetError::Ledger(e.to_string()))?,
        Err(reason) => report.add_cadence_failure("manifest", reason.clone()),
    }
    ledger
        .commit_tick(&TickCommit {
            report,
            settings: inputs.settings,
            facts: inputs.facts,
            orders: inputs.orders,
            session: inputs.session,
            observed: &observed,
        })
        .map_err(|e| FleetError::Ledger(e.to_string()))
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
