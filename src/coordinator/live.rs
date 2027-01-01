// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Non-consuming live reads for a configured program, reusing fleet facts and ready ordering.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use relay_core::Relay;
use relay_core::config::{CoreFlags, load_core};
use relay_work_wire::LanePauseRecord;

use crate::fleet::observed::Observed;
use crate::fleet::pr_identity::contains_ticket;
use crate::fleet::{ClassKind, FleetConfig, FleetReport, Sources, live};
use crate::program_review::ProgramScope;
use crate::reconcile::InventoryRequest;
use crate::reconcile::{ReconcileEvidence, ReconcilePullRequest, RepositoryReads, TicketBranches};
use crate::{LinearGraphQlSource, ReadPolicy, ReadService, WorkflowStateType};

use super::{Binding, GuardError, Inventory, LaneObservation, Observation, Program};

#[implements("FR-054-AC-7", "FR-054-AC-12")]
pub(super) fn verified_registration<'a>(
    registrations: &'a [relay_core::Registration],
    address: &str,
    now_ms: i64,
) -> Option<&'a relay_core::Registration> {
    crate::relay_identity::verified_registration(registrations, address, now_ms)
}

#[implements("FR-054-AC-7", "FR-054-AC-12")]
pub(super) fn verified_coordinator_binding(
    entry: &Program,
    timeout: Duration,
) -> Result<Option<Binding>, GuardError> {
    let started = Instant::now();
    let mut relay = connect(timeout)?;
    let remaining = timeout.saturating_sub(started.elapsed());
    if remaining.is_zero() {
        return Ok(None);
    }
    relay
        .set_timeout(remaining)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let agents = relay
        .agents()
        .map_err(|error| GuardError::Source(error.to_string()))?;
    if !agents.skipped.is_empty() {
        return Ok(None);
    }
    let remaining = timeout.saturating_sub(started.elapsed());
    if remaining.is_zero() {
        return Ok(None);
    }
    relay
        .set_timeout(remaining)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let now = relay
        .lane_lists()
        .map_err(|error| GuardError::Source(error.to_string()))?
        .now_ms;
    if super::now_ms().abs_diff(now) > 120_000 {
        return Ok(None);
    }
    Ok(
        verified_registration(&agents.registrations, &entry.coordinator, now).and_then(
            |registration| {
                let ids = registration.verified_place()?.herdr_ids.as_ref()?;
                Some(Binding {
                    session_id: registration.session_id.as_ref()?.as_str().to_owned(),
                    pane: ids.pane.as_str().to_owned(),
                    verified_at_ms: ids.verified_at_ms,
                })
            },
        ),
    )
}

#[implements(
    "FR-054-AC-2",
    "FR-054-AC-4",
    "FR-054-AC-8",
    "FR-034-AC-47",
    "FR-059-AC-3"
)]
pub(super) fn collect(
    program: &str,
    entry: &Program,
    timeout: Duration,
) -> Result<Observation, GuardError> {
    let started = Instant::now();
    let scope = &*entry.scope;
    if !scope.program.eq_ignore_ascii_case(program)
        || scope.work_scope().refs.is_empty()
        || scope.lanes.is_empty()
    {
        return Err(GuardError::Configuration(
            "the program must set a scope (`scope set --program`) and list worker lanes (`program lane add`)".into(),
        ));
    }
    let lane_names: BTreeSet<String> = scope
        .lanes
        .iter()
        .map(|lane| lane.address.to_lowercase())
        .collect();
    if lane_names.len() != scope.lanes.len()
        || lane_names
            .iter()
            .any(|lane| !crate::relay_address::is_valid(lane) || lane == &entry.coordinator)
    {
        return Err(GuardError::Configuration(
            "worker lanes must be unique full addresses and exclude the coordinator".into(),
        ));
    }
    #[cfg(feature = "test-support")]
    if let Some(fixture) = test_source_fixture()? {
        let verified = verified_coordinator_binding(entry, timeout.min(Duration::from_secs(3)))?;
        let binding_matches = fixture
            .observation
            .binding
            .as_ref()
            .is_some_and(|candidate| {
                verified.as_ref().is_some_and(|binding| {
                    candidate.session_id == binding.session_id
                        && candidate.pane == binding.pane
                        && candidate.verified_at_ms == binding.verified_at_ms
                })
            });
        if fixture.observation.scope_revision != scope.report_revision()
            || fixture.observation.inventory.observed_ms
                != fixture.snapshot.fetched_at.saturating_mul(1000)
            || !binding_matches
            || fixture.observation.lanes.len() != lane_names.len()
            || fixture
                .observation
                .lanes
                .iter()
                .any(|lane| !lane_names.contains(&lane.lane.to_lowercase()))
        {
            return Err(GuardError::Source(
                "coordinator test fixture does not match the registered program or snapshot".into(),
            ));
        }
        return Ok(fixture.observation);
    }
    let settings =
        crate::settings_value().map_err(|error| GuardError::Configuration(error.to_string()))?;
    let mut config =
        FleetConfig::from_toml(settings.as_ref(), std::env::var("IX_PROMETHEUS_URL").ok())
            .map_err(|error| GuardError::Configuration(error.to_string()))?;
    config.host_timeout = config.host_timeout.min(timeout);
    // Ticket keys and the evaluated lanes come from this program's own program document, not the
    // fleet's program: the program's `lanes` is the only roster.
    config.team_keys = scope.linear_team.iter().cloned().collect();
    config.scope_lanes = Some(lane_names.iter().cloned().collect());
    let scoped_hosts: BTreeSet<String> = lane_names
        .iter()
        .filter_map(|lane| lane.split(':').next())
        .map(str::to_owned)
        .collect();
    config
        .activity
        .hosts
        .retain(|host, _| scoped_hosts.contains(&host.to_lowercase()));
    config
        .activity
        .linear_users
        .retain(|lane, _| lane_names.contains(&lane.to_lowercase()));
    let lane_list: Vec<String> = lane_names.iter().cloned().collect();
    let relay_snapshot = live::read_relay_selected(
        source_timeout(started, timeout, config.host_timeout)?,
        &lane_list,
    );
    timing("relay", started.elapsed());
    let relay_now = relay_snapshot
        .as_ref()
        .map_err(|error| GuardError::Source(error.to_string()))?
        .now_ms;
    let local_now = super::now_ms();
    if local_now.abs_diff(relay_now) > 120_000 {
        return Err(GuardError::Source(
            "relay/local clock skew exceeds two minutes".into(),
        ));
    }
    let mut relay = connect(source_timeout(started, timeout, config.host_timeout)?)?;
    relay
        .set_timeout(source_timeout(started, timeout, config.host_timeout)?)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let agents = relay
        .agents()
        .map_err(|error| GuardError::Source(format!("coordinator binding: {error}")))?;
    relay
        .set_timeout(source_timeout(started, timeout, config.host_timeout)?)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let lane_events = crate::fleet::assign::AssignBus::lane_events_for(&mut relay, &lane_list);
    let series: Option<Arc<dyn crate::fleet::SeriesSource>> =
        config.prometheus_url.as_ref().map(|url| {
            match live::PromHttp::new(url, config.host_timeout) {
                Ok(query) => Arc::new(live::PrometheusSeries { query })
                    as Arc<dyn crate::fleet::SeriesSource>,
                Err(error) => Arc::new(live::UnavailablePrometheus(error.to_string())),
            }
        });
    let pauses = relay_snapshot
        .as_ref()
        .map_or_else(|_| BTreeMap::new(), |snapshot| snapshot.lane_pauses.clone());
    let unread_scopes = unread_scopes(relay_snapshot.as_ref().ok());
    // Ownership comes only from the explicit ticket references of the lane scopes (FR-055).
    let scopes: Result<BTreeMap<String, crate::work_scope::Scope>, String> =
        match relay_snapshot.as_ref() {
            Ok(snapshot) => match snapshot.source_errors.get("relay.lane_scope") {
                Some(error) => Err(error.clone()),
                None => Ok(snapshot.lane_scopes.clone()),
            },
            Err(error) => Err(error.0.clone()),
        };
    let sources = Sources {
        relay: relay_snapshot,
        series,
    };
    let mut faults = BTreeMap::new();
    let bindings: Vec<_> = agents
        .registrations
        .iter()
        .filter(|registration| {
            registration
                .full_address()
                .is_some_and(|address| address.to_string().eq_ignore_ascii_case(&entry.coordinator))
        })
        .filter_map(|registration| {
            let ids = registration.verified_place()?.herdr_ids.as_ref()?;
            let session = registration.session_id.as_ref()?;
            if ids.is_stale(relay_now) || ids.session_id != *session {
                return None;
            }
            Some(Binding {
                session_id: session.as_str().to_owned(),
                pane: ids.pane.as_str().to_owned(),
                verified_at_ms: ids.verified_at_ms,
            })
        })
        .collect();
    let binding = match bindings.as_slice() {
        [binding] => Some(binding.clone()),
        _ => {
            faults.insert(
                "coordinator_binding".into(),
                "coordinator requires exactly one fresh session-verified live registration".into(),
            );
            None
        }
    };
    let assignments = match &scopes {
        Ok(scopes) => Some(
            crate::fleet::lane_scope::ticket_lists(scopes)
                .into_iter()
                .map(|(lane, tickets)| {
                    (
                        lane,
                        tickets.iter().map(|t| t.to_uppercase()).collect::<Vec<_>>(),
                    )
                })
                .collect::<BTreeMap<_, _>>(),
        ),
        Err(error) => {
            faults.insert("assignments".into(), bounded(error, 1000));
            None
        }
    };
    let scopes = scopes.unwrap_or_default();
    timing("binding_and_assignments", started.elapsed());
    let independent = Instant::now();
    config.host_timeout = source_timeout(started, timeout, config.host_timeout)?;
    // The one fleet engine collects and classifies the scoped lanes while the inventory reads.
    let (mut report, inventory_result) = std::thread::scope(|workers| {
        let inventory_read = workers.spawn(|| {
            let stage = Instant::now();
            let result = inventory(
                scope,
                complete_ownership(assignments.as_ref(), &unread_scopes),
                source_timeout(started, timeout, config.host_timeout)?,
            );
            timing("inventory", stage.elapsed());
            result
        });
        let report = crate::fleet::status_report(&config, &sources, local_now);
        timing("fleet_engine", independent.elapsed());
        let inventory = inventory_read
            .join()
            .map_err(|_| GuardError::Source("inventory worker failed".into()))?;
        Ok::<_, GuardError>((report, inventory))
    })?;
    let snapshot = inventory_result.as_ref().ok().map(|read| &read.snapshot);
    // Source timeouts remain reportable UNKNOWN evidence while the worker uses its reserved time
    // to finish the report and commit it to the coordinator store.
    if let (Some(snapshot), Ok(_)) = (snapshot, source_remaining_timeout(started, timeout)) {
        crate::lead::prefetch_program(
            scope,
            snapshot,
            crate::coordinator::now_ms(),
            source_deadline(started, timeout),
        );
        timing("prefetch", started.elapsed());
    }
    let annotation_timeout = annotation_remaining_timeout(started, timeout).unwrap_or_default();
    if !annotation_timeout.is_zero() {
        crate::fleet::signals::annotate(
            &mut report,
            scope,
            snapshot,
            annotation_timeout,
            crate::lead::Freshness::Decision,
        );
        timing("annotate", started.elapsed());
    }
    faults.extend(scoped_faults(&report, &lane_names, &pauses));
    for row in &report.rows {
        let lane = row.lane.to_lowercase();
        if !lane_names.contains(&lane) || pauses.contains_key(&lane) {
            continue;
        }
        if let Some(reason) = row
            .activity
            .as_ref()
            .and_then(|activity| continuation_gap(activity.signals.continuation.as_ref()))
        {
            faults.insert(format!("annotation:{lane}"), reason);
        }
    }
    let observed_states = match (assignments.as_ref(), &lane_events) {
        (Some(assignments), Ok(events)) => {
            crate::fleet::observed::derive_states(&config, &report, assignments, events)
        }
        (Some(_), Err(reason)) => {
            faults.insert("lane_observed".into(), bounded(reason, 1000));
            BTreeMap::new()
        }
        (None, _) => BTreeMap::new(),
    };
    let mut lanes = lane_observations(
        &report,
        &lane_names,
        assignments.as_ref(),
        &observed_states,
        (&pauses, &scopes),
        &mut faults,
    );
    mark_unread_scopes(&mut lanes, &unread_scopes, &mut faults);
    let mut github_faults = BTreeMap::new();
    let inventory = match inventory_result {
        Ok(read) => {
            mark_out_of_scope(&mut lanes, &read.snapshot, local_now);
            github_faults = read.github_faults;
            read.inventory
        }
        Err(error) => Inventory {
            observed_ms: local_now,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::new(),
            membership_read: false,
            actionable_tickets: Default::default(),
            terminal_tickets: BTreeMap::new(),
            evidence_complete: false,
            unavailable: vec![bounded(&error.to_string(), 1000)],
        },
    };
    // Each gap in GitHub ownership evidence is its own named source; `inventory` holds the
    // other reasons.
    let other_reasons = inventory
        .unavailable
        .iter()
        .filter(|reason| !github_faults.values().any(|fault| fault == *reason))
        .map(String::as_str)
        .collect::<Vec<_>>();
    if !inventory.evidence_complete && !other_reasons.is_empty() {
        faults.insert("inventory".into(), bounded(&other_reasons.join("; "), 1000));
    }
    faults.extend(github_faults);
    timing("total", started.elapsed());
    Ok(Observation {
        observed_ms: super::now_ms(),
        scope_revision: scope.report_revision(),
        binding,
        lanes,
        inventory,
        faults,
        assignment: scope.assignment,
    })
}

