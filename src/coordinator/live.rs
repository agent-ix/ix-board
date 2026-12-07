// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Non-consuming live reads for a configured program, reusing fleet facts and ready ordering.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use relay_core::Relay;
use relay_core::config::{CoreFlags, load_core};
use relay_work_wire::{LaneFocus, LanePauseRecord};

use crate::fleet::focus::Focus;
use crate::fleet::{ClassKind, FleetConfig, FleetReport, Sources, live};
use crate::program_review::ProgramScope;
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

#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-8", "FR-054-AC-14")]
pub(super) fn collect(
    program: &str,
    entry: &Program,
    timeout: Duration,
    status_requests: &[relay_core::StatusRequestId],
) -> Result<Observation, GuardError> {
    let started = Instant::now();
    let scope = ProgramScope::load(&entry.scope)
        .map_err(|error| GuardError::Configuration(error.to_string()))?;
    if !scope.program.eq_ignore_ascii_case(program)
        || scope.projects.is_empty()
        || scope.lanes.is_empty()
    {
        return Err(GuardError::Configuration(
            "scope must match the program and explicitly list projects and worker lanes".into(),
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
    let settings =
        crate::settings_value().map_err(|error| GuardError::Configuration(error.to_string()))?;
    let mut config =
        FleetConfig::from_toml(settings.as_ref(), std::env::var("IX_PROMETHEUS_URL").ok())
            .map_err(|error| GuardError::Configuration(error.to_string()))?;
    config.host_timeout = config.host_timeout.min(timeout);
    // Ticket keys come from this program's own Linear team, not the fleet's program.
    config.team_keys = scope.linear_team.iter().cloned().collect();
    let (relay_snapshot, mut receipts) = live::read_relay(config.host_timeout);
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
    let mut relay = connect(config.host_timeout)?;
    let agents = relay
        .agents()
        .map_err(|error| GuardError::Source(format!("coordinator binding: {error}")))?;
    let lane_list: Vec<String> = lane_names.iter().cloned().collect();
    let lane_events = crate::fleet::assign::AssignBus::lane_events_for(&mut relay, &lane_list);
    let replies = status_replies(&mut relay, status_requests);
    let no_events = BTreeMap::new();
    let settled = match &mut receipts.0 {
        Ok(read) => settle_orders(
            read,
            &lane_names,
            &agents.registrations,
            relay_now,
            &replies,
            lane_events.as_ref().unwrap_or(&no_events),
            &config.team_keys,
        ),
        Err(_) => Vec::new(),
    };
    timing("order_settlement", started.elapsed());
    let series: Option<Arc<dyn crate::fleet::SeriesSource>> =
        config.prometheus_url.as_ref().map(|url| {
            match live::PromHttp::new(url, config.host_timeout) {
                Ok(query) => Arc::new(live::PrometheusSeries { query })
                    as Arc<dyn crate::fleet::SeriesSource>,
                Err(error) => Arc::new(live::UnavailablePrometheus(error.to_string())),
            }
        });
    let (pauses, focuses) = relay_snapshot.as_ref().map_or_else(
        |_| (BTreeMap::new(), BTreeMap::new()),
        |snapshot| (snapshot.lane_pauses.clone(), snapshot.lane_focuses.clone()),
    );
    let sources = Sources {
        relay: relay_snapshot,
        series,
        receipts: &receipts,
    };
    // Unlike the public fleet command, this library entry point neither records a fleet
    // run nor completes pending assignment outcomes. Activity's shared evidence cache is reused.
    let mut report = crate::fleet::build_report(&config, &sources, local_now);
    report
        .rows
        .retain(|row| lane_names.contains(&row.lane.to_lowercase()));
    let mut faults = BTreeMap::new();
    let scoped_hosts: BTreeSet<_> = lane_names
        .iter()
        .filter_map(|lane| lane.split(':').next())
        .collect();
    config
        .hosts
        .retain(|host| scoped_hosts.contains(host.to_lowercase().as_str()));
    config
        .activity
        .hosts
        .retain(|host, _| scoped_hosts.contains(host.to_lowercase().as_str()));
    config
        .activity
        .linear_users
        .retain(|lane, _| lane_names.contains(&lane.to_lowercase()));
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
    let assignments = match relay.assignments() {
        Ok(lists) => Some(
            lists
                .into_iter()
                .map(|list| {
                    (
                        list.lane.to_lowercase(),
                        list.tickets
                            .into_iter()
                            .map(|ticket| ticket.id.to_uppercase())
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<BTreeMap<_, _>>(),
        ),
        Err(error) => {
            faults.insert("assignments".into(), bounded(&error.to_string(), 1000));
            None
        }
    };
    timing("binding_and_assignments", started.elapsed());
    let independent = Instant::now();
    let (observations, inventory_result) = std::thread::scope(|workers| {
        let inventory_read = workers.spawn(|| {
            let stage = Instant::now();
            let result = inventory(&scope, assignments.as_ref(), timeout);
            timing("inventory", stage.elapsed());
            result
        });
        let observations = crate::fleet::activity::collect(&config, &report);
        timing("activity", independent.elapsed());
        let inventory = inventory_read
            .join()
            .map_err(|_| GuardError::Source("inventory worker failed".into()))?;
        Ok::<_, GuardError>((observations, inventory))
    })?;
    crate::fleet::activity::enrich(&mut report, &config, observations);
    faults.extend(scoped_faults(&report, &lane_names, &pauses));
    report
        .rows
        .retain(|row| lane_names.contains(&row.lane.to_lowercase()));
    let focus_states = match (assignments.as_ref(), &lane_events) {
        (Some(assignments), Ok(events)) => {
            crate::fleet::focus::derive_states(&config, &report, assignments, events)
        }
        (Some(_), Err(reason)) => {
            faults.insert("lane_focus".into(), bounded(reason, 1000));
            BTreeMap::new()
        }
        (None, _) => BTreeMap::new(),
    };
    let mut lanes = lane_observations(
        &report,
        &lane_names,
        assignments.as_ref(),
        &focus_states,
        (&pauses, &focuses),
        &mut faults,
        config.activity.recent_build_secs,
    );
    attach_settled(&mut lanes, &settled);
    let mut inventory = match inventory_result {
        Ok(inventory) => inventory,
        Err(error) => Inventory {
            historical_ownership_gaps: Vec::new(),
            ownership_baseline_epoch_ms: None,
            ownership_baseline_proof_hash: None,
            observed_ms: local_now,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::new(),
            terminal_tickets: BTreeMap::new(),
            complete: false,
            unavailable: vec![bounded(&error.to_string(), 1000)],
        },
    };
    let baseline = receipts
        .0
        .as_ref()
        .map_err(|error| GuardError::Source(error.to_string()))
        .and_then(|read| {
            super::adoption::current_baseline(
                program,
                entry,
                &scope,
                &agents.registrations,
                read,
                &mut relay,
                timeout,
            )
        });
    apply_current_ownership(
        receipts.0.as_ref(),
        baseline.as_ref(),
        &mut lanes,
        &mut inventory,
        &mut faults,
    );
    for reason in &inventory.unavailable {
        faults.insert("scope_inventory".into(), reason.clone());
    }
    timing("total", started.elapsed());
    Ok(Observation {
        observed_ms: super::now_ms(),
        scope_revision: scope.report_revision(),
        binding,
        lanes,
        inventory,
        faults,
    })
}

/// Replies to the recorded status requests. An expired or unreadable request contributes none,
/// so its lanes' orders keep their unread state.
#[implements("FR-054-AC-14")]
fn status_replies(
    relay: &mut Relay,
    requests: &[relay_core::StatusRequestId],
) -> Vec<crate::fleet::settle::RequestReply> {
    requests
        .iter()
        .filter_map(|id| relay.status_snapshot(id).ok().flatten())
        .flat_map(|(request, replies)| {
            replies
                .into_iter()
                .map(move |reply| crate::fleet::settle::RequestReply {
                    request_created_at_ms: request.created_at_ms,
                    reply,
                })
        })
        .collect()
}

/// Most settled orders listed on one lane; older ones are counted, not listed.
const SETTLED_ORDERS_LISTED: usize = 20;

/// Lists each lane's settled orders, newest evidence first, at most [`SETTLED_ORDERS_LISTED`]
/// plus one line counting the omitted older ones.
#[implements("FR-054-AC-14")]
fn attach_settled(lanes: &mut [LaneObservation], settled: &[crate::fleet::settle::Settled]) {
    for lane in lanes {
        let mut own: Vec<&crate::fleet::settle::Settled> = settled
            .iter()
            .filter(|settled| settled.lane.eq_ignore_ascii_case(&lane.lane))
            .collect();
        own.sort_by_key(|settled| std::cmp::Reverse(settled.at_ms()));
        lane.settled_orders = own
            .iter()
            .take(SETTLED_ORDERS_LISTED)
            .map(|settled| bounded(&settled.reason(), 1000))
            .collect();
        if own.len() > SETTLED_ORDERS_LISTED {
            lane.settled_orders.push(format!(
                "{} older settled orders omitted",
                own.len() - SETTLED_ORDERS_LISTED
            ));
        }
    }
}

/// Settles each lane's unconfirmed orders with later evidence from its current verified session.
/// A lane without a verified registration and session ID settles nothing.
#[implements("FR-054-AC-14")]
fn settle_orders(
    read: &mut crate::fleet::ReceiptRead,
    lane_names: &BTreeSet<String>,
    registrations: &[relay_core::Registration],
    relay_now: i64,
    replies: &[crate::fleet::settle::RequestReply],
    events: &BTreeMap<String, Vec<crate::fleet::focus::FocusEvent>>,
    team_keys: &[String],
) -> Vec<crate::fleet::settle::Settled> {
    let lanes: Vec<(String, &relay_core::Registration)> = lane_names
        .iter()
        .filter_map(|lane| {
            verified_registration(registrations, lane, relay_now)
                .map(|registration| (lane.clone(), registration))
        })
        .collect();
    let sessions: Vec<crate::fleet::settle::LaneSession<'_>> = lanes
        .iter()
        .filter_map(|(lane, registration)| {
            Some(crate::fleet::settle::LaneSession {
                lane,
                agent: &registration.name,
                session_id: registration.session_id.as_ref()?.as_str(),
                replies,
                events: events.get(lane).map_or(&[][..], Vec::as_slice),
                team_keys,
            })
        })
        .collect();
    crate::fleet::settle::settle(read, &sessions)
}

#[implements("FR-054-AC-4", "FR-054-AC-11")]
fn apply_current_ownership(
    receipts: Result<&crate::fleet::ReceiptRead, &crate::fleet::SourceError>,
    baseline: Result<&super::roster::Baseline, &GuardError>,
    lanes: &mut [LaneObservation],
    inventory: &mut Inventory,
    faults: &mut BTreeMap<String, String>,
) {
    let Ok(read) = receipts else {
        apply_order_ownership(receipts, lanes, inventory, faults);
        return;
    };
    let mut current = read.clone();
    let retained_complete = read
        .retained_order_coverage
        .as_ref()
        .is_some_and(crate::fleet::RetainedOrderCoverage::is_complete);
    if retained_complete {
        current.truncated = false;
        current.skipped = 0;
        current.index_not_started = false;
        current.unread_coverage_limits.clear();
        current.unresolved.clear();
    }
    if let Some(coverage) = &read.retained_order_coverage {
        inventory.historical_ownership_gaps.extend(
            coverage
                .historical_gaps
                .iter()
                .take(128)
                .map(|gap| bounded(&format!("{gap:?}"), 1000)),
        );
    }
    if let Ok(baseline) = baseline {
        inventory.ownership_baseline_epoch_ms = Some(baseline.adopted_at_ms);
        inventory.ownership_baseline_proof_hash = Some(baseline.proof_hash.clone());
        current.retained_orders.retain(|order| {
            !released(
                baseline,
                &order.order_id,
                &order.recipient,
                order.enqueued_at_ms,
            )
        });
        // Current ownership has a separately validated roster. Keep historical uncertainty
        // observable without treating it as a missing post-baseline source.
        if retained_complete {
            faults.remove("relay.receipts:program");
        }
    }
    apply_order_ownership_verified(Ok(&current), lanes, inventory, faults, baseline.is_ok());
    if let Some(coverage) = &read.retained_order_coverage {
        for gap in &coverage.historical_gaps {
            let crate::fleet::RetainedOrderHistoricalGap::OutstandingOrderMissing { order } = gap
            else {
                continue;
            };
            if baseline.is_ok_and(|baseline| {
                released(
                    baseline,
                    &order.original_id,
                    &order.recipient,
                    order.enqueued_at_ms,
                )
            }) {
                continue;
            }
            if let Some(ticket) = order.expect_ticket.as_ref()
                && !inventory
                    .terminal_tickets
                    .contains_key(&ticket.to_uppercase())
            {
                inventory
                    .ready
                    .retain(|ready| !ready.eq_ignore_ascii_case(ticket));
            }
            let Some(lane) = lanes
                .iter_mut()
                .find(|lane| lane.lane.eq_ignore_ascii_case(&order.recipient))
            else {
                continue;
            };
            match order.expect_ticket.as_ref() {
                Some(ticket)
                    if inventory
                        .terminal_tickets
                        .contains_key(&ticket.to_uppercase()) => {}
                Some(ticket) => {
                    inventory
                        .ready
                        .retain(|ready| !ready.eq_ignore_ascii_case(ticket));
                    lane.pending_order_tickets.insert(ticket.to_uppercase());
                    if retained_complete {
                        lane.order_ownership = super::OrderOwnership::Pending;
                    }
                }
                None => {
                    lane.order_ownership = super::OrderOwnership::Unknown;
                    inventory.ready.clear();
                    inventory.complete = false;
                }
            }
        }
    }
    if baseline.is_ok() {
        for lane in lanes.iter() {
            if lane.order_ownership == super::OrderOwnership::Clear {
                faults.remove(&format!("relay.receipts:{}", lane.lane));
            }
        }
    }
    if let Err(error) = baseline {
        inventory.ready.clear();
        inventory.complete = false;
        let reason = bounded(&error.to_string(), 1000);
        inventory.unavailable.push(reason.clone());
        faults.insert("ownership_baseline".into(), reason);
    }
}

#[implements("FR-054-AC-11")]
fn released(
    baseline: &super::roster::Baseline,
    order_id: &str,
    lane: &str,
    enqueued_ms: i64,
) -> bool {
    enqueued_ms <= baseline.adopted_at_ms
        && baseline.roster.released_orders.iter().any(|released| {
            released.order_id == order_id
                && released.lane.eq_ignore_ascii_case(lane)
                && baseline.roster.lanes.iter().any(|worker| {
                    worker.lane.eq_ignore_ascii_case(lane)
                        && worker.worker_session_id == released.worker_session_id
                })
        })
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn apply_order_ownership(
    receipts: Result<&crate::fleet::ReceiptRead, &crate::fleet::SourceError>,
    lanes: &mut [LaneObservation],
    inventory: &mut Inventory,
    faults: &mut BTreeMap<String, String>,
) {
    apply_order_ownership_verified(receipts, lanes, inventory, faults, false);
}

#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-11")]
fn apply_order_ownership_verified(
    receipts: Result<&crate::fleet::ReceiptRead, &crate::fleet::SourceError>,
    lanes: &mut [LaneObservation],
    inventory: &mut Inventory,
    faults: &mut BTreeMap<String, String>,
    historical_verified: bool,
) {
    let mut unknown;
    let mut reserved = BTreeSet::new();
    match receipts {
        Ok(read) => {
            unknown = read.truncated
                || read.skipped > 0
                || read.index_not_started
                || !read.unread_coverage_limits.is_empty()
                || !read.unresolved.is_empty();
            for lane in lanes.iter_mut() {
                lane.pending_order_tickets.clear();
                lane.order_ownership = if unknown
                    || (lane.stale_order
                        && !historical_verified
                        && !read
                            .retained_orders
                            .iter()
                            .any(|order| order.recipient.eq_ignore_ascii_case(&lane.lane)))
                {
                    super::OrderOwnership::Unknown
                } else {
                    super::OrderOwnership::Clear
                };
            }
            for order in &read.retained_orders {
                if order.expect_ticket.as_ref().is_some_and(|ticket| {
                    inventory
                        .terminal_tickets
                        .contains_key(&ticket.to_uppercase())
                }) {
                    continue;
                }
                if let Some(ticket) = order
                    .expect_ticket
                    .as_ref()
                    .filter(|ticket| !ticket.is_empty())
                {
                    reserved.insert(ticket.to_uppercase());
                }
                if let Some(lane) = lanes
                    .iter_mut()
                    .find(|lane| lane.lane.eq_ignore_ascii_case(&order.recipient))
                {
                    if let Some(ticket) = order
                        .expect_ticket
                        .as_ref()
                        .filter(|ticket| !ticket.is_empty())
                    {
                        lane.pending_order_tickets.insert(ticket.to_uppercase());
                    }
                    lane.order_ownership = if order
                        .expect_ticket
                        .as_ref()
                        .is_none_or(|ticket| ticket.is_empty())
                    {
                        super::OrderOwnership::Unknown
                    } else if lane.order_ownership == super::OrderOwnership::Clear {
                        super::OrderOwnership::Pending
                    } else {
                        lane.order_ownership
                    };
                    if lane.order_ownership == super::OrderOwnership::Unknown {
                        faults.entry(format!("relay.receipts:{}", lane.lane)).or_insert_with(||
                            "pending relay order ownership must be reconciled without replaying work".into());
                    }
                    if order
                        .expect_ticket
                        .as_ref()
                        .is_none_or(|ticket| ticket.is_empty())
                    {
                        unknown = true;
                    }
                }
            }
        }
        Err(_) => unknown = true,
    }
    inventory
        .ready
        .retain(|ticket| !reserved.contains(&ticket.to_uppercase()));
    if unknown {
        for lane in lanes {
            lane.order_ownership = super::OrderOwnership::Unknown;
        }
        inventory.ready.clear();
        inventory.complete = false;
        inventory
            .unavailable
            .push("relay pending-order ticket ownership or coverage is unavailable".into());
    }
}

/// Fleet defects that concern the scoped lanes. A paused lane is parked: its own defects, and
/// host defects of a host whose scoped lanes are all paused, are left out.
#[implements("FR-054-AC-2", "FR-054-AC-10", "FR-054-AC-16")]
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
    "FR-054-AC-17"
)]
fn lane_observations(
    report: &FleetReport,
    lane_names: &BTreeSet<String>,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    focus_states: &BTreeMap<String, Focus>,
    (pauses, focuses): (
        &BTreeMap<String, LanePauseRecord>,
        &BTreeMap<String, LaneFocus>,
    ),
    faults: &mut BTreeMap<String, String>,
    recent_build_secs: u64,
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
                Some(row)
                    if matches!(
                        row.class,
                        ClassKind::Unknown
                            | ClassKind::Unreachable
                            | ClassKind::Dead
                            | ClassKind::Blocked
                            | ClassKind::Loop
                            | ClassKind::Stuck
                    ) =>
                {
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
                .and_then(|activity| {
                    idle_evidence(&activity.sources, report.run_ms, recent_build_secs)
                });
            LaneObservation {
                lane: name.clone(),
                class: if pause.is_some() {
                    ClassKind::Paused
                } else {
                    row.map_or(ClassKind::Unknown, |row| row.class)
                },
                focus: focus_states
                    .get(name)
                    .and_then(|focus| focus.ticket())
                    .map(str::to_owned),
                assignments: assignments
                    .as_ref()
                    .map(|lists| lists.get(name).cloned().unwrap_or_default()),
                unavailable,
                stale_order: row.is_some_and(|row| row.stale_order),
                idle_epoch: idle.as_ref().map(|(epoch, _)| epoch.clone()),
                idle_proven_since_ms: idle.and_then(|(_, since)| since),
                order_ownership: super::OrderOwnership::Unknown,
                pending_order_tickets: BTreeSet::new(),
                settled_orders: Vec::new(),
                pause,
                lane_focus: focuses.get(name.as_str()).map(|focus| focus.target.clone()),
                focus_check: None,
            }
        })
        .collect()
}

#[implements("FR-054-AC-2", "FR-054-AC-3")]
fn closed_epoch(turn: &crate::fleet::evidence::TurnFacts) -> Option<String> {
    if turn.turn_open.value() != Some(&false) {
        return None;
    }
    let session = turn.session_id.value()?;
    if session.is_empty() {
        return None;
    }
    let ended = turn.turn_ended_at.value()?.as_ref()?;
    super::digest(&(session, ended)).ok()
}

#[implements("FR-054-AC-3", "FR-054-AC-10")]
fn idle_evidence(
    input: &crate::fleet::activity::Input,
    observed_ms: i64,
    recent_build_secs: u64,
) -> Option<(String, Option<i64>)> {
    if input.turn.unknown.is_some()
        || input.workers.unknown.is_some()
        || input.builds.unknown.is_some()
    {
        return None;
    }
    let turn = input.turn.value.as_ref()?;
    let native = closed_epoch(turn)?;
    let ended = *turn.turn_ended_at.value()?.as_ref()?;
    let last_record = *turn.last_record_at.value()?.as_ref()?;
    if !input.worker_partial.is_empty()
        || turn
            .live_children
            .value()?
            .iter()
            .any(|worker| worker.role != crate::agents::WorkerRole::Internal)
        || !turn.open_tool_calls.value()?.is_empty()
    {
        return None;
    }
    let mut watermark = ended.max(last_record);
    for worker in input.workers.value.as_ref()? {
        if worker.role == crate::agents::WorkerRole::Internal {
            continue;
        }
        if !worker.descendants_complete
            || matches!(
                worker.state,
                crate::agents::WorkerState::Running
                    | crate::agents::WorkerState::Waiting
                    | crate::agents::WorkerState::Unknown
            )
        {
            return None;
        }
        watermark = watermark
            .max(worker.last_activity_at?)
            .max(worker.state_changed_at?);
    }
    let builds = input.builds.value.as_ref()?;
    if builds.running > 0 || builds.queued > 0 || builds.processes > 0 {
        return None;
    }
    let watermark = i64::try_from(watermark).ok()?.checked_mul(1000)?;
    if watermark > observed_ms {
        return None;
    }
    // The shared policy supplies the recent-build window. Its producer
    // classifies finished requests over that complete window; a recent finish with no
    // exact timestamp cannot justify carrying an older native idle boundary.
    let window_ms = i64::try_from(recent_build_secs).ok()?.checked_mul(1000)?;
    let proof = (builds.finished_recent == 0 && window_ms >= super::IDLE_AFTER_MS)
        .then_some(watermark.max(observed_ms.saturating_sub(window_ms)));
    let epoch = super::digest(&(native, watermark, proof.is_none().then_some(observed_ms))).ok()?;
    Some((epoch, proof))
}

pub(super) fn connect(timeout: Duration) -> Result<Relay, GuardError> {
    let settings =
        load_core(CoreFlags::default()).map_err(|error| GuardError::Source(error.to_string()))?;
    Relay::connect(&settings.url.value, timeout)
        .map(|relay| relay.with_prefix(settings.prefix.value.clone()))
        .map_err(|error| GuardError::Source(error.to_string()))
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn inventory(
    scope: &ProgramScope,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    timeout: Duration,
) -> Result<Inventory, GuardError> {
    let started = Instant::now();
    let (snapshot, github) = std::thread::scope(|workers| {
        let github_read = workers.spawn(|| {
            let result = crate::reconcile::collect_open_github_evidence(
                scope.repos.iter().map(|repo| repo.name.clone()),
            )
            .map_err(|error| error.to_string());
            timing("github", started.elapsed());
            result
        });
        let workspace = read_workspace(timeout);
        timing("workspace", started.elapsed());
        let github = github_read
            .join()
            .map_err(|_| GuardError::Source("GitHub inventory worker failed".into()))?;
        Ok::<_, GuardError>((workspace?, github))
    })?;
    evaluate_inventory(
        scope,
        &snapshot,
        assignments,
        github.as_ref().map_err(String::as_str),
        super::now_ms(),
    )
}

#[implements("FR-054-AC-2", "FR-054-AC-8")]
fn read_workspace(timeout: Duration) -> Result<crate::WorkspaceSnapshot, GuardError> {
    let source =
        LinearGraphQlSource::from_env().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut service =
        ReadService::open_default(source).map_err(|error| GuardError::Source(error.to_string()))?;
    service
        .workspace_snapshot_bounded(&ReadPolicy {
            max_age: Duration::from_secs(120),
            deadline: timeout,
        })
        .map_err(|error| GuardError::Source(error.to_string()))
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn evaluate_inventory(
    scope: &ProgramScope,
    snapshot: &crate::WorkspaceSnapshot,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    github: Result<&crate::reconcile::ReconcileEvidence, &str>,
    now: i64,
) -> Result<Inventory, GuardError> {
    let observed_ms = snapshot.fetched_at.saturating_mul(1000);
    if observed_ms > now || now.saturating_sub(observed_ms) > 120_000 {
        return Err(GuardError::Source(
            "workspace inventory is stale or future dated".into(),
        ));
    }
    let project_ids = scope
        .projects
        .iter()
        .map(|placement| {
            crate::reconcile::resolve_project(snapshot, &placement.name)
                .map(|project| project.id.clone())
                .map_err(|error| GuardError::Source(error.to_string()))
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    let scoped = snapshot
        .issues
        .iter()
        .filter(|issue| {
            issue
                .project_id
                .as_ref()
                .is_some_and(|id| project_ids.contains(id))
        })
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
        crate::reference_warnings::focus_warnings(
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
    let queue = crate::ready_queue_for(snapshot, |issue| {
        issue
            .project_id
            .as_ref()
            .is_some_and(|id| project_ids.contains(id))
    })
    .map_err(|error| GuardError::Source(error.to_string()))?;
    let github = match github {
        Ok(evidence) => Some(evidence),
        Err(error) => {
            unavailable.push(bounded(error, 1000));
            None
        }
    };
    let common_ownership_known =
        assignments.is_some() && github.is_some() && !scope.repos.is_empty();
    let owned: BTreeSet<_> = assignments
        .into_iter()
        .flat_map(|lists| lists.values())
        .flatten()
        .map(|ticket| ticket.to_uppercase())
        .collect();
    let mut ready = Vec::new();
    for candidate in queue {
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
        let open_pr = github.as_ref().is_some_and(|evidence| {
            evidence.pull_requests.values().flatten().any(|pr| {
                contains_ticket(&pr.head_ref_name, &issue.identifier)
                    || contains_ticket(&pr.title, &issue.identifier)
            })
        }) || issue.pull_requests.iter().any(|pr| {
            matches!(
                pr.status,
                crate::PullRequestStatus::Open | crate::PullRequestStatus::Draft
            )
        });
        let branch = github.as_ref().is_some_and(|evidence| {
            evidence
                .branches
                .values()
                .flatten()
                .any(|branch| contains_ticket(branch, &issue.identifier))
        });
        if owned.contains(&issue.identifier.to_uppercase())
            || issue.state_type == WorkflowStateType::Started
            || open_pr
        {
            continue;
        }
        if branch
            || issue
                .pull_requests
                .iter()
                .any(|pr| pr.status == crate::PullRequestStatus::Unknown)
        {
            unavailable.push(format!("{} has unresolved branch/PR ownership; a branch alone does not prove a live worker", issue.identifier));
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
        historical_ownership_gaps: Vec::new(),
        ownership_baseline_epoch_ms: None,
        ownership_baseline_proof_hash: None,
        observed_ms,
        ready,
        open_tickets,
        member_tickets,
        terminal_tickets,
        complete: unavailable.is_empty(),
        unavailable,
    })
}

fn contains_ticket(text: &str, ticket: &str) -> bool {
    let text = text.to_uppercase();
    let ticket = ticket.to_uppercase();
    text.match_indices(&ticket).any(|(index, _)| {
        let before = text[..index].chars().next_back();
        let after = text[index.saturating_add(ticket.len())..].chars().next();
        before.is_none_or(|ch| !ch.is_ascii_alphanumeric())
            && after.is_none_or(|ch| !ch.is_ascii_alphanumeric())
    })
}

fn bounded(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_review::{ProjectPlacement, RepositoryRef};
    use crate::reconcile::ReconcileEvidence;
    use crate::{Issue, Project, ProjectId, TeamKey, WorkspaceSnapshot};
    use ix_trace_rs::trace;

    struct EventBus(Vec<crate::fleet::focus::FocusEvent>);

    impl crate::fleet::assign::AssignBus for EventBus {
        fn registry(&mut self) -> Result<crate::fleet::assign::RegistryView, String> {
            panic!("focus reads must use the already scoped report")
        }
        fn assignments(&mut self) -> Result<Vec<relay_core::assignment::AssignmentList>, String> {
            panic!("focus reads must use the already fetched assignment lists")
        }
        fn send_order(
            &mut self,
            _: &relay_core::Message,
            _: &relay_core::receipts::OrderSpec,
        ) -> Result<Vec<relay_core::AgentName>, String> {
            panic!("focus reads must not send orders")
        }
        fn receipts_since(
            &mut self,
            _: i64,
        ) -> Result<Vec<relay_core::receipts::ReceiptEvent>, String> {
            panic!("focus reads must not inspect unrelated receipts")
        }
        fn write_list(
            &mut self,
            _: &relay_core::assignment::AssignWriter,
            _: &str,
            _: Vec<relay_core::assignment::AssignedTicket>,
            _: &str,
        ) -> Result<relay_core::assignment::AssignmentList, String> {
            panic!("focus reads must not write assignment lists")
        }
        fn lane_events(&mut self, _: &str) -> Result<Vec<crate::fleet::focus::FocusEvent>, String> {
            Ok(self.0.clone())
        }
    }

    pub(super) fn lane_report(class: ClassKind, at: i64) -> FleetReport {
        FleetReport {
            schema_version: crate::fleet::SCHEMA_VERSION,
            complete: true,
            run_ms: at,
            rows: vec![crate::fleet::LaneRow {
                activity: None,
                lane: "draco:qsl:code".into(),
                session_id: None,
                state_evidence: None,
                host: "draco".into(),
                class,
                reason: None,
                stale_order: false,
                contradictions: Vec::new(),
                state_age_secs: None,
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                focus: None,
                lane_focus: None,
                pause: None,
                thresholds_defaulted: false,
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
                historical_ownership_gaps: Vec::new(),
                ownership_baseline_epoch_ms: None,
                ownership_baseline_proof_hash: None,
                observed_ms: at,
                ready: Vec::new(),
                open_tickets: BTreeMap::from([("SWM-101".into(), "Coding".into())]),
                member_tickets: BTreeSet::from(["SWM-101".into()]),
                terminal_tickets: BTreeMap::new(),
                complete: true,
                unavailable: Vec::new(),
            },
            faults: BTreeMap::new(),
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
            program: "qsl".into(),
            linear_team: None,
            herdr_workspace: None,
            coordinator: None,
            orchestrator: None,
            planner: None,
            plan: None,
            initiatives: Vec::new(),
            projects: vec![ProjectPlacement {
                name: project.name.clone(),
                primary_initiative: "scope".into(),
                also_in: Vec::new(),
            }],
            repos: vec![RepositoryRef {
                name: "agent-ix/reconcile-demo".into(),
                purpose: "ownership".into(),
            }],
            lanes: Vec::new(),
            out_of_scope: Vec::new(),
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
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn shared_human_assignee_does_not_hide_unowned_ready_work() {
        let (scope, snapshot, assignments) = fixture();
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("complete inventory");
        assert!(inventory.complete);
        assert_eq!(inventory.ready, ["SWM-101"]);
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
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(!inventory.complete);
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
        let mut github = ReconcileEvidence::default();
        github.branches.insert(
            "agent-ix/reconcile-demo".into(),
            vec!["old/swm-101-abandoned".into()],
        );
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            Ok(&github),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(!inventory.complete);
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
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("complete multi-team inventory");
        assert!(inventory.complete);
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
            closed_epoch(&turn),
            None,
            "Known(None) is absence of turn closure"
        );
        turn.turn_ended_at = Fact::known(Some(900), 1000);
        assert!(closed_epoch(&turn).is_some());
        turn.turn_open = Fact::known(true, 1000);
        assert_eq!(
            closed_epoch(&turn),
            None,
            "an open turn cannot establish idle continuity"
        );
    }

    #[test]
    #[trace("FR-037-AC-1", "FR-054-AC-2", "FR-054-AC-6")]
    fn native_hook_focus_flows_through_the_live_mapper_and_resolves_assigned_idle() {
        let directory = tempfile::tempdir().expect("scratch directory");
        let mut store = super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
            .expect("scratch store");
        let entry = Program {
            coordinator: "draco:qsl:plan".into(),
            scope: "/tmp/unit-scope.toml".into(),
            enforce: false,
        };
        let mut last = None;
        for at in [1_000_000, 1_300_000, 1_600_000] {
            let idle = LaneObservation {
                lane: "draco:qsl:code".into(),
                class: ClassKind::Idle,
                focus: None,
                assignments: Some(vec!["SWM-101".into()]),
                unavailable: None,
                stale_order: false,
                idle_epoch: Some("native-closed-turn".into()),
                idle_proven_since_ms: None,
                order_ownership: super::super::OrderOwnership::Clear,
                pending_order_tickets: BTreeSet::new(),
                settled_orders: Vec::new(),
                pause: None,
                lane_focus: None,
                focus_check: None,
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
            report.rows[0].focus, None,
            "fleet rows do not derive focus themselves"
        );
        let assignments = BTreeMap::from([("draco:qsl:code".into(), vec!["SWM-101".into()])]);
        let names = BTreeSet::from(["draco:qsl:code".into()]);
        let mut bus = EventBus(vec![crate::fleet::focus::FocusEvent {
            server_ms: at - 1,
            cwd: "/work/SWM-999".into(),
            branch: "swm-101-implementation".into(),
            session: String::new(),
        }]);
        let states = crate::fleet::focus::read_states(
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
            1800,
        );
        assert!(faults.is_empty());
        assert_eq!(mapped[0].focus.as_deref(), Some("SWM-101"));
        let mut observation = guard_observation(at, mapped);
        apply_order_ownership(
            Ok(&crate::fleet::ReceiptRead::default()),
            &mut observation.lanes,
            &mut observation.inventory,
            &mut observation.faults,
        );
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
                crate::fleet::focus::FocusEvent {
                    server_ms: 1_899_000,
                    cwd: "/work".into(),
                    branch: "swm-101-first".into(),
                    session: String::new(),
                },
                crate::fleet::focus::FocusEvent {
                    server_ms: 1_899_500,
                    cwd: "/work".into(),
                    branch: "swm-102-second".into(),
                    session: String::new(),
                },
            ],
        ] {
            let states = crate::fleet::focus::read_states(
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
                1800,
            );
            assert_eq!(
                mapped[0].focus, None,
                "unproven exact focus cannot confirm an assignment"
            );
        }
    }
}

#[cfg(test)]
mod rollout_tests {
    use super::*;
    use crate::fleet::activity::{Builds, Input, Observation as FactRead};
    use crate::fleet::contract::Fact;
    use crate::reconcile::ReconcileEvidence;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-4", "FR-054-AC-11")]
    fn verified_current_roster_keeps_historical_gaps_visible_without_poisoning_current_staffing() {
        let baseline: super::super::roster::Baseline = serde_json::from_value(serde_json::json!({
            "schema_version":1,"coordinator":"draco:qsl:arch","coordinator_session_id":"coor","scope_revision":"scope","adopted_at_ms":1000,"retained_lower_ms":500,
            "roster":{"schema_version":1,"status_request_ids":["fresh-status"],"complete_held_and_queued":true,"staffing_paused":true,
                "lanes":[{"lane":"draco:qsl:qsl-gate","worker_session_id":"worker","status_agent":"worker","held_tickets":[],"queued_tickets":[],"evidence_refs":["reply:fresh-status/worker"],"expected_plan_version":{"state":"never_written"}}],"released_orders":[]},
            "plans":{},"assignment_cursor":"1000-0","proof_hash":"already-verified-by-current-baseline"
        })).expect("verified baseline boundary fixture");
        let read = crate::fleet::ReceiptRead {
            retained_order_coverage: Some(crate::fleet::RetainedOrderCoverage {
                available: true,
                since_ms: 500,
                until_ms: 1_000_000,
                oldest_available_ms: Some(500),
                skipped: 0,
                unavailable_reason: None,
                historical_gaps: vec![
                    crate::fleet::RetainedOrderHistoricalGap::BeforeRetainedWindow {
                        until_exclusive_ms: 500,
                    },
                ],
            }),
            unread_coverage_limits: vec!["historical ownership is not all-time coverage".into()],
            ..crate::fleet::ReceiptRead::default()
        };
        let mut lanes = vec![LaneObservation {
            lane: "draco:qsl:qsl-gate".into(),
            class: ClassKind::Idle,
            focus: None,
            assignments: Some(Vec::new()),
            unavailable: None,
            stale_order: true,
            idle_epoch: Some("closed".into()),
            idle_proven_since_ms: Some(0),
            order_ownership: super::super::OrderOwnership::Unknown,
            pending_order_tickets: BTreeSet::new(),
            settled_orders: Vec::new(),
            pause: None,
            lane_focus: None,
            focus_check: None,
        }];
        let mut inventory = Inventory {
            ownership_baseline_epoch_ms: None,
            ownership_baseline_proof_hash: None,
            historical_ownership_gaps: Vec::new(),
            observed_ms: 1_000_000,
            ready: vec!["QSL-1".into()],
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::from(["QSL-1".into()]),
            terminal_tickets: BTreeMap::new(),
            complete: true,
            unavailable: Vec::new(),
        };
        let mut faults = BTreeMap::from([
            ("relay.receipts:program".into(), "historical gap".into()),
            (
                "relay.receipts:draco:qsl:qsl-gate".into(),
                "historical expiry".into(),
            ),
        ]);
        apply_current_ownership(
            Ok(&read),
            Ok(&baseline),
            &mut lanes,
            &mut inventory,
            &mut faults,
        );
        assert_eq!(inventory.ownership_baseline_epoch_ms, Some(1000));
        assert_eq!(inventory.ready, ["QSL-1"]);
        assert_eq!(inventory.historical_ownership_gaps.len(), 1);
        assert!(faults.is_empty());
        assert_eq!(
            lanes[0].order_ownership,
            super::super::OrderOwnership::Clear
        );
        assert!(
            lanes[0].stale_order,
            "raw transport diagnostics remain intact"
        );
        let mut foreign = read.clone();
        foreign
            .retained_order_coverage
            .as_mut()
            .expect("coverage")
            .historical_gaps
            .push(
                crate::fleet::RetainedOrderHistoricalGap::OutstandingOrderMissing {
                    order: relay_core::receipts::ExpiredOrderState {
                        original_id: "foreign-current-owner".into(),
                        recipient: "draco:other:code".into(),
                        expect_ticket: Some("QSL-1".into()),
                        enqueued_at_ms: 100,
                        deadline_ms: 200,
                        expired_at_ms: 300,
                        delivered_before_expiry: true,
                        last_state: "delivered".into(),
                        escalation: relay_core::receipts::OrderEscalationState::Pending,
                    },
                },
            );
        let mut foreign_inventory = inventory.clone();
        apply_current_ownership(
            Ok(&foreign),
            Ok(&baseline),
            &mut lanes.clone(),
            &mut foreign_inventory,
            &mut faults.clone(),
        );
        assert!(
            foreign_inventory.ready.is_empty(),
            "known ownership outside the worker scope still reserves its exact candidate globally"
        );
        let directory = tempfile::tempdir().expect("state");
        let mut store = super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
            .expect("store");
        let entry = Program {
            coordinator: "draco:qsl:arch".into(),
            scope: "/tmp/unit".into(),
            enforce: false,
        };
        let state = super::super::roster::RosterState {
            baseline: baseline.clone(),
            verified_plans: BTreeMap::new(),
            assignment_cursor: "1000-0".into(),
        };
        rusqlite::Connection::open(directory.path().join("guard.sqlite3"))
            .expect("proof fixture")
            .execute(
                "INSERT INTO guard_rosters(coordinator,program,evidence) VALUES(?1,?2,?3)",
                rusqlite::params![
                    entry.coordinator,
                    "qsl",
                    serde_json::to_string(&state).expect("typed baseline")
                ],
            )
            .expect("active baseline");
        let observation = Observation {
            observed_ms: 1_000_000,
            scope_revision: "scope".into(),
            binding: Some(Binding {
                session_id: "coor".into(),
                pane: "native-pane".into(),
                verified_at_ms: 1_000_000,
            }),
            lanes,
            inventory,
            faults,
        };
        let report = store
            .observe("qsl", &entry, observation.clone())
            .expect("current proof report");
        assert!(report.findings.iter().any(|finding| finding.kind
            == super::super::ConditionKind::NeedsAssignment
            && finding.eligible));
        let mut exhausted = observation;
        exhausted.inventory.ready.clear();
        assert_eq!(
            store
                .observe("qsl", &entry, exhausted)
                .expect("complete exhausted current pool")
                .result,
            super::super::ResultKind::NoReadyWork
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn typed_pending_order_reserves_candidate_and_ticketless_scoped_order_is_unknown() {
        let mut inventory = Inventory {
            historical_ownership_gaps: Vec::new(),
            ownership_baseline_epoch_ms: None,
            ownership_baseline_proof_hash: None,
            observed_ms: 1_000_000,
            ready: vec!["QSL-4034".into(), "QSL-4035".into()],
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::new(),
            terminal_tickets: BTreeMap::new(),
            complete: true,
            unavailable: Vec::new(),
        };
        let mut lanes = vec![LaneObservation {
            lane: "draco:qsl:qsl-gate".into(),
            class: ClassKind::Idle,
            focus: None,
            assignments: Some(Vec::new()),
            unavailable: None,
            stale_order: false,
            idle_epoch: Some("native-closed-turn".into()),
            idle_proven_since_ms: Some(0),
            order_ownership: super::super::OrderOwnership::Unknown,
            pending_order_tickets: BTreeSet::new(),
            settled_orders: Vec::new(),
            pause: None,
            lane_focus: None,
            focus_check: None,
        }];
        let mut read = crate::fleet::ReceiptRead::default();
        read.retained_orders.push(relay_core::receipts::OrderState {
            receipt_state: Some("delivered".into()),
            order_id: "native-order".into(),
            sender: "draco:qsl:arch".into(),
            recipient: "draco:qsl:qsl-gate".into(),
            receipt_target: "native-target".into(),
            expect_ticket: Some("qsl-4034".into()),
            ack_ms: 60_000,
            deadline_at: 900_000,
            enqueued_at_ms: 800_000,
            delivered_at_ms: Some(800_100),
            acted_at_ms: Some(800_200),
            state: "acted".into(),
            expired: true,
        });
        let mut faults = BTreeMap::new();
        apply_order_ownership(Ok(&read), &mut lanes, &mut inventory, &mut faults);
        assert_eq!(inventory.ready, ["QSL-4035"]);
        assert_eq!(
            lanes[0].order_ownership,
            super::super::OrderOwnership::Pending
        );
        assert!(
            lanes[0].unavailable.is_none(),
            "Store evaluates the known obligation against its effective head"
        );
        assert_eq!(lanes[0].assignments, Some(Vec::new()));
        assert!(
            faults.is_empty(),
            "known order association alone is not a source failure"
        );
        for (expected, class, actionable) in [
            (Some("QSL-4034"), ClassKind::Idle, true),
            (Some("QSL-4035"), ClassKind::Idle, false),
            (None, ClassKind::Idle, false),
            (Some("QSL-4034"), ClassKind::Working, false),
        ] {
            let mut scoped_read = read.clone();
            scoped_read.retained_orders[0].expect_ticket = expected.map(str::to_owned);
            let mut scoped_lanes = lanes.clone();
            scoped_lanes[0].class = class;
            scoped_lanes[0].assignments = Some(vec!["QSL-4034".into()]);
            scoped_lanes[0].focus = Some("QSL-4034".into());
            let mut scoped_inventory = inventory.clone();
            scoped_inventory.ready.clear();
            scoped_inventory.member_tickets.insert("QSL-4034".into());
            let mut scoped_faults = BTreeMap::new();
            apply_order_ownership(
                Ok(&scoped_read),
                &mut scoped_lanes,
                &mut scoped_inventory,
                &mut scoped_faults,
            );
            let directory = tempfile::tempdir().expect("store directory");
            let mut store =
                super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
                    .expect("store");
            let result = store
                .observe(
                    "qsl",
                    &Program {
                        coordinator: "draco:qsl:arch".into(),
                        scope: "/tmp/unit-scope".into(),
                        enforce: true,
                    },
                    Observation {
                        observed_ms: 1_000_000,
                        scope_revision: "unit".into(),
                        binding: Some(Binding {
                            session_id: "native-coordinator".into(),
                            pane: "native-pane".into(),
                            verified_at_ms: 1_000_000,
                        }),
                        lanes: scoped_lanes,
                        inventory: scoped_inventory,
                        faults: scoped_faults,
                    },
                )
                .expect("source-backed ownership observation");
            assert_eq!(
                result.findings.iter().any(|finding| finding.kind
                    == super::super::ConditionKind::AssignedIdle
                    && finding.eligible),
                actionable,
                "{expected:?} {class:?}"
            );
            assert!(
                result
                    .findings
                    .iter()
                    .all(|finding| finding.kind != super::super::ConditionKind::NeedsAssignment)
            );
            if class == ClassKind::Working {
                assert_eq!(result.result, super::super::ResultKind::Waiting);
                assert!(result.findings.is_empty());
            }
        }
        let mut terminal_inventory = inventory.clone();
        terminal_inventory
            .terminal_tickets
            .insert("QSL-4034".into(), WorkflowStateType::Completed);
        let mut terminal_lanes = lanes.clone();
        terminal_lanes[0].stale_order = true;
        terminal_lanes[0].unavailable = None;
        apply_order_ownership(
            Ok(&read),
            &mut terminal_lanes,
            &mut terminal_inventory,
            &mut BTreeMap::new(),
        );
        assert_eq!(
            terminal_lanes[0].order_ownership,
            super::super::OrderOwnership::Clear
        );
        assert!(terminal_lanes[0].unavailable.is_none());
        for missing_older_order in [false, true] {
            let directory = tempfile::tempdir().expect("coverage store directory");
            let mut store =
                super::super::store::Store::open(&directory.path().join("guard.sqlite3"))
                    .expect("coverage store");
            let mut coverage_read = read.clone();
            if missing_older_order {
                coverage_read.unread_coverage_limits.push(
                    "outstanding order older for draco:qsl:qsl-gate is absent from retained window"
                        .into(),
                );
            }
            let mut last = None;
            for at in [1_000_000, 1_300_000, 1_600_000] {
                let mut covered_lanes = terminal_lanes.clone();
                let mut covered_inventory = terminal_inventory.clone();
                covered_inventory.observed_ms = at;
                let mut covered_faults = BTreeMap::new();
                apply_order_ownership(
                    Ok(&coverage_read),
                    &mut covered_lanes,
                    &mut covered_inventory,
                    &mut covered_faults,
                );
                assert_eq!(covered_inventory.complete, !missing_older_order);
                assert_eq!(
                    covered_lanes[0].order_ownership,
                    if missing_older_order {
                        super::super::OrderOwnership::Unknown
                    } else {
                        super::super::OrderOwnership::Clear
                    }
                );
                last = Some(
                    store
                        .observe(
                            "qsl",
                            &Program {
                                coordinator: "draco:qsl:arch".into(),
                                scope: "/tmp/unit-scope".into(),
                                enforce: true,
                            },
                            Observation {
                                observed_ms: at,
                                scope_revision: "unit".into(),
                                binding: Some(Binding {
                                    session_id: "native-coordinator".into(),
                                    pane: "native-pane".into(),
                                    verified_at_ms: at,
                                }),
                                lanes: covered_lanes,
                                inventory: covered_inventory,
                                faults: covered_faults,
                            },
                        )
                        .expect("coverage observation"),
                );
            }
            let result = last.expect("mature coverage result");
            assert_eq!(
                result.findings.iter().any(|finding| finding.kind
                    == super::super::ConditionKind::NeedsAssignment
                    && finding.eligible),
                !missing_older_order,
                "a newer terminal row cannot erase an older coverage gap"
            );
            if missing_older_order {
                assert_eq!(result.result, super::super::ResultKind::Unknown);
            }
        }
        read.retained_orders[0].expect_ticket = None;
        apply_order_ownership(Ok(&read), &mut lanes, &mut inventory, &mut faults);
        assert!(inventory.ready.is_empty());
        assert!(!inventory.complete);
        assert_eq!(
            faults.len(),
            1,
            "one receipt cause must retain one source condition"
        );
    }

    fn known<T>(value: T) -> FactRead<T> {
        FactRead {
            value: Some(value),
            unknown: None,
        }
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
    #[trace("FR-054-AC-2", "FR-054-AC-10")]
    fn unrelated_discovered_lane_defect_is_fenced_without_dropping_true_global_faults() {
        let mut report = tests::lane_report(ClassKind::Working, 1_000_000);
        report.add_unreadable_lane_source(
            "relay.registry",
            "titan:ea:code",
            "unregistered external lane".into(),
        );
        report.add_unreadable_source("relay.coverage", "global source read incomplete".into());
        let lanes = BTreeSet::from(["draco:qsl:code".into()]);
        let faults = scoped_faults(&report, &lanes, &BTreeMap::new());
        assert!(!faults.keys().any(|key| key.contains("ea")));
        assert!(faults.contains_key("relay.coverage:program"));
    }

    fn pause_record(lane: &str) -> LanePauseRecord {
        LanePauseRecord {
            lane: lane.into(),
            until_ms: Some(2_000_000),
            reason: Some("quota resets at 18:00".into()),
            by: "draco:qsl:plan".into(),
            at_ms: 900_000,
        }
    }

    #[test]
    #[trace("FR-054-AC-16")]
    fn a_paused_lane_raises_no_fault_and_its_host_faults_only_count_for_active_lanes() {
        let mut report = tests::lane_report(ClassKind::Paused, 1_000_000);
        report.add_unreadable_lane_source("probe:turn", "draco:qsl:code", "no session".into());
        report.defects.push(crate::fleet::Defect {
            kind: crate::fleet::DefectKind::StaleSource,
            source: "prometheus".into(),
            host: Some("draco".into()),
            lane: None,
            reason: "stale".into(),
            observed_ms: 1_000_000,
            first_seen_ms: None,
        });
        report.add_unreadable_source("relay", "relay lane pauses: timeout".into());
        let lanes = BTreeSet::from(["draco:qsl:code".to_owned()]);
        let pauses =
            BTreeMap::from([("draco:qsl:code".to_owned(), pause_record("draco:qsl:code"))]);
        let faults = scoped_faults(&report, &lanes, &pauses);
        assert_eq!(
            faults.keys().collect::<Vec<_>>(),
            ["relay:program"],
            "only the global source fault remains"
        );

        let lanes = BTreeSet::from(["draco:qsl:code".to_owned(), "draco:qsl:review".to_owned()]);
        let faults = scoped_faults(&report, &lanes, &pauses);
        assert!(faults.contains_key("prometheus:draco"));
        assert!(!faults.contains_key("probe:turn:draco:qsl:code"));
    }

    #[test]
    #[trace("FR-054-AC-16", "FR-054-AC-17")]
    fn a_paused_lane_is_observed_paused_even_without_fleet_evidence() {
        let report = tests::lane_report(ClassKind::Working, 1_000_000);
        let names = BTreeSet::from(["draco:qsl:code".to_owned(), "titan:qsl:code".to_owned()]);
        let pauses =
            BTreeMap::from([("titan:qsl:code".to_owned(), pause_record("titan:qsl:code"))]);
        let focus = LaneFocus {
            lane: "draco:qsl:code".into(),
            session: "sid".into(),
            target: relay_work_wire::FocusTarget {
                kind: relay_work_wire::FocusTargetKind::Ticket,
                id: "QSL-7".into(),
                label: None,
            },
            summary: None,
            set_at_ms: 1,
        };
        let focuses = BTreeMap::from([("draco:qsl:code".to_owned(), focus)]);
        let mut faults = BTreeMap::new();
        let lanes = lane_observations(
            &report,
            &names,
            None,
            &BTreeMap::new(),
            (&pauses, &focuses),
            &mut faults,
            1800,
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
        assert_eq!(
            working.lane_focus.as_ref().map(|target| target.id.as_str()),
            Some("QSL-7")
        );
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
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("fresh scoped inventory");
        assert!(
            inventory.complete,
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
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(!inventory.complete);
        assert!(inventory.ready.is_empty());
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("SWM-101") && reason.contains("attachment"))
        );
    }
}

#[cfg(test)]
mod settlement_tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::fleet::focus::FocusEvent;
    use crate::fleet::settle::{Disposition, RequestReply, Settled};

    const NOW: i64 = 2_000_000;

    fn registration(tab: &str, sid: Option<&str>, verified_sid: &str) -> relay_core::Registration {
        serde_json::from_value(serde_json::json!({
            "name": format!("agent-{tab}"), "machine": "draco", "kind": "codex",
            "session_id": sid, "herdr_pane": "w1:p1", "last_seen_ms": NOW,
            "place": {"workspace": "qsl", "tab": tab, "herdr_ids": {
                "workspace": "w1", "tab": "t1", "pane": "w1:p1",
                "session_id": verified_sid, "verified_at_ms": NOW}}
        }))
        .expect("registration fixture")
    }

    fn order(id: &str, lane: &str, ticket: Option<&str>) -> relay_core::receipts::OrderState {
        relay_core::receipts::OrderState {
            receipt_state: Some("transport_acknowledged".into()),
            order_id: id.into(),
            sender: "draco:qsl:arch".into(),
            recipient: lane.into(),
            receipt_target: lane.into(),
            expect_ticket: ticket.map(str::to_owned),
            ack_ms: 60_000,
            deadline_at: 1_060_000,
            enqueued_at_ms: 1_000_000,
            delivered_at_ms: Some(1_000_010),
            acted_at_ms: None,
            state: "delivered".into(),
            expired: true,
        }
    }

    fn work(session: &str, at: i64, branch: &str) -> FocusEvent {
        FocusEvent {
            server_ms: at,
            cwd: format!("/work/{branch}"),
            branch: branch.into(),
            session: session.into(),
        }
    }

    fn observation(lane: &str) -> LaneObservation {
        LaneObservation {
            lane: lane.into(),
            class: ClassKind::Working,
            focus: None,
            assignments: Some(Vec::new()),
            unavailable: None,
            stale_order: false,
            idle_epoch: None,
            idle_proven_since_ms: None,
            order_ownership: super::super::OrderOwnership::Clear,
            pending_order_tickets: BTreeSet::new(),
            settled_orders: Vec::new(),
            pause: None,
            lane_focus: None,
            focus_check: None,
        }
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn only_a_verified_session_settles_and_only_with_its_own_lane_events() {
        let registrations = [
            registration("a", Some("sid-a"), "sid-a"),
            registration("b", Some("sid-b"), "sid-other"),
            registration("c", None, "sid-c"),
            registration("d", Some("sid-a"), "sid-a"),
        ];
        let lane_names: BTreeSet<String> = ["draco:qsl:a", "draco:qsl:b", "draco:qsl:c"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let late_reply = |agent: &str| RequestReply {
            request_created_at_ms: 1_500_000,
            reply: relay_core::StatusReply {
                request_id: "status-1500000-1".parse().expect("request id"),
                agent: agent.parse().expect("agent"),
                tickets: Vec::new(),
                pull_requests: Vec::new(),
                blocker_ticket_ids: Vec::new(),
                lane_state: relay_core::LaneState::Active,
                spare_coder_slots: 0,
                owner_decisions: Vec::new(),
                submitted_at_ms: 1_600_000,
            },
        };
        let replies = [late_reply("agent-b"), late_reply("agent-c")];
        let events = BTreeMap::from([
            (
                "draco:qsl:a".to_owned(),
                vec![work("sid-a", 1_100_000, "swm-1-first")],
            ),
            (
                "draco:qsl:d".to_owned(),
                vec![work("sid-a", 1_200_000, "swm-2-second")],
            ),
            (
                "draco:qsl:c".to_owned(),
                vec![work("sid-c", 1_200_000, "swm-3-third")],
            ),
        ]);
        let mut read = crate::fleet::ReceiptRead {
            unread_orders: vec![
                order("m-a1", "draco:qsl:a", Some("SWM-1")),
                order("m-a2", "draco:qsl:a", Some("SWM-2")),
                order("m-b", "draco:qsl:b", None),
                order("m-c", "draco:qsl:c", Some("SWM-3")),
            ],
            ..crate::fleet::ReceiptRead::default()
        };

        let settled = settle_orders(
            &mut read,
            &lane_names,
            &registrations,
            NOW,
            &replies,
            &events,
            &[],
        );

        let ids: Vec<&str> = settled.iter().map(|s| s.order_id.as_str()).collect();
        assert_eq!(ids, vec!["m-a1"]);
        let left: Vec<&str> = read
            .unread_orders
            .iter()
            .map(|order| order.order_id.as_str())
            .collect();
        assert_eq!(left, vec!["m-a2", "m-b", "m-c"]);
        let mut lanes = vec![observation("draco:qsl:a"), observation("draco:qsl:b")];
        attach_settled(&mut lanes, &settled);
        assert_eq!(
            lanes[0].settled_orders,
            vec!["order m-a1 superseded by work on SWM-1 at 1100000".to_owned()]
        );
        assert!(lanes[1].settled_orders.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn a_lane_lists_its_newest_twenty_settled_orders_and_counts_the_rest() {
        let settled: Vec<Settled> = (0..25_i64)
            .map(|n| Settled {
                lane: "draco:qsl:a".into(),
                order_id: format!("m-{n}"),
                disposition: Disposition::ExpectedWork {
                    ticket: "SWM-1".into(),
                    at_ms: 1_000 + n,
                },
            })
            .collect();
        let mut lanes = vec![observation("draco:qsl:a")];

        attach_settled(&mut lanes, &settled);

        let listed = &lanes[0].settled_orders;
        assert_eq!(listed.len(), 21);
        assert_eq!(listed[0], "order m-24 superseded by work on SWM-1 at 1024");
        assert_eq!(listed[19], "order m-5 superseded by work on SWM-1 at 1005");
        assert_eq!(listed[20], "5 older settled orders omitted");
    }
}