/// Test-only pair of source records used by the executable coordinator-hook fixture.
#[cfg(feature = "test-support")]
#[derive(serde::Deserialize)]
pub(super) struct TestSourceFixture {
    pub(super) observation: Observation,
    pub(super) snapshot: crate::WorkspaceSnapshot,
}

/// Reads the explicitly supplied integration-test fixture. This environment variable and its
/// JSON schema do not exist in builds without `test-support`.
#[cfg(feature = "test-support")]
pub(super) fn test_source_fixture() -> Result<Option<TestSourceFixture>, GuardError> {
    let Some(path) = std::env::var_os("IX_BOARD_COORDINATOR_TEST_FIXTURE") else {
        return Ok(None);
    };
    let bytes = std::fs::read(path)
        .map_err(|error| GuardError::Source(format!("coordinator test fixture: {error}")))?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| GuardError::Source(format!("coordinator test fixture: {error}")))
}

/// Source reads finish early enough to leave one annotation window and the commit reserve.
fn source_deadline(started: Instant, timeout: Duration) -> Instant {
    started
        + timeout
            .saturating_sub(annotation_reserve(timeout).saturating_add(deadline_reserve(timeout)))
}

/// The annotation window ends before the existing normalization and commit reserve.
fn annotation_deadline(started: Instant, timeout: Duration) -> Instant {
    started + timeout.saturating_sub(deadline_reserve(timeout))
}

/// Reserve one bounded interval for each deadline phase.
fn deadline_reserve(timeout: Duration) -> Duration {
    (timeout / 10)
        .max(Duration::from_millis(100))
        .min(Duration::from_secs(2))
}

/// Give continuation annotation its own bounded window before the commit reserve.
fn annotation_reserve(timeout: Duration) -> Duration {
    (timeout / 3)
        .max(Duration::from_millis(100))
        .min(Duration::from_secs(15))
}

#[implements("FR-054-AC-2", "FR-054-AC-8")]
fn source_remaining_timeout(started: Instant, timeout: Duration) -> Result<Duration, GuardError> {
    let remaining = source_deadline(started, timeout).saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        Err(GuardError::Source(
            "coordinator source deadline reserve reached before stage completion".into(),
        ))
    } else {
        Ok(remaining)
    }
}

#[implements("FR-054-AC-2", "FR-054-AC-8")]
fn annotation_remaining_timeout(
    started: Instant,
    timeout: Duration,
) -> Result<Duration, GuardError> {
    let remaining = annotation_deadline(started, timeout).saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        Err(GuardError::Source(
            "coordinator annotation deadline reached before annotations completed".into(),
        ))
    } else {
        Ok(remaining)
    }
}

#[implements("FR-054-AC-2", "FR-054-AC-8")]
fn source_timeout(
    started: Instant,
    timeout: Duration,
    host_timeout: Duration,
) -> Result<Duration, GuardError> {
    Ok(host_timeout.min(source_remaining_timeout(started, timeout)?))
}

/// Fleet defects that concern the scoped lanes. A paused lane is parked: its own defects, and
/// host defects of a host whose scoped lanes are all paused, are left out.
#[implements("FR-054-AC-2", "FR-054-AC-10", "FR-054-AC-16", "FR-054-AC-24")]
fn scoped_faults(
    report: &FleetReport,
    lanes: &BTreeSet<String>,
    pauses: &BTreeMap<String, LanePauseRecord>,
) -> BTreeMap<String, String> {
    let active = lanes
        .iter()
        .filter(|lane| !pauses.contains_key(lane.as_str()))
        .collect::<BTreeSet<_>>();
    let hosts = active
        .iter()
        .filter_map(|lane| lane.split(':').next())
        .collect::<BTreeSet<_>>();
    report
        .defects
        .iter()
        .filter(|defect| match (&defect.lane, &defect.host) {
            (Some(lane), _) => active.contains(&lane.to_lowercase()),
            (None, Some(host)) => hosts.contains(host.to_lowercase().as_str()),
            (None, None) => true,
        })
        .map(|defect| {
            (
                format!(
                    "{}:{}",
                    defect.source,
                    defect
                        .lane
                        .as_deref()
                        .or(defect.host.as_deref())
                        .unwrap_or("program")
                )
                .to_lowercase(),
                bounded(&defect.reason, 1000),
            )
        })
        .collect()
}

/// Why a lane's continuation could not be established, naming the missing prerequisite.
#[implements("FR-054-AC-27")]
fn continuation_gap(continuation: Option<&crate::fleet::signals::Continuation>) -> Option<String> {
    let missing = match continuation {
        None => "the annotation window closed before this lane was read".to_owned(),
        Some(continuation) if continuation.status == "UNKNOWN" => continuation.gaps.join("; "),
        Some(_) => return None,
    };
    Some(bounded(
        &format!("coordinator continuation evidence is unavailable for this lane: {missing}"),
        1000,
    ))
}

fn timing(stage: &str, elapsed: Duration) {
    if std::env::var_os("IX_BOARD_COORDINATOR_TIMINGS").is_some() {
        eprintln!(
            "coordinator stage={stage} elapsed_ms={}",
            elapsed.as_millis()
        );
    }
}

#[implements(
    "FR-054-AC-2",
    "FR-054-AC-3",
    "FR-054-AC-6",
    "FR-054-AC-16",
    "FR-054-AC-17",
    "FR-059-AC-3"
)]
fn lane_observations(
    report: &FleetReport,
    lane_names: &BTreeSet<String>,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    observed_states: &BTreeMap<String, Observed>,
    (pauses, scopes): (
        &BTreeMap<String, LanePauseRecord>,
        &BTreeMap<String, crate::work_scope::Scope>,
    ),
    faults: &mut BTreeMap<String, String>,
) -> Vec<LaneObservation> {
    lane_names
        .iter()
        .map(|name| {
            let row = report
                .rows
                .iter()
                .find(|row| row.lane.eq_ignore_ascii_case(name));
            let pause = pauses.get(name.as_str()).cloned();
            let unavailable = match row {
                // An operator pause parks the lane whatever its evidence says, even unregistered.
                _ if pause.is_some() => None,
                None => Some("configured worker lane absent from fleet evidence".into()),
                Some(row) if matches!(row.class, ClassKind::Unknown | ClassKind::Unreachable) => {
                    Some(
                        row.reason
                            .clone()
                            .unwrap_or_else(|| "lane evidence undetermined or blocked".into()),
                    )
                }
                _ => None,
            };
            if let Some(reason) = &unavailable {
                faults.insert(format!("lane:{name}"), reason.clone());
            }
            let idle = row
                .and_then(|row| row.activity.as_ref())
                .and_then(|activity| activity.idle.as_ref());
            LaneObservation {
                signals: row
                    .and_then(|r| r.activity.as_ref())
                    .map(|a| a.signals.clone()),
                lane: name.clone(),
                class: if pause.is_some() {
                    ClassKind::Paused
                } else {
                    row.map_or(ClassKind::Unknown, |row| row.class)
                },
                observed: observed_states
                    .get(name)
                    .and_then(|observed| observed.ticket())
                    .map(str::to_owned),
                assignments: assignments
                    .as_ref()
                    .map(|lists| lists.get(name).cloned().unwrap_or_default()),
                unavailable,
                idle_epoch: idle.map(|idle| idle.epoch.clone()),
                idle_proven_since_ms: idle.and_then(|idle| idle.proven_since_ms),
                pause,
                scope: scopes.get(name.as_str()).cloned(),
                out_of_scope: None,
            }
        })
        .collect()
}

/// The lanes whose scope record the relay read could not decode, with why.
#[implements("FR-054-AC-4", "FR-034-AC-54")]
fn unread_scopes(snapshot: Option<&crate::fleet::RelaySnapshot>) -> BTreeMap<String, String> {
    snapshot
        .into_iter()
        .flat_map(|snapshot| &snapshot.lane_errors)
        .filter(|((_, source), _)| source == "relay.lane_scope")
        .map(|((lane, _), error)| (lane.clone(), error.clone()))
        .collect()
}

/// The assignment lists as the whole of who owns what: with any scope unread a ticket may be
/// held by that lane, so ownership is not known and no ticket is unowned.
#[implements("FR-054-AC-4", "FR-034-AC-54")]
fn complete_ownership<'a>(
    assignments: Option<&'a BTreeMap<String, Vec<String>>>,
    unread: &BTreeMap<String, String>,
) -> Option<&'a BTreeMap<String, Vec<String>>> {
    assignments.filter(|_| unread.is_empty())
}

/// A lane with an unread scope holds an unknown queue, never an empty one. It is named as a
/// fault whether or not it is paused or on the roster.
#[implements("FR-054-AC-4", "FR-034-AC-54")]
fn mark_unread_scopes(
    lanes: &mut [LaneObservation],
    unread: &BTreeMap<String, String>,
    faults: &mut BTreeMap<String, String>,
) {
    for lane in lanes
        .iter_mut()
        .filter(|lane| unread.contains_key(&lane.lane))
    {
        lane.assignments = None;
    }
    for (lane, error) in unread {
        faults.insert(format!("relay.lane_scope:{lane}"), bounded(error, 1000));
    }
}

pub(super) fn connect(timeout: Duration) -> Result<Relay, GuardError> {
    let settings =
        load_core(CoreFlags::default()).map_err(|error| GuardError::Source(error.to_string()))?;
    Relay::connect(&settings.url.value, timeout)
        .map(|relay| relay.with_prefix(settings.prefix.value.clone()))
        .map_err(|error| GuardError::Source(error.to_string()))
}

/// GitHub ownership evidence: open pull requests, and the branches naming a ready candidate.
/// Pull request and branch coverage are kept apart, per repository.
#[derive(Debug, Default)]
struct GithubOwnership {
    evidence: ReconcileEvidence,
    /// Missing evidence by fault source, `github.pulls:<repository>` or
    /// `github.branches:<repository>`, or `github.ownership:<ticket>` for a candidate whose
    /// owner is unproven, with the reason.
    faults: BTreeMap<String, String>,
    /// A repository could not be read, so no candidate is proven unowned.
    unread_repository: bool,
    /// Ready candidates whose branch search was cut off without an exact match.
    undetermined: BTreeSet<String>,
}

impl GithubOwnership {
    #[implements("FR-054-AC-2", "FR-054-AC-27")]
    fn new(
        pull_requests: RepositoryReads<Vec<ReconcilePullRequest>>,
        branches: RepositoryReads<TicketBranches>,
    ) -> Self {
        let mut ownership = Self {
            unread_repository: !(pull_requests.failed.is_empty() && branches.failed.is_empty()),
            evidence: ReconcileEvidence {
                pull_requests: pull_requests.read,
                ..ReconcileEvidence::default()
            },
            ..Self::default()
        };
        for (kind, failed) in [
            ("pulls", pull_requests.failed),
            ("branches", branches.failed),
        ] {
            for (repository, reason) in failed {
                ownership.faults.insert(
                    format!("github.{kind}:{repository}").to_lowercase(),
                    bounded(&reason, 1000),
                );
            }
        }
        for (repository, found) in branches.read {
            if !found.undetermined.is_empty() {
                let reason = format!(
                    "branch ownership of {} is unverified: too many branches of {repository} contain the identifier",
                    found.undetermined.join(", ")
                );
                ownership.faults.insert(
                    format!("github.branches:{repository}").to_lowercase(),
                    bounded(&reason, 1000),
                );
                ownership.undetermined.extend(found.undetermined);
            }
            ownership.evidence.branches.insert(repository, found.names);
        }
        ownership
    }
}

struct InventoryRead {
    inventory: Inventory,
    snapshot: crate::WorkspaceSnapshot,
    github_faults: BTreeMap<String, String>,
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn inventory(
    scope: &ProgramScope,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    timeout: Duration,
) -> Result<InventoryRead, GuardError> {
    inventory_with_sources(
        scope,
        assignments,
        timeout,
        &read_workspace,
        &crate::reconcile::github_command_until,
    )
}

/// Run the selected GitHub operation under the stage deadline.
type DeadlinedGithub<'a> =
    dyn Fn(InventoryRequest<'_>, Instant) -> Result<Vec<u8>, String> + Sync + 'a;

/// The GitHub reads of one stage: each request has its own limit, and none outlives the stage.
/// A hung repository therefore frees its reader and leaves the later stages their time.
#[implements("FR-054-AC-8", "FR-054-AC-27")]
fn github_stage<'a>(
    github: &'a DeadlinedGithub<'a>,
    stage_end: Instant,
    per_request: Duration,
) -> impl Fn(InventoryRequest<'_>) -> Result<Vec<u8>, String> + Sync + 'a {
    move |arguments| github(arguments, stage_end.min(Instant::now() + per_request))
}

/// Lists open pull requests while the workspace is read, then searches branches for the ready
/// candidates that neither names an owner for.
#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-8", "FR-054-AC-10")]
fn inventory_with_sources(
    scope: &ProgramScope,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    timeout: Duration,
    workspace_read: &(impl Fn(Duration) -> Result<crate::WorkspaceSnapshot, GuardError> + Sync),
    github: &DeadlinedGithub<'_>,
) -> Result<InventoryRead, GuardError> {
    let started = Instant::now();
    let repositories: BTreeSet<String> = scope.repos.iter().map(|repo| repo.name.clone()).collect();
    // Pull requests may use half the window. The branch search follows with a quarter of its
    // own, and the reads after the inventory keep what is left.
    let listing = github_stage(github, started + timeout / 2, timeout / 4);
    let (snapshot, pull_requests) = std::thread::scope(|workers| {
        let pull_read = workers.spawn(|| {
            let result = crate::reconcile::read_open_pull_requests(&repositories, &listing);
            timing("github_pull_requests", started.elapsed());
            result
        });
        let workspace = workspace_read(timeout);
        timing("workspace", started.elapsed());
        let pull_requests = pull_read
            .join()
            .map_err(|_| GuardError::Source("GitHub inventory worker failed".into()))?;
        Ok::<_, GuardError>((workspace?, pull_requests))
    })?;
    let candidates = branch_candidates(scope, &snapshot, assignments, &pull_requests.read);
    // A slow workspace read delays the search but does not take its time.
    let search_end = (Instant::now() + timeout / 4).min(started + timeout);
    let search = github_stage(github, search_end, timeout / 8);
    let branches = crate::reconcile::search_ticket_branches(&repositories, &candidates, &search);
    timing("github_branches", started.elapsed());
    let mut ownership = GithubOwnership::new(pull_requests, branches);
    let inventory = evaluate_inventory(
        scope,
        &snapshot,
        assignments,
        &mut ownership,
        super::now_ms(),
    )?;
    Ok(InventoryRead {
        inventory,
        snapshot,
        github_faults: ownership.faults,
    })
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn has_open_pull_request(
    issue: &crate::Issue,
    pull_requests: &BTreeMap<String, Vec<ReconcilePullRequest>>,
) -> bool {
    pull_requests.values().flatten().any(|pr| {
        contains_ticket(&pr.head_ref_name, &issue.identifier)
            || contains_ticket(&pr.title, &issue.identifier)
    })
}

/// A ready start that the workspace and assignments alone leave unowned.
#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn unclaimed_start(issue: &crate::Issue, owned: &BTreeSet<String>) -> bool {
    !owned.contains(&issue.identifier.to_uppercase())
        && issue.state_type != WorkflowStateType::Started
        && !issue.pull_requests.iter().any(|pr| {
            matches!(
                pr.status,
                crate::PullRequestStatus::Open | crate::PullRequestStatus::Draft
            )
        })
}

fn owned_tickets(assignments: Option<&BTreeMap<String, Vec<String>>>) -> BTreeSet<String> {
    assignments
        .into_iter()
        .flat_map(|lists| lists.values())
        .flatten()
        .map(|ticket| ticket.to_uppercase())
        .collect()
}

/// The tickets whose branches decide ownership: ready starts that no assignment, state,
/// attachment or open pull request already claims.
#[implements("FR-054-AC-10", "FR-054-AC-27")]
fn branch_candidates(
    scope: &ProgramScope,
    snapshot: &crate::WorkspaceSnapshot,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    pull_requests: &BTreeMap<String, Vec<ReconcilePullRequest>>,
) -> Vec<String> {
    if assignments.is_none() {
        return Vec::new();
    }
    let members = scope.work_scope().members(snapshot);
    // A queue that cannot be built is reported by the evaluation, which builds it again.
    let Ok(delivery) = crate::delivery_queue(snapshot, &members) else {
        return Vec::new();
    };
    let owned = owned_tickets(assignments);
    delivery
        .starts
        .iter()
        .filter_map(|candidate| {
            snapshot
                .issues
                .iter()
                .find(|issue| issue.identifier == candidate.identifier)
        })
        .filter(|issue| {
            issue.attachments_complete
                && unclaimed_start(issue, &owned)
                && !has_open_pull_request(issue, pull_requests)
        })
        .map(|issue| issue.identifier.clone())
        .collect()
}

/// Names, on each lane, an observed ticket that is outside the lane scope (FR-055).
#[implements("FR-054-AC-17", "FR-055-AC-7", "FR-037-AC-6")]
pub(crate) fn mark_out_of_scope(
    lanes: &mut [LaneObservation],
    snapshot: &crate::WorkspaceSnapshot,
    now_ms: i64,
) {
    for lane in lanes {
        let (Some(scope), Some(observed)) = (&lane.scope, &lane.observed) else {
            continue;
        };
        if scope.membership(Some(snapshot), now_ms, observed)
            == crate::work_scope::Membership::Outside
        {
            let refs: Vec<String> = scope
                .refs
                .iter()
                .map(crate::work_scope::ScopeRef::key)
                .collect();
            lane.out_of_scope = Some(format!(
                "out_of_scope: observed ticket {observed} is outside the lane scope {}",
                refs.join(",")
            ));
        }
    }
}

#[implements("FR-054-AC-2", "FR-054-AC-8")]
fn read_workspace(timeout: Duration) -> Result<crate::WorkspaceSnapshot, GuardError> {
    let source =
        LinearGraphQlSource::from_env().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut service =
        ReadService::open_default(source).map_err(|error| GuardError::Source(error.to_string()))?;
    service
        .force_refresh_workspace_bounded(&ReadPolicy {
            max_age: Duration::ZERO,
            deadline: timeout,
        })
        .map_err(|error| GuardError::Source(error.to_string()))
}

#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-22")]
fn evaluate_inventory(
    scope: &ProgramScope,
    snapshot: &crate::WorkspaceSnapshot,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    github: &mut GithubOwnership,
    now: i64,
) -> Result<Inventory, GuardError> {
    let observed_ms = snapshot.fetched_at.saturating_mul(1000);
    if observed_ms > now || now.saturating_sub(observed_ms) > 120_000 {
        return Err(GuardError::Source(
            "workspace inventory is stale or future dated".into(),
        ));
    }
    let members = scope.work_scope().members(snapshot);
    let scoped = snapshot
        .issues
        .iter()
        .filter(|issue| members.contains(&issue.identifier.to_ascii_uppercase()))
        .collect::<Vec<_>>();
    let mut unavailable = Vec::new();
    if assignments.is_none() {
        unavailable.push("complete fleet assignment ownership unavailable".into());
    }
    if scope.repos.is_empty() {
        unavailable
            .push("scope repositories absent: PR/branch ownership cannot be established".into());
    }
    let member_ids = scoped
        .iter()
        .filter(|issue| {
            !matches!(
                issue.state_type,
                WorkflowStateType::Completed
                    | WorkflowStateType::Canceled
                    | WorkflowStateType::Duplicate
            )
        })
        .map(|issue| issue.id.clone())
        .collect();
    unavailable.extend(
        crate::reference_warnings::scope_warnings(
            snapshot,
            &member_ids,
            crate::read_bound::Budget::unbounded(),
        )
        .map_err(|error| GuardError::Source(error.to_string()))?
        .into_iter()
        .map(|warning| warning.to_string()),
    );
    // The queue excludes unresolved prerequisites; the shared warning pass above preserves
    // that uncertainty so exclusion cannot be mistaken for scope exhaustion.
    let delivery = crate::delivery_queue(snapshot, &members).map_err(GuardError::Source)?;
    unavailable.extend(github.faults.values().cloned());
    let common_ownership_known = assignments.is_some() && !scope.repos.is_empty();
    let owned = owned_tickets(assignments);
    let mut ready = Vec::new();
    for candidate in delivery.starts {
        let Some(issue) = scoped
            .iter()
            .find(|issue| issue.identifier == candidate.identifier)
        else {
            continue;
        };
        if !issue.attachments_complete {
            unavailable.push(format!(
                "{}: ready-candidate attachment ownership incomplete",
                issue.identifier
            ));
            continue;
        }
        if !common_ownership_known {
            continue;
        }
        let open_pr = has_open_pull_request(issue, &github.evidence.pull_requests);
        let branch = github
            .evidence
            .branches
            .values()
            .flatten()
            .any(|branch| contains_ticket(branch, &issue.identifier));
        if open_pr || !unclaimed_start(issue, &owned) {
            continue;
        }
        if branch
            || issue
                .pull_requests
                .iter()
                .any(|pr| pr.status == crate::PullRequestStatus::Unknown)
        {
            let reason = format!(
                "{} has unresolved branch/PR ownership; a branch alone does not prove a live worker",
                issue.identifier
            );
            github.faults.insert(
                format!("github.ownership:{}", issue.identifier.to_lowercase()),
                reason.clone(),
            );
            unavailable.push(reason);
            continue;
        }
        // An unread repository may hold the candidate's branch or pull request.
        if github.unread_repository || github.undetermined.contains(&issue.identifier) {
            continue;
        }
        // A shared human assignee is not proof of ownership by a live worker.
        ready.push(issue.identifier.clone());
    }
    let open_tickets = scoped
        .iter()
        .filter(|issue| {
            !matches!(
                issue.state_type,
                WorkflowStateType::Completed
                    | WorkflowStateType::Canceled
                    | WorkflowStateType::Duplicate
            )
        })
        .map(|issue| (issue.identifier.clone(), issue.state_name.clone()))
        .collect();
    let member_tickets = scoped
        .iter()
        .map(|issue| issue.identifier.to_uppercase())
        .collect();
    let terminal_tickets = scoped
        .iter()
        .filter(|issue| {
            matches!(
                issue.state_type,
                WorkflowStateType::Completed
                    | WorkflowStateType::Canceled
                    | WorkflowStateType::Duplicate
            )
        })
        .map(|issue| (issue.identifier.to_uppercase(), issue.state_type))
        .collect();
    Ok(Inventory {
        observed_ms,
        ready,
        open_tickets,
        member_tickets,
        membership_read: true,
        actionable_tickets: delivery.actionable,
        terminal_tickets,
        evidence_complete: unavailable.is_empty(),
        unavailable,
    })
}

fn bounded(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinator::ResultKind;
    use crate::program_review::RepositoryRef;
    use crate::{Issue, Project, ProjectId, TeamKey, WorkspaceSnapshot};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-8")]
    fn coordinator_deadline_reserves_time_after_annotation() {
        let started = Instant::now() - Duration::from_secs(2);
        assert!(matches!(
            source_remaining_timeout(started, Duration::from_secs(1)),
            Err(GuardError::Source(reason)) if reason == "coordinator source deadline reserve reached before stage completion"
        ));
        let annotation = source_remaining_timeout(Instant::now(), Duration::from_secs(1))
            .expect("fresh source check leaves source budget");
        assert!(annotation > Duration::ZERO);
        assert!(annotation <= Duration::from_millis(800));
        assert!(
            source_remaining_timeout(
                Instant::now() - Duration::from_millis(950),
                Duration::from_secs(1),
            )
            .is_err()
        );
        let timeout = Duration::from_secs(30);
        let late_inventory = Instant::now() - Duration::from_secs(19);
        assert!(source_remaining_timeout(late_inventory, timeout).is_err());
        let late_annotation = annotation_remaining_timeout(late_inventory, timeout)
            .expect("source cutoff leaves an annotation window");
        assert!(late_annotation >= Duration::from_secs(7));
        assert!(late_annotation <= annotation_reserve(timeout));
        assert!(
            annotation_deadline(late_inventory, timeout) + deadline_reserve(timeout)
                <= late_inventory + timeout
        );
        let host_cap = source_timeout(
            Instant::now(),
            Duration::from_secs(30),
            Duration::from_secs(2),
        )
        .expect("configured host cap applies");
        assert!(host_cap > Duration::ZERO && host_cap <= Duration::from_secs(2));
        assert!(
            source_timeout(
                Instant::now() - Duration::from_millis(1900),
                Duration::from_secs(2),
                Duration::from_secs(2),
            )
            .is_err()
        );
    }

    struct EventBus(Vec<crate::fleet::observed::ObservedEvent>);

    impl crate::fleet::assign::AssignBus for EventBus {
        fn registry(&mut self) -> Result<crate::fleet::assign::RegistryView, String> {
            panic!("observed reads must use the already scoped report")
        }
        fn lane_scopes(&mut self) -> Result<BTreeMap<String, crate::work_scope::Scope>, String> {
            panic!("observed reads must use the already fetched lane scopes")
        }
        fn receipt_history(
            &mut self,
            _: i64,
        ) -> Result<(Vec<relay_core::receipts::ReceiptEvent>, Vec<String>), String> {
            panic!("observed reads must not inspect unrelated receipts")
        }
        fn lane_events(
            &mut self,
            _: &str,
        ) -> Result<Vec<crate::fleet::observed::ObservedEvent>, String> {
            Ok(self.0.clone())
        }
    }

    pub(super) fn lane_report(class: ClassKind, at: i64) -> FleetReport {
        FleetReport {
            open_prs_observed_ms: None,
            schema_version: crate::fleet::SCHEMA_VERSION,
            evidence_complete: true,
            run_ms: at,
            rows: vec![crate::fleet::LaneRow {
                activity: None,
                lane: "draco:qsl:code".into(),
                session_id: None,
                state_evidence: None,
                host: "draco".into(),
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
                schema_version: crate::fleet::SCHEMA_VERSION,
            }],
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    fn guard_observation(at: i64, lanes: Vec<LaneObservation>) -> Observation {
        Observation {
            observed_ms: at,
            scope_revision: "fixture-scope".into(),
            binding: Some(Binding {
                session_id: "native-coordinator".into(),
                pane: "verified-pane".into(),
                verified_at_ms: at,
            }),
            lanes,
            inventory: Inventory {
                observed_ms: at,
                ready: Vec::new(),
                open_tickets: BTreeMap::from([("SWM-101".into(), "Coding".into())]),
                member_tickets: BTreeSet::from(["SWM-101".into()]),
                membership_read: true,
                actionable_tickets: BTreeSet::from(["SWM-101".into()]),
                terminal_tickets: BTreeMap::new(),
                evidence_complete: true,
                unavailable: Vec::new(),
            },
            faults: BTreeMap::new(),
            assignment: Default::default(),
        }
    }

    pub(super) fn fixture() -> (
        ProgramScope,
        WorkspaceSnapshot,
        BTreeMap<String, Vec<String>>,
    ) {
        let mut issues: Vec<Issue> = serde_json::from_str(include_str!(
            "../../tests/fixtures/reconcile/linear-project-issues.json"
        ))
        .expect("recorded complete issue fixture");
        issues.truncate(1);
        let issue = &mut issues[0];
        issue.state = "Specced".into();
        issue.state_name = "Specced".into();
        issue.state_type = WorkflowStateType::Unstarted;
        issue.assignee_id = Some("shared-human-peter".into());
        issue.pull_requests.clear();
        issue.attachment_urls.clear();
        let project = Project {
            id: ProjectId("project-reconcile".into()),
            identifier: Some("SWM".into()),
            name: "Program Review".into(),
            updated_at: None,
            description: String::new(),
            content: None,
            status: "Started".into(),
            status_name: None,
            status_category: Default::default(),
            priority: 0,
            sort_order: 0.0,
            target_date: None,
            team_keys: vec![TeamKey("SWM".into())],
            milestones: Vec::new(),
            initiatives: Vec::new(),
        };
        let scope = ProgramScope {
            originals: None,
            owner_tip: None,
            lifecycle: None,
            automation: Default::default(),
            factory: Default::default(),
            plan: Default::default(),
            assignment: Default::default(),
            version: crate::program_review::PROGRAM_SCHEMA_VERSION,
            program: "qsl".into(),
            enforce: false,
            linear_team: None,
            herdr_workspace: None,
            coordinator: None,
            orchestrator: None,
            planner: None,
            feedback_project: None,
            scope: Some(crate::work_scope::Scope::new(
                vec![crate::work_scope::ScopeRef {
                    kind: crate::work_scope::ScopeRefKind::Project,
                    id: project.id.0.clone(),
                    label: Some(project.name.clone()),
                }],
                None,
                "test",
            )),
            repos: vec![RepositoryRef {
                name: "agent-ix/reconcile-demo".into(),
                purpose: "ownership".into(),
            }],
            lanes: Vec::new(),
        };
        (
            scope,
            WorkspaceSnapshot {
                projects: vec![project],
                issues,
                fetched_at: 1_000,
            },
            BTreeMap::new(),
        )
    }

    #[test]
    #[trace("FR-054-AC-4", "FR-034-AC-54")]
    fn one_unread_scope_of_eleven_leaves_no_ticket_unowned_and_no_queue_empty() {
        let (scope, snapshot, _) = fixture();
        let names: BTreeSet<String> = (1..=11).map(|n| format!("draco:qsl:{n}")).collect();
        let held: BTreeMap<String, Vec<String>> = names
            .iter()
            .filter(|name| *name != "draco:qsl:3")
            .map(|name| (name.clone(), Vec::new()))
            .collect();
        let relay = crate::fleet::RelaySnapshot {
            lane_errors: ["draco:qsl:3", "draco:other:paused"]
                .into_iter()
                .map(|lane| {
                    (
                        (lane.to_owned(), "relay.lane_scope".to_owned()),
                        "did not decode".to_owned(),
                    )
                })
                .collect(),
            ..Default::default()
        };
        let unread = unread_scopes(Some(&relay));
        let ready = |assignments| {
            let inventory = evaluate_inventory(
                &scope,
                &snapshot,
                assignments,
                &mut GithubOwnership::default(),
                1_000_000,
            )
            .expect("inventory");
            (inventory.ready, inventory.evidence_complete)
        };
        assert_eq!(ready(Some(&held)), (vec!["SWM-101".to_owned()], true));
        assert_eq!(
            ready(complete_ownership(Some(&held), &unread)),
            (Vec::new(), false)
        );
        let mut faults = BTreeMap::new();
        let mut lanes = lane_observations(
            &lane_report(ClassKind::Idle, 1_000),
            &names,
            Some(&held),
            &BTreeMap::new(),
            (&BTreeMap::new(), &BTreeMap::new()),
            &mut faults,
        );
        mark_unread_scopes(&mut lanes, &unread, &mut faults);
        let unknown: Vec<&str> = lanes
            .iter()
            .filter(|lane| lane.assignments.is_none())
            .map(|lane| lane.lane.as_str())
            .collect();
        assert_eq!(unknown, ["draco:qsl:3"]);
        assert!(faults.contains_key("relay.lane_scope:draco:qsl:3"));
        assert!(faults.contains_key("relay.lane_scope:draco:other:paused"));
    }

    #[test]
    #[trace("FR-054-AC-22")]
    fn coordinator_separates_authorized_starts_from_started_duties() {
        for (name, state, project, actionable, start) in [
            (
                "Specced",
                WorkflowStateType::Unstarted,
                "Started",
                true,
                true,
            ),
            (
                "Specced",
                WorkflowStateType::Unstarted,
                "Paused",
                false,
                false,
            ),
            (
                "Specify",
                WorkflowStateType::Unstarted,
                "Started",
                false,
                false,
            ),
            (
                "Backlog",
                WorkflowStateType::Backlog,
                "Started",
                false,
                false,
            ),
            ("Coding", WorkflowStateType::Started, "Paused", true, false),
        ] {
            let (scope, mut snapshot, assignments) = fixture();
            snapshot.projects[0].status = project.into();
            let issue = &mut snapshot.issues[0];
            issue.state = name.into();
            issue.state_name = name.into();
            issue.state_type = state;
            let inventory = evaluate_inventory(
                &scope,
                &snapshot,
                Some(&assignments),
                &mut GithubOwnership::default(),
                1_000_000,
            )
            .expect("inventory");
            assert_eq!(
                inventory.actionable_tickets.contains("SWM-101"),
                actionable,
                "{name} in {project}"
            );
            assert_eq!(!inventory.ready.is_empty(), start, "{name} in {project}");
        }
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn shared_human_assignee_does_not_hide_unowned_ready_work() {
        let (scope, snapshot, assignments) = fixture();
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut GithubOwnership::default(),
            1_000_000,
        )
        .expect("complete inventory");
        assert!(inventory.evidence_complete);
        assert_eq!(inventory.ready, ["SWM-101"]);
    }

    const DEMO: &str = "agent-ix/reconcile-demo";
    const SLOW: &str = "agent-ix/slow";

    /// A GitHub that holds `branches` in every repository and filters refs on the server side,
    /// as the GraphQL `refs(query:)` argument does. Listing all branches is refused.
    fn fake_github(
        branches: &[String],
        arguments: InventoryRequest<'_>,
        calls: &std::sync::atomic::AtomicUsize,
    ) -> Result<Vec<u8>, String> {
        calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let crate::fleet::github::selected::Selection::Branches(tickets) = arguments.selection
        else {
            assert!(matches!(
                arguments.selection,
                crate::fleet::github::selected::Selection::Open
            ));
            return Ok(b"[]".to_vec());
        };
        let query = crate::reconcile::branch_search_query(tickets).unwrap();
        let mut refs = serde_json::Map::new();
        for (index, part) in query.split(",query:\"").skip(1).enumerate() {
            let term = part.split('"').next().expect("search term").to_lowercase();
            let mut matches = branches
                .iter()
                .filter(|branch| branch.to_lowercase().contains(&term));
            let nodes = matches
                .by_ref()
                .take(100)
                .map(|name| serde_json::json!({ "name": name }))
                .collect::<Vec<_>>();
            refs.insert(
                format!("t{index}"),
                serde_json::json!({
                    "nodes": nodes,
                    "pageInfo": { "hasNextPage": matches.next().is_some() },
                }),
            );
        }
        Ok(serde_json::json!({ "data": { "repository": refs } })
            .to_string()
            .into_bytes())
    }

    #[test]
    #[trace("FR-054-AC-27")]
    fn an_unverified_lane_names_the_prerequisite_it_is_missing() {
        let unknown = crate::fleet::signals::Continuation {
            status: "UNKNOWN".into(),
            gaps: vec!["tracker unavailable".into()],
            ..Default::default()
        };
        assert!(
            continuation_gap(Some(&unknown))
                .is_some_and(|reason| reason.ends_with(": tracker unavailable"))
        );
        assert!(continuation_gap(None).is_some_and(|reason| reason.contains("annotation window")));
        let known = crate::fleet::signals::Continuation {
            status: "WAITING".into(),
            ..Default::default()
        };
        assert_eq!(continuation_gap(Some(&known)), None);
    }

    #[test]
    #[trace("FR-054-AC-10", "FR-054-AC-27")]
    fn a_repository_with_thousands_of_branches_is_searched_not_listed() {
        let (scope, snapshot, assignments) = fixture();
        let fetched_at = crate::coordinator::now_ms().div_euclid(1000);
        let workspace_read = |_: Duration| {
            let mut snapshot = snapshot.clone();
            snapshot.fetched_at = fetched_at;
            Ok(snapshot)
        };
        let mut branches = (0..6_801)
            .map(|index| format!("stale/old-{index}"))
            .collect::<Vec<_>>();
        for held in [false, true] {
            if held {
                branches.push("old/swm-101-abandoned".into());
            }
            let calls = std::sync::atomic::AtomicUsize::new(0);
            let read = inventory_with_sources(
                &scope,
                Some(&assignments),
                Duration::from_secs(5),
                &workspace_read,
                &|arguments, _| fake_github(&branches, arguments, &calls),
            )
            .expect("bounded ownership read");
            assert_eq!(
                calls.load(std::sync::atomic::Ordering::SeqCst),
                2,
                "one pull request listing and one branch search, whatever the branch count"
            );
            assert_eq!(
                read.github_faults
                    .keys()
                    .any(|source| source.starts_with("github.ownership:")),
                held
            );
            assert_eq!(read.github_faults.len(), usize::from(held));
            assert_eq!(read.inventory.ready.is_empty(), held);
            assert_eq!(read.inventory.evidence_complete, !held);
        }
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-8", "FR-054-AC-27")]
    fn one_repository_timing_out_names_it_and_leaves_lanes_and_other_sources_verified() {
        let (mut scope, snapshot, assignments) = fixture();
        scope.repos.push(RepositoryRef {
            name: SLOW.into(),
            purpose: "ownership".into(),
        });
        let fetched_at = crate::coordinator::now_ms().div_euclid(1000);
        let workspace_read = |_: Duration| {
            let mut snapshot = snapshot.clone();
            snapshot.fetched_at = fetched_at;
            Ok(snapshot)
        };
        let demo_reads = std::sync::atomic::AtomicUsize::new(0);
        let github = |arguments: InventoryRequest<'_>, deadline: Instant| {
            let slow = arguments.repository == SLOW;
            if !slow {
                return fake_github(&[], arguments, &demo_reads);
            }
            let mut command = std::process::Command::new("sleep");
            command.arg("30");
            crate::agents::run_with_output_limit(
                &mut command,
                None,
                deadline.saturating_duration_since(Instant::now()),
                1024,
            )
            .map(String::into_bytes)
            .map_err(|error| error.to_string())
        };
        let window = Duration::from_secs(8);
        let started = Instant::now();
        let read =
            inventory_with_sources(&scope, Some(&assignments), window, &workspace_read, &github)
                .expect("a bounded source failure remains an inventory observation");
        assert!(
            started.elapsed() < window * 3 / 4,
            "the reads after the inventory keep part of the window"
        );
        assert_eq!(demo_reads.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(
            read.github_faults.keys().collect::<Vec<_>>(),
            [
                &format!("github.branches:{SLOW}"),
                &format!("github.pulls:{SLOW}")
            ]
        );
        assert!(read.github_faults.values().all(|reason| {
            reason.contains(SLOW)
                && reason.contains("did not finish within")
                && !reason.contains(DEMO)
        }));
        assert!(!read.inventory.evidence_complete);
        assert!(read.inventory.ready.is_empty());

        let directory = tempfile::tempdir().expect("scratch coordinator state");
        let entry = Program {
            coordinator: "draco:refresh-test:plan".into(),
            scope: Box::new(scope.clone()),
            enforce: false,
        };
        let mut store = super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
            .expect("scratch coordinator cache");
        let observed_ms = crate::coordinator::now_ms();
        let lanes_holding = |ticket: &str| {
            let lanes = lane_observations(
                &lane_report(ClassKind::Working, observed_ms),
                &BTreeSet::from(["draco:qsl:code".into()]),
                Some(&BTreeMap::from([(
                    "draco:qsl:code".into(),
                    vec![ticket.to_owned()],
                )])),
                &BTreeMap::new(),
                (&BTreeMap::new(), &BTreeMap::new()),
                &mut BTreeMap::new(),
            );
            let mut observation = guard_observation(observed_ms, lanes);
            observation.scope_revision = scope.report_revision();
            observation.inventory = read.inventory.clone();
            observation.inventory.observed_ms = observed_ms;
            observation.faults = read.github_faults.clone();
            observation
        };
        let report = store
            .observe("qsl", &entry, lanes_holding("SWM-101"))
            .expect("persist partial source evidence");
        assert_eq!(report.result, ResultKind::Waiting);
        assert!(!report.evidence_complete);
        assert!(report.lanes.iter().all(|lane| lane.unavailable.is_none()));
        assert_eq!(
            report
                .findings
                .iter()
                .map(|finding| finding.lane.as_str())
                .collect::<Vec<_>>(),
            [
                format!("github.branches:{SLOW}"),
                format!("github.pulls:{SLOW}")
            ]
        );
        // Workspace membership was read, so it is still checked while a repository is down.
        let outside = store
            .observe("qsl", &entry, lanes_holding("SWM-999"))
            .expect("persist scope conflict");
        assert_eq!(outside.result, ResultKind::Unknown);
        assert!(outside.lanes[0].unavailable.is_some());

        // One lane whose continuation could not be read costs that lane only.
        let mut unread = lanes_holding("SWM-101");
        unread.faults.insert(
            "annotation:draco:qsl:code".into(),
            "coordinator continuation evidence is unavailable for this lane".into(),
        );
        let report = store
            .observe("qsl", &entry, unread.clone())
            .expect("persist unverified lane");
        assert_eq!(report.result, ResultKind::Waiting);
        assert!(!report.evidence_complete);
        unread.lanes[0].class = ClassKind::Idle;
        let idle = store
            .observe("qsl", &entry, unread)
            .expect("persist unverified idle lane");
        assert_ne!(idle.result, ResultKind::Waiting);

        // An unread lane scope leaves ownership unknown; it is not a GitHub-only gap.
        let mut unscoped = lanes_holding("SWM-101");
        let lost = BTreeMap::from([("draco:qsl:code".to_owned(), "did not decode".to_owned())]);
        mark_unread_scopes(&mut unscoped.lanes, &lost, &mut unscoped.faults);
        let report = store
            .observe("qsl", &entry, unscoped)
            .expect("persist unread scope");
        assert_eq!(report.result, ResultKind::Unknown);
    }

    /// Runs the inventory over `scope` with a GitHub that answers from `branches`, and returns it
    /// with the number of `gh` calls made.
    fn read_inventory(
        scope: &ProgramScope,
        snapshot: &WorkspaceSnapshot,
        assignments: Option<&BTreeMap<String, Vec<String>>>,
        branches: &[String],
    ) -> (InventoryRead, usize) {
        let fetched_at = crate::coordinator::now_ms().div_euclid(1000);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let read = inventory_with_sources(
            scope,
            assignments,
            Duration::from_secs(5),
            &|_| {
                let mut snapshot = snapshot.clone();
                snapshot.fetched_at = fetched_at;
                Ok(snapshot)
            },
            &|arguments, _| fake_github(branches, arguments, &calls),
        )
        .expect("ownership read");
        (read, calls.load(std::sync::atomic::Ordering::SeqCst))
    }

    #[test]
    #[trace("FR-054-AC-27")]
    fn a_claimed_ticket_or_an_empty_ready_queue_searches_no_branch() {
        let (scope, snapshot, assignments) = fixture();
        let claimed = BTreeMap::from([("draco:qsl:code".to_owned(), vec!["SWM-101".to_owned()])]);
        let (read, calls) = read_inventory(&scope, &snapshot, Some(&claimed), &[]);
        assert_eq!(calls, 1, "the pull request listing only");
        assert!(read.inventory.ready.is_empty() && read.inventory.evidence_complete);

        let mut backlog = snapshot.clone();
        backlog.issues[0].state = "Backlog".into();
        backlog.issues[0].state_name = "Backlog".into();
        backlog.issues[0].state_type = WorkflowStateType::Backlog;
        let (read, calls) = read_inventory(&scope, &backlog, Some(&assignments), &[]);
        assert_eq!(calls, 1, "no candidate, so no search");
        assert!(read.inventory.ready.is_empty() && read.inventory.evidence_complete);
    }

    #[test]
    #[trace("FR-054-AC-4", "FR-054-AC-27")]
    fn an_unread_lane_scope_searches_no_branch_and_leaves_ownership_unknown() {
        let (scope, snapshot, assignments) = fixture();
        let lost = BTreeMap::from([("draco:qsl:code".to_owned(), "did not decode".to_owned())]);
        let held = complete_ownership(Some(&assignments), &lost);
        let branches = ["old/swm-101-try".to_owned()];
        let (read, calls) = read_inventory(&scope, &snapshot, held, &branches);
        assert_eq!(calls, 1, "the pull request listing only");
        assert!(read.inventory.ready.is_empty() && !read.inventory.evidence_complete);
        assert!(read.github_faults.is_empty(), "{:?}", read.github_faults);
    }

    #[test]
    #[trace("FR-054-AC-27")]
    fn a_candidate_tied_only_to_a_branch_is_its_own_source() {
        let (scope, snapshot, assignments) = fixture();
        let branches = ["old/swm-101-try".to_owned()];
        let (read, _) = read_inventory(&scope, &snapshot, Some(&assignments), &branches);
        assert_eq!(
            read.github_faults.keys().collect::<Vec<_>>(),
            ["github.ownership:swm-101"]
        );
        assert!(read.inventory.ready.is_empty() && !read.inventory.evidence_complete);
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-054-AC-8", "FR-054-AC-27")]
    fn a_hung_branch_search_is_cut_off_inside_the_source_window() {
        let (scope, snapshot, assignments) = fixture();
        let fetched_at = crate::coordinator::now_ms().div_euclid(1000);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let window = Duration::from_secs(8);
        let started = Instant::now();
        let read = inventory_with_sources(
            &scope,
            Some(&assignments),
            window,
            &|_| {
                let mut snapshot = snapshot.clone();
                snapshot.fetched_at = fetched_at;
                Ok(snapshot)
            },
            &|arguments, deadline| {
                if matches!(
                    arguments.selection,
                    crate::fleet::github::selected::Selection::Open
                ) {
                    return fake_github(&[], arguments, &calls);
                }
                let mut command = std::process::Command::new("sleep");
                command.arg("30");
                crate::agents::run_with_output_limit(
                    &mut command,
                    None,
                    deadline.saturating_duration_since(Instant::now()),
                    1024,
                )
                .map(String::into_bytes)
                .map_err(|error| error.to_string())
            },
        )
        .expect("a bounded search failure remains an inventory observation");
        assert!(started.elapsed() < window / 2);
        assert_eq!(
            read.github_faults.keys().collect::<Vec<_>>(),
            [&format!("github.branches:{DEMO}")]
        );
        assert!(read.inventory.ready.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn missing_blocker_reference_is_unknown_instead_of_false_exhaustion() {
        let (scope, mut snapshot, assignments) = fixture();
        snapshot.issues[0]
            .blocked_by
            .push(crate::IssueId("missing-blocker".into()));
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut GithubOwnership::default(),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(inventory.actionable_tickets.is_empty());
        assert!(!inventory.evidence_complete);
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("missing-blocker"))
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn abandoned_branch_is_ambiguous_ownership_not_no_work() {
        let (scope, snapshot, assignments) = fixture();
        let mut github = GithubOwnership::default();
        github.evidence.branches.insert(
            "agent-ix/reconcile-demo".into(),
            vec!["old/swm-101-abandoned".into()],
        );
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut github,
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(!inventory.evidence_complete);
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("unresolved branch/PR ownership"))
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn scoped_ready_inventory_preserves_priority_order_across_teams() {
        let (scope, mut snapshot, assignments) = fixture();
        let mut low = snapshot.issues[0].clone();
        low.id = crate::IssueId("low-priority".into());
        low.identifier = "AA-1".into();
        low.team_key = TeamKey("AA".into());
        low.priority = 4.0;
        let mut high = low.clone();
        high.id = crate::IssueId("high-priority".into());
        high.identifier = "ZZ-1".into();
        high.team_key = TeamKey("ZZ".into());
        high.priority = 1.0;
        snapshot.projects[0].team_keys = vec![TeamKey("AA".into()), TeamKey("ZZ".into())];
        snapshot.issues = vec![low, high];
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut GithubOwnership::default(),
            1_000_000,
        )
        .expect("complete multi-team inventory");
        assert!(inventory.evidence_complete);
        assert_eq!(
            inventory.ready,
            ["ZZ-1", "AA-1"],
            "team name order must not override scoped ready priority"
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-3")]
    fn missing_closed_turn_time_cannot_create_a_stable_idle_epoch() {
        use crate::fleet::contract::Fact;
        let mut turn = crate::fleet::evidence::TurnFacts {
            session_id: Fact::known("native-worker-session".into(), 1000),
            turn_open: Fact::known(false, 1000),
            turn_started_at: Fact::known(Some(800), 1000),
            turn_ended_at: Fact::known(None, 1000),
            last_record_at: Fact::known(Some(1000), 1000),
            open_tool_calls: Fact::known(Vec::new(), 1000),
            live_children: Fact::known(Vec::new(), 1000),
        };
        assert_eq!(
            crate::fleet::activity::closed_epoch(&turn),
            None,
            "Known(None) is absence of turn closure"
        );
        turn.turn_ended_at = Fact::known(Some(900), 1000);
        assert!(crate::fleet::activity::closed_epoch(&turn).is_some());
        turn.turn_open = Fact::known(true, 1000);
        assert_eq!(
            crate::fleet::activity::closed_epoch(&turn),
            None,
            "an open turn cannot establish idle continuity"
        );
    }

    #[test]
    #[trace("FR-037-AC-1", "FR-054-AC-2", "FR-054-AC-6")]
    fn native_hook_observed_ticket_flows_through_the_live_mapper_and_resolves_assigned_idle() {
        let directory = tempfile::tempdir().expect("scratch directory");
        let mut store = super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
            .expect("scratch store");
        let entry = Program {
            coordinator: "draco:qsl:plan".into(),
            scope: Box::new(crate::program_review::ProgramScope::new("qsl")),
            enforce: false,
        };
        let mut last = None;
        for at in [1_000_000, 1_300_000, 1_600_000] {
            let idle = LaneObservation {
                signals: None,
                lane: "draco:qsl:code".into(),
                class: ClassKind::Idle,
                observed: None,
                assignments: Some(vec!["SWM-101".into()]),
                unavailable: None,
                idle_epoch: Some("native-closed-turn".into()),
                idle_proven_since_ms: None,
                pause: None,
                scope: None,
                out_of_scope: None,
            };
            last = Some(
                store
                    .observe("qsl", &entry, guard_observation(at, vec![idle]))
                    .expect("contiguous assigned idle observations"),
            );
        }
        let previous = last.expect("mature assigned obligation");
        assert_eq!(previous.result, super::super::ResultKind::ActionRequired);
        let at = 1_900_000;
        let report = lane_report(ClassKind::Working, at);
        assert_eq!(
            report.rows[0].observed, None,
            "fleet rows do not derive the observed ticket themselves"
        );
        let assignments = BTreeMap::from([("draco:qsl:code".into(), vec!["SWM-101".into()])]);
        let names = BTreeSet::from(["draco:qsl:code".into()]);
        let mut bus = EventBus(vec![crate::fleet::observed::ObservedEvent {
            server_ms: at - 1,
            cwd: "/work/SWM-999".into(),
            branch: "swm-101-implementation".into(),
            session: String::new(),
        }]);
        let states = crate::fleet::observed::read_states(
            &FleetConfig::default(),
            &report,
            &assignments,
            &mut bus,
        )
        .expect("read-only native hook source");
        let mut faults = BTreeMap::new();
        let mapped = lane_observations(
            &report,
            &names,
            Some(&assignments),
            &states,
            (&BTreeMap::new(), &BTreeMap::new()),
            &mut faults,
        );
        assert!(faults.is_empty());
        assert_eq!(mapped[0].observed.as_deref(), Some("SWM-101"));
        let observation = guard_observation(at, mapped);
        let recovered = store
            .observe("qsl", &entry, observation)
            .expect("source-backed uptake observation");
        assert_eq!(recovered.result, super::super::ResultKind::Waiting);
        assert!(
            recovered.findings.is_empty(),
            "actual same-ticket work clears the old obligation"
        );
    }

    #[test]
    #[trace("FR-037-AC-2", "FR-054-AC-2", "FR-054-AC-6")]
    fn ambiguous_or_empty_hook_sources_cannot_supply_an_uptake_ticket() {
        let report = lane_report(ClassKind::Working, 1_900_000);
        let assignments = BTreeMap::from([("draco:qsl:code".into(), vec!["SWM-101".into()])]);
        let names = BTreeSet::from(["draco:qsl:code".into()]);
        for events in [
            Vec::new(),
            vec![
                crate::fleet::observed::ObservedEvent {
                    server_ms: 1_899_000,
                    cwd: "/work".into(),
                    branch: "swm-101-first".into(),
                    session: String::new(),
                },
                crate::fleet::observed::ObservedEvent {
                    server_ms: 1_899_500,
                    cwd: "/work".into(),
                    branch: "swm-102-second".into(),
                    session: String::new(),
                },
            ],
        ] {
            let states = crate::fleet::observed::read_states(
                &FleetConfig::default(),
                &report,
                &assignments,
                &mut EventBus(events),
            )
            .expect("native hook event read");
            let mapped = lane_observations(
                &report,
                &names,
                Some(&assignments),
                &states,
                (&BTreeMap::new(), &BTreeMap::new()),
                &mut BTreeMap::new(),
            );
            assert_eq!(
                mapped[0].observed, None,
                "an unproven observed ticket cannot confirm an assignment"
            );
        }
    }
}

#[cfg(test)]
mod rollout_tests {
    use super::*;
    use crate::fleet::activity::{Builds, Input, Observation as FactRead};
    use crate::fleet::contract::Fact;
    use ix_trace_rs::trace;

    /// Moves the fixture lane to the neutral host `host-a`.
    fn neutral_hosts(report: &mut FleetReport) {
        for row in &mut report.rows {
            row.lane = "host-a:qsl:code".into();
            row.host = "host-a".into();
        }
    }

    fn known<T>(value: T) -> FactRead<T> {
        FactRead {
            value: Some(value),
            unknown: None,
        }
    }

    fn idle_evidence(
        input: &Input,
        observed_ms: i64,
        recent_build_secs: u64,
    ) -> Option<(String, Option<i64>)> {
        crate::fleet::activity::idle_proof(input, observed_ms, recent_build_secs)
            .map(|proof| (proof.epoch, proof.proven_since_ms))
    }

    fn idle_input() -> Input {
        Input {
            turn: known(crate::fleet::evidence::TurnFacts {
                session_id: Fact::known("native-session".into(), 10_000),
                turn_open: Fact::known(false, 10_000),
                turn_started_at: Fact::known(Some(4_000), 10_000),
                turn_ended_at: Fact::known(Some(5_000), 10_000),
                last_record_at: Fact::known(Some(5_000), 10_000),
                open_tool_calls: Fact::known(Vec::new(), 10_000),
                live_children: Fact::known(Vec::new(), 10_000),
            }),
            workers: known(Vec::new()),
            builds: known(Builds::default()),
            ..Input::default()
        }
    }

    #[test]
    #[trace("FR-054-AC-3", "FR-054-AC-10")]
    fn fresh_native_and_owned_history_can_prove_idle_across_a_thirty_minute_check_gap() {
        let input = idle_input();
        let (_, since) =
            idle_evidence(&input, 10_000_000, 1800).expect("complete native/owned evidence");
        assert_eq!(since, Some(8_200_000));
        assert!(10_000_000 - since.expect("covered idle boundary") >= super::super::IDLE_AFTER_MS);
    }

    #[test]
    #[trace("FR-054-AC-3", "FR-054-AC-10")]
    fn recent_child_finish_prevents_inheriting_old_main_close_age() {
        let mut input = idle_input();
        let worker = crate::agents::WorkerObservation {
            id: crate::agents::AgentId("child".into()),
            parent_id: Some(crate::agents::AgentId("native-session".into())),
            agent_path: None,
            declared_depth: Some(1),
            role: crate::agents::WorkerRole::Worker,
            state: crate::agents::WorkerState::Completed,
            last_activity_at: Some(9_940),
            state_changed_at: Some(9_940),
            timestamp_unavailable_reason: None,
            observed_at: 10_000,
            source: crate::agents::EvidenceSource::Codex,
            provenance: Vec::new(),
            descendants_complete: true,
            issues: Vec::new(),
        };
        input.workers = known(vec![worker]);
        let (_, since) = idle_evidence(&input, 10_000_000, 1800).expect("known child completion");
        assert_eq!(since, Some(9_940_000));
        assert!(
            10_000_000 - since.expect("recent completion boundary") < super::super::IDLE_AFTER_MS
        );
        input.workers.value.as_mut().expect("known workers")[0].last_activity_at = None;
        assert!(
            idle_evidence(&input, 10_000_000, 1800).is_none(),
            "missing child history cannot prove old idle"
        );
        let internal = &mut input.workers.value.as_mut().expect("known workers")[0];
        internal.role = crate::agents::WorkerRole::Internal;
        internal.state = crate::agents::WorkerState::Unknown;
        internal.state_changed_at = None;
        assert!(
            idle_evidence(&input, 10_000_000, 1800)
                .expect("explicit internal rows do not own user work")
                .1
                .is_some()
        );
        input.workers.value.as_mut().expect("known workers")[0].role =
            crate::agents::WorkerRole::Unknown;
        assert!(
            idle_evidence(&input, 10_000_000, 1800).is_none(),
            "unknown roles cannot be silently discarded"
        );
    }

    #[test]
    #[trace("FR-054-AC-3", "FR-054-AC-10")]
    fn recent_build_finish_or_insufficient_history_window_cannot_backdate_idle() {
        let mut input = idle_input();
        input
            .builds
            .value
            .as_mut()
            .expect("build facts")
            .finished_recent = 1;
        let first = idle_evidence(&input, 10_000_000, 1800).expect("known recent build");
        let next = idle_evidence(&input, 10_001_000, 1800).expect("new current observation");
        assert_eq!(first.1, None);
        assert_ne!(
            first.0, next.0,
            "unknown completion time cannot carry a sampled idle run"
        );
        input
            .builds
            .value
            .as_mut()
            .expect("build facts")
            .finished_recent = 0;
        assert_eq!(
            idle_evidence(&input, 10_000_000, 300)
                .expect("known short build window")
                .1,
            None
        );
        input.builds.value.as_mut().expect("build facts").running = 1;
        assert!(idle_evidence(&input, 10_000_000, 1800).is_none());
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-10", "FR-054-AC-24")]
    fn unrelated_discovered_lane_defect_is_fenced_without_dropping_true_global_faults() {
        let mut report = tests::lane_report(ClassKind::Working, 1_000_000);
        neutral_hosts(&mut report);
        report.add_unreadable_lane_source(
            "relay.registry",
            "host-b:ea:code",
            "unregistered external lane".into(),
        );
        report.add_unreadable_source(
            crate::fleet::UnscopedSource::RelayCoverage,
            "global source read incomplete".into(),
        );
        let lanes = BTreeSet::from(["host-a:qsl:code".into()]);
        let faults = scoped_faults(&report, &lanes, &BTreeMap::new());
        assert!(!faults.keys().any(|key| key.contains("ea")));
        assert!(faults.contains_key("relay.coverage:program"));
    }

    fn pause_record(lane: &str) -> LanePauseRecord {
        LanePauseRecord {
            lane: lane.into(),
            until_ms: Some(2_000_000),
            reason: Some("quota resets at 18:00".into()),
            by: "host-a:qsl:plan".into(),
            at_ms: 900_000,
        }
    }

    #[test]
    #[trace("FR-054-AC-16")]
    fn a_paused_lane_raises_no_fault_and_its_host_faults_only_count_for_active_lanes() {
        let mut report = tests::lane_report(ClassKind::Paused, 1_000_000);
        neutral_hosts(&mut report);
        report.add_unreadable_lane_source("probe:turn", "host-a:qsl:code", "no session".into());
        report.defects.push(crate::fleet::Defect::for_host(
            crate::fleet::DefectKind::StaleSource,
            "prometheus",
            "host-a",
            "stale",
            1_000_000,
        ));
        report.add_unreadable_source(
            crate::fleet::UnscopedSource::Relay,
            "relay lane pauses: timeout".into(),
        );
        let lanes = BTreeSet::from(["host-a:qsl:code".to_owned()]);
        let pauses = BTreeMap::from([(
            "host-a:qsl:code".to_owned(),
            pause_record("host-a:qsl:code"),
        )]);
        let faults = scoped_faults(&report, &lanes, &pauses);
        assert_eq!(
            faults.keys().collect::<Vec<_>>(),
            ["relay:program"],
            "only the global source fault remains"
        );

        let lanes = BTreeSet::from(["host-a:qsl:code".to_owned(), "host-a:qsl:review".to_owned()]);
        let faults = scoped_faults(&report, &lanes, &pauses);
        assert!(faults.contains_key("prometheus:host-a"));
        assert!(!faults.contains_key("probe:turn:host-a:qsl:code"));
    }

    #[test]
    #[trace("FR-1570-AC-4", "FR-1571-AC-3", "FR-1571-AC-4")]
    fn same_activity_cut_preserves_known_evidence_and_requires_verified_empty_custody() {
        use crate::fleet::{
            activity::{Activity, IdleProof},
            signals::{RelayInput, Signals, governed_unscoped},
        };
        use crate::plan::authority::coordination::{ingress, obligation};
        let (mut db, scope) = obligation::vacancy_fixture();
        let lane = "host:work:lane";
        let session = "native";
        let idle = IdleProof {
            epoch: "closed-turn".into(),
            proven_since_ms: Some(5),
        };
        for (class, proof) in [
            (ClassKind::Working, false),
            (ClassKind::Dead, false),
            (ClassKind::Blocked, false),
            (ClassKind::Loop, false),
            (ClassKind::Stuck, false),
            (ClassKind::Idle, false),
            (ClassKind::Idle, true),
        ] {
            if proof {
                ingress::witness(
                    &mut db,
                    &scope.program,
                    &["Declaration", "Seat", "Custody"],
                    &(lane, session, 1u64, &idle),
                );
            }
            let mut report = tests::lane_report(class, 100);
            let row = &mut report.rows[0];
            row.lane = lane.into();
            row.session_id = Some(session.into());
            row.reason = Some(format!("reason {class:?}"));
            row.evidence = vec![crate::fleet::Evidence {
                item: format!("{class:?}"),
                source: "native".into(),
                ts_ms: Some(97),
            }];
            row.activity = Some(Activity {
                idle: (class == ClassKind::Idle).then(|| idle.clone()),
                phrases: vec![],
                diagnostics: Default::default(),
                sources: Default::default(),
                signals: Signals {
                    turn_open: Some(false),
                    relay_input: Some(RelayInput {
                        queued: 0,
                        in_flight: 0,
                        oldest_sent_at_ms: None,
                    }),
                    ..Default::default()
                },
            });
            assert!(governed_unscoped(row, &scope, |s, i, l| {
                obligation::unassigned_on(&mut db, &scope, l, s, i).ok()
            }));
            let decision = &row.activity.as_ref().unwrap().signals;
            let basis = decision.activity_basis.as_ref().unwrap();
            assert_eq!(basis.class, class);
            assert_eq!(basis.evidence, row.evidence);
            assert_eq!(basis.reason, row.reason);
            assert_eq!(decision.can_staff(), proof);
            assert_eq!(decision.next_duty(), None);
            assert_eq!(
                decision.continuation.as_ref().unwrap().status,
                if proof { "UNASSIGNED" } else { "UNKNOWN" }
            );
            let mut faults = BTreeMap::new();
            let lanes = lane_observations(
                &report,
                &[lane.to_owned()].into(),
                None,
                &BTreeMap::new(),
                (&BTreeMap::new(), &BTreeMap::new()),
                &mut faults,
            );
            assert!(faults.is_empty());
            assert_eq!(lanes[0].class, class);
            assert!(lanes[0].unavailable.is_none());
            let mut observed = lanes[0].clone();
            observed.assignments = Some(vec![]);
            let published = crate::coordinator::tests::published_activity(&scope, Some(observed));
            let persisted = published.lanes.iter().find(|l| l.lane == lane).unwrap();
            assert_eq!(persisted.class, class);
            assert_eq!(persisted.signals, lanes[0].signals);
            assert!(persisted.unavailable.is_none());
            if class != ClassKind::Idle {
                assert_eq!(published.result, crate::coordinator::ResultKind::Waiting);
            }
            assert_eq!(
                lanes[0].signals.as_ref(),
                report.rows[0].activity.as_ref().map(|a| &a.signals)
            );
            assert_eq!(
                lanes[0].idle_proven_since_ms,
                (class == ClassKind::Idle).then_some(5)
            );
        }
    }
    #[test]
    #[trace("FR-054-AC-16", "FR-054-AC-17")]
    fn a_paused_lane_is_observed_paused_even_without_fleet_evidence() {
        let report = tests::lane_report(ClassKind::Working, 1_000_000);
        let names = BTreeSet::from(["draco:qsl:code".to_owned(), "titan:qsl:code".to_owned()]);
        let pauses =
            BTreeMap::from([("titan:qsl:code".to_owned(), pause_record("titan:qsl:code"))]);
        let scope = crate::work_scope::Scope::new(
            vec![crate::work_scope::ScopeRef {
                kind: crate::work_scope::ScopeRefKind::Ticket,
                id: "QSL-7".into(),
                label: None,
            }],
            None,
            "test",
        );
        let scopes = BTreeMap::from([("draco:qsl:code".to_owned(), scope)]);
        let mut faults = BTreeMap::new();
        let lanes = lane_observations(
            &report,
            &names,
            None,
            &BTreeMap::new(),
            (&pauses, &scopes),
            &mut faults,
        );
        assert!(faults.is_empty(), "{faults:?}");
        let paused = lanes
            .iter()
            .find(|lane| lane.lane == "titan:qsl:code")
            .expect("lane");
        assert_eq!(paused.class, ClassKind::Paused);
        assert!(paused.unavailable.is_none());
        assert_eq!(paused.pause, Some(pause_record("titan:qsl:code")));
        let working = lanes
            .iter()
            .find(|lane| lane.lane == "draco:qsl:code")
            .expect("lane");
        assert_eq!(working.class, ClassKind::Working);
        assert_eq!(working.scope.as_ref().unwrap().tickets(), ["QSL-7"]);
    }

    #[test]
    #[trace("FR-054-AC-4", "FR-054-AC-10")]
    fn irrelevant_terminal_attachment_coverage_does_not_hide_proven_ready_candidate() {
        let (scope, mut snapshot, assignments) = tests::fixture();
        let mut terminal = snapshot.issues[0].clone();
        terminal.id = crate::IssueId("closed-ticket".into());
        terminal.identifier = "SWM-999".into();
        terminal.state_type = WorkflowStateType::Completed;
        terminal.state = "Completed".into();
        terminal.attachments_complete = false;
        terminal.blocked_by = vec![crate::IssueId("missing-irrelevant-old-blocker".into())];
        snapshot.issues.push(terminal);
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut GithubOwnership::default(),
            1_000_000,
        )
        .expect("fresh scoped inventory");
        assert!(
            inventory.evidence_complete,
            "irrelevant closed metadata does not fence current ready ownership"
        );
        assert_eq!(inventory.ready, ["SWM-101"]);
    }

    #[test]
    #[trace("FR-054-AC-4", "FR-054-AC-10")]
    fn incomplete_candidate_attachment_coverage_names_the_ticket_and_is_not_ready() {
        let (scope, mut snapshot, assignments) = tests::fixture();
        snapshot.issues[0].attachments_complete = false;
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            &mut GithubOwnership::default(),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(!inventory.evidence_complete);
        assert!(inventory.ready.is_empty());
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("SWM-101") && reason.contains("attachment"))
        );
    }
}
