// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One atomic store for observation continuity, cached reports and reminder claims.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use super::{
    Binding, ConditionKind, Finding, GuardError, Observation, Program, Report, ResultKind,
};
use super::{
    CACHE_MAX_AGE_MS, COOLDOWN_MS, IDLE_AFTER_MS, MAX_GAP_MS, REMINDER_LIMIT, SCHEMA_VERSION,
};
use crate::fleet::ClassKind;

pub(super) struct Store(Connection, PathBuf);

/// Recorded status requests kept per program; relay requests expire after seven days anyway.
const STATUS_REQUESTS_KEPT: i64 = 8;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RefreshAttempt {
    schema_version: u32,
    generation: String,
    #[serde(default)]
    attempted_at_ms: i64,
}

fn error(error: impl std::fmt::Display) -> GuardError {
    GuardError::State(error.to_string())
}

impl Store {
    #[implements("FR-054-AC-5", "FR-054-AC-8")]
    pub(super) fn open(path: &Path) -> Result<Self, GuardError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(error)?;
        }
        if std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err(error("state database must not be a symlink"));
        }
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path).map_err(error)?;
        let connection = Connection::open(path).map_err(error)?;
        connection
            .busy_timeout(Duration::from_millis(250))
            .map_err(error)?;
        connection.execute_batch("PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS guard_meta(version INTEGER NOT NULL);
            INSERT INTO guard_meta SELECT 1 WHERE NOT EXISTS(SELECT 1 FROM guard_meta);
            CREATE TABLE IF NOT EXISTS guard_reports(coordinator TEXT NOT NULL,program TEXT NOT NULL,report TEXT NOT NULL,PRIMARY KEY(coordinator,program));
            CREATE TABLE IF NOT EXISTS guard_conditions(coordinator TEXT NOT NULL,program TEXT NOT NULL,id TEXT NOT NULL,finding TEXT NOT NULL,PRIMARY KEY(coordinator,program,id));
            CREATE TABLE IF NOT EXISTS guard_binding_hints(coordinator TEXT NOT NULL,program TEXT NOT NULL,binding TEXT NOT NULL,PRIMARY KEY(coordinator,program));
            CREATE TABLE IF NOT EXISTS guard_rosters(coordinator TEXT NOT NULL,program TEXT NOT NULL,evidence TEXT NOT NULL,PRIMARY KEY(coordinator,program));
            CREATE TABLE IF NOT EXISTS guard_prompt_budget(coordinator TEXT PRIMARY KEY,last_prompt_ms INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS guard_status_requests(coordinator TEXT NOT NULL,program TEXT NOT NULL,request_id TEXT NOT NULL,recorded_ms INTEGER NOT NULL,PRIMARY KEY(coordinator,program,request_id));")
            .map_err(error)?;
        let version: u32 = connection
            .query_row("SELECT version FROM guard_meta", [], |row| row.get(0))
            .map_err(error)?;
        if version != SCHEMA_VERSION {
            return Err(error("unsupported coordinator store version"));
        }
        Ok(Self(connection, path.to_owned()))
    }

    /// Records status requests, each ordered by its relay creation time, whose replies may settle
    /// unconfirmed orders and support adoption. Recording a known request again changes nothing.
    /// Only the newest [`STATUS_REQUESTS_KEPT`] per program are kept.
    #[implements("FR-054-AC-11", "FR-054-AC-14")]
    pub(super) fn record_status_requests(
        &mut self,
        coordinator: &str,
        program: &str,
        requests: &[(relay_core::StatusRequestId, i64)],
    ) -> Result<(), GuardError> {
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        for (request, created_at_ms) in requests {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO guard_status_requests(coordinator,program,request_id,recorded_ms) VALUES(?1,?2,?3,?4)",
                    params![coordinator, program, request.as_str(), created_at_ms],
                )
                .map_err(error)?;
        }
        transaction
            .execute(
                "DELETE FROM guard_status_requests WHERE coordinator=?1 AND program=?2 AND request_id NOT IN (SELECT request_id FROM guard_status_requests WHERE coordinator=?1 AND program=?2 ORDER BY recorded_ms DESC, request_id DESC LIMIT ?3)",
                params![coordinator, program, STATUS_REQUESTS_KEPT],
            )
            .map_err(error)?;
        transaction.commit().map_err(error)
    }

    /// The recorded status requests of a program, newest first.
    #[implements("FR-054-AC-14")]
    pub(super) fn status_requests(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Vec<relay_core::StatusRequestId>, GuardError> {
        let mut statement = self
            .0
            .prepare(
                "SELECT request_id FROM guard_status_requests WHERE coordinator=?1 AND program=?2 ORDER BY recorded_ms DESC, request_id DESC",
            )
            .map_err(error)?;
        let rows = statement
            .query_map(params![coordinator, program], |row| row.get::<_, String>(0))
            .map_err(error)?;
        let mut requests = Vec::new();
        for row in rows {
            requests.push(row.map_err(error)?.parse().map_err(error)?);
        }
        Ok(requests)
    }

    #[implements("FR-054-AC-11")]
    pub(super) fn roster(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Option<super::roster::RosterState>, GuardError> {
        let encoded: Option<String> = self
            .0
            .query_row(
                "SELECT evidence FROM guard_rosters WHERE coordinator=?1 AND program=?2",
                params![coordinator, program],
                |row| row.get(0),
            )
            .optional()
            .map_err(error)?;
        encoded
            .map(|encoded| serde_json::from_str(&encoded).map_err(error))
            .transpose()
    }

    #[implements("FR-054-AC-11")]
    pub(super) fn begin_adoption(
        &mut self,
        coordinator: &str,
        program: &str,
    ) -> Result<String, GuardError> {
        let attempt = Self::begin_refresh(&self.1, coordinator, program)?;
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        transaction
            .execute(
                "DELETE FROM guard_rosters WHERE coordinator=?1 AND program=?2",
                params![coordinator, program],
            )
            .map_err(error)?;
        transaction
            .execute(
                "DELETE FROM guard_reports WHERE coordinator=?1 AND program=?2",
                params![coordinator, program],
            )
            .map_err(error)?;
        transaction.commit().map_err(error)?;
        Ok(attempt)
    }

    #[implements("FR-054-AC-11")]
    pub(super) fn save_roster(
        &mut self,
        coordinator: &str,
        program: &str,
        state: &super::roster::RosterState,
        attempt: &str,
    ) -> Result<(), GuardError> {
        let encoded = serde_json::to_string(state).map_err(error)?;
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        if current_generation(&self.1, coordinator, program)?.as_deref() != Some(attempt) {
            return Err(error("adoption superseded; no baseline saved"));
        }
        transaction
            .execute(
                "INSERT INTO guard_rosters(coordinator,program,evidence) VALUES(?1,?2,?3)",
                params![coordinator, program, encoded],
            )
            .map_err(error)?;
        transaction
            .execute(
                "DELETE FROM guard_reports WHERE coordinator=?1 AND program=?2",
                params![coordinator, program],
            )
            .map_err(error)?;
        transaction.commit().map_err(error)?;
        Ok(())
    }

    #[implements("FR-054-AC-11")]
    pub(super) fn advance_roster(
        &mut self,
        coordinator: &str,
        program: &str,
        prior: &super::roster::RosterState,
        next: &super::roster::RosterState,
    ) -> Result<(), GuardError> {
        let prior = serde_json::to_string(prior).map_err(error)?;
        let next = serde_json::to_string(next).map_err(error)?;
        let changed = self.0.execute("UPDATE guard_rosters SET evidence=?1 WHERE coordinator=?2 AND program=?3 AND evidence=?4", params![next,coordinator,program,prior]).map_err(error)?;
        if changed != 1 {
            return Err(error("ownership baseline changed during verification"));
        }
        Ok(())
    }

    pub(super) fn read(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Option<Report>, GuardError> {
        read_report(&self.0, coordinator, program)
    }

    /// A last verified caller hint permits refresh only, never a reminder claim.
    #[implements("FR-054-AC-7")]
    pub(super) fn binding_hint(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Option<Binding>, GuardError> {
        let value: Option<String> = self
            .0
            .query_row(
                "SELECT binding FROM guard_binding_hints WHERE coordinator=?1 AND program=?2",
                params![coordinator, program],
                |row| row.get(0),
            )
            .optional()
            .map_err(error)?;
        match value {
            Some(value) => serde_json::from_str(&value).map(Some).map_err(error),
            None => Ok(self
                .read(coordinator, program)?
                .and_then(|report| report.binding)),
        }
    }

    /// Debounce a just-attempted refresh even when that attempt published UNKNOWN.
    #[implements("FR-054-AC-7", "FR-054-AC-8")]
    pub(super) fn refresh_recent(
        &self,
        coordinator: &str,
        program: &str,
        now: i64,
    ) -> Result<bool, GuardError> {
        Ok(
            read_attempt(&self.1, coordinator, program)?.is_some_and(|attempt| {
                attempt.attempted_at_ms > 0
                    && now >= attempt.attempted_at_ms
                    && now.saturating_sub(attempt.attempted_at_ms) <= CACHE_MAX_AGE_MS
            }),
        )
    }

    #[implements(
        "FR-054-AC-1",
        "FR-054-AC-3",
        "FR-054-AC-4",
        "FR-054-AC-6",
        "FR-054-AC-13"
    )]
    pub(super) fn observe(
        &mut self,
        program: &str,
        entry: &Program,
        observation: Observation,
    ) -> Result<Report, GuardError> {
        self.observe_inner(program, entry, observation, None)
    }

    #[implements("FR-054-AC-8")]
    pub(super) fn begin_refresh(
        path: &Path,
        coordinator: &str,
        program: &str,
    ) -> Result<String, GuardError> {
        let marker = marker_path(path, coordinator, program)?;
        if let Some(parent) = marker.parent() {
            std::fs::create_dir_all(parent).map_err(error)?;
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(error)?
            .as_nanos();
        let generation =
            super::digest(&(std::process::id(), nanos.to_string(), coordinator, program))?;
        let temporary = marker.with_extension(format!("{}.tmp", generation));
        let mut options = OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let result = (|| {
            let mut file = options.open(&temporary).map_err(error)?;
            let document = RefreshAttempt {
                schema_version: SCHEMA_VERSION,
                generation: generation.clone(),
                attempted_at_ms: super::now_ms(),
            };
            let bytes = serde_json::to_vec(&document).map_err(error)?;
            file.write_all(&bytes).map_err(error)?;
            file.sync_all().map_err(error)?;
            std::fs::rename(&temporary, &marker).map_err(error)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
            let _ = std::fs::remove_file(&marker);
        }
        result?;
        Ok(generation)
    }

    #[implements("FR-054-AC-8")]
    pub(super) fn observe_attempt(
        &mut self,
        program: &str,
        entry: &Program,
        observation: Observation,
        attempt: &str,
    ) -> Result<Report, GuardError> {
        self.observe_inner(program, entry, observation, Some(attempt))
    }

    #[implements(
        "FR-054-AC-1",
        "FR-054-AC-2",
        "FR-054-AC-3",
        "FR-054-AC-4",
        "FR-054-AC-5",
        "FR-054-AC-6",
        "FR-054-AC-13",
        "FR-054-AC-16",
        "FR-054-AC-17"
    )]
    fn observe_inner(
        &mut self,
        program: &str,
        entry: &Program,
        mut observation: Observation,
        attempt: Option<&str>,
    ) -> Result<Report, GuardError> {
        let parked = parked_lanes(&observation.lanes);
        let is_parked = |lane: &str| {
            parked
                .iter()
                .any(|pause| pause.lane.eq_ignore_ascii_case(lane))
        };
        let lanes = observation.lanes.clone();
        observation
            .faults
            .retain(|source, _| fault_lane(source, &lanes).is_none_or(|lane| !is_parked(lane)));
        let inventory_fresh = observation.inventory.observed_ms <= observation.observed_ms
            && observation
                .observed_ms
                .saturating_sub(observation.inventory.observed_ms)
                <= CACHE_MAX_AGE_MS;
        if !inventory_fresh {
            observation.inventory.complete = false;
            observation.inventory.ready.clear();
            observation.faults.insert(
                "scope_inventory_freshness".into(),
                "scoped inventory expired or is future dated at observation completion".into(),
            );
        }
        if observation
            .lanes
            .iter()
            .any(|lane| lane.order_ownership == super::OrderOwnership::Unknown)
        {
            observation.inventory.ready.clear();
            observation.inventory.complete = false;
            observation.inventory.unavailable.push(
                "unattributed relay orders may own scoped ready candidates despite empty fleet queues".into(),
            );
        }
        let heads = observation
            .lanes
            .iter()
            .map(|lane| {
                (
                    lane.lane.clone(),
                    remaining_assignments(&observation, lane)
                        .and_then(|tickets| tickets.into_iter().next()),
                )
            })
            .collect::<BTreeMap<_, _>>();
        for lane in &mut observation.lanes {
            let head = heads.get(&lane.lane).and_then(|head| head.as_deref());
            lane.focus_check = focus_check(lane, head);
            if lane.pause.is_some() {
                // A parked lane keeps its queue and order reservations but raises nothing.
                continue;
            }
            let fleet_reason = observation
                .faults
                .get(&format!("lane:{}", lane.lane))
                .cloned()
                .or_else(|| lane.unavailable.clone());
            if !order_permits_existing(lane, heads.get(&lane.lane).and_then(|head| head.as_deref()))
            {
                lane.unavailable =
                    Some("relay order ownership is not clear; preserve existing work".into());
                observation
                    .faults
                    .entry(format!("relay.receipts:{}", lane.lane))
                    .or_insert_with(|| {
                        "reconcile typed relay order ownership without replaying work".into()
                    });
            }
            if !inventory_fresh {
                lane.unavailable = Some("scoped ownership snapshot is not fresh".into());
            }
            if lane.stale_order
                && !(observation.inventory.ownership_baseline_epoch_ms.is_some()
                    && lane.order_ownership == super::OrderOwnership::Clear)
            {
                let source = format!("relay.receipts:{}", lane.lane);
                observation.faults.entry(source).or_insert_with(|| "expired receipt lacks an attributable current scoped order; investigate attribution without replaying work".into());
            }
            if lane.assignments.is_none() {
                let reason = "lane assignment ownership is unavailable".to_owned();
                lane.unavailable = Some(reason.clone());
                observation
                    .faults
                    .insert(format!("assignments:{}", lane.lane), reason);
            }
            if lane.class == ClassKind::Idle && lane.idle_epoch.is_none() {
                let reason =
                    "native idle epoch is unavailable; continuity cannot be established".to_owned();
                lane.unavailable = Some(reason.clone());
                observation
                    .faults
                    .insert(format!("idle_epoch:{}", lane.lane), reason);
            }
            if !matches!(
                lane.class,
                ClassKind::Working | ClassKind::Waiting | ClassKind::Idle
            ) {
                let reason = investigation_reason(lane.class, fleet_reason.as_deref());
                lane.unavailable = Some(reason.clone());
                observation
                    .faults
                    .insert(format!("lane:{}", lane.lane), reason);
            }
            if lane.assignments.as_ref().is_some_and(|tickets| {
                tickets.iter().any(|ticket| {
                    !observation
                        .inventory
                        .member_tickets
                        .contains(&ticket.to_uppercase())
                })
            }) {
                let reason = "assignment scope membership is unverified; preserve the queue and investigate the scope conflict".to_owned();
                lane.unavailable = Some(reason.clone());
                observation
                    .faults
                    .insert(format!("scope:{}", lane.lane), reason);
            }
        }
        if let Some(attempt) = attempt
            && current_generation(&self.1, &entry.coordinator, program)?.as_deref() != Some(attempt)
        {
            return Err(error("collection superseded by a newer refresh"));
        }
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        if let Some(attempt) = attempt
            && current_generation(&self.1, &entry.coordinator, program)?.as_deref() != Some(attempt)
        {
            return Err(error(
                "collection superseded while waiting for state transaction",
            ));
        }
        if observation
            .inventory
            .ownership_baseline_proof_hash
            .is_some()
            && !active_roster_matches(
                &transaction,
                &entry.coordinator,
                program,
                &observation.inventory,
            )?
        {
            observation.inventory.ready.clear();
            observation.inventory.complete = false;
            observation.inventory.ownership_baseline_epoch_ms = None;
            observation.inventory.ownership_baseline_proof_hash = None;
            observation.faults.insert("ownership_baseline".into(), "active roster was paused or replaced during observation; preserve work and reconcile adoption".into());
            for lane in &mut observation.lanes {
                lane.unavailable =
                    Some("active ownership baseline changed during collection".into());
            }
        }
        let previous = read_report(&transaction, &entry.coordinator, program)?;
        if let Some(binding) = observation
            .binding
            .as_ref()
            .or_else(|| previous.as_ref().and_then(|report| report.binding.as_ref()))
        {
            let encoded = serde_json::to_string(binding).map_err(error)?;
            transaction.execute("INSERT INTO guard_binding_hints(coordinator,program,binding) VALUES(?1,?2,?3) ON CONFLICT(coordinator,program) DO UPDATE SET binding=excluded.binding", params![entry.coordinator, program, encoded]).map_err(error)?;
        }
        let mut stored = read_conditions(&transaction, &entry.coordinator, program)?;
        let mut findings = BTreeMap::new();
        for lane in &observation.lanes {
            let old_lane = previous
                .as_ref()
                .and_then(|report| report.lanes.iter().find(|old| old.lane == lane.lane));
            let continuous = previous.as_ref().is_some_and(|report| {
                observation.observed_ms >= report.observed_ms
                    && observation.observed_ms.saturating_sub(report.observed_ms) <= MAX_GAP_MS
                    && report.scope_revision == observation.scope_revision
            }) && old_lane.is_some_and(|old| {
                old.class == ClassKind::Idle
                    && old.unavailable.is_none()
                    && old.idle_epoch.is_some()
                    && old.idle_epoch == lane.idle_epoch
            });
            let remaining = remaining_assignments(&observation, lane);
            let assignments = remaining.as_deref();
            if lane.class == ClassKind::Idle && lane.unavailable.is_none() {
                let first_ticket = assignments.and_then(|tickets| tickets.first()).cloned();
                let kind = if first_ticket.is_some() {
                    ConditionKind::AssignedIdle
                } else {
                    ConditionKind::NeedsAssignment
                };
                let id = condition_id(
                    &entry.coordinator,
                    program,
                    &lane.lane,
                    kind,
                    first_ticket.as_deref(),
                )?;
                let prior = stored.get(&id);
                let sampled_since = if continuous {
                    prior
                        .and_then(|finding| finding.idle_since_ms)
                        .unwrap_or(observation.observed_ms)
                } else {
                    observation.observed_ms
                };
                let since = if previous
                    .as_ref()
                    .is_none_or(|report| observation.observed_ms >= report.observed_ms)
                {
                    lane.idle_proven_since_ms
                        .filter(|since| *since >= 0 && *since <= observation.observed_ms)
                        .unwrap_or(sampled_since)
                } else {
                    sampled_since
                };
                if first_ticket.is_some() || !observation.inventory.ready.is_empty() {
                    let mut finding = prior.cloned().unwrap_or_else(|| Finding {
                        verification_only: false,
                        id: id.clone(),
                        lane: lane.lane.clone(),
                        kind,
                        ticket: first_ticket.clone(),
                        action: String::new(),
                        idle_since_ms: None,
                        reminders: 0,
                        next_prompt_ms: None,
                        escalated: false,
                        eligible: false,
                        suppressed: None,
                    });
                    finding.idle_since_ms = Some(since);
                    finding.verification_only = first_ticket.is_some()
                        && observation
                            .inventory
                            .ownership_baseline_proof_hash
                            .is_none();
                    finding.action = if let Some(ticket) = &first_ticket {
                        if observation.inventory.ownership_baseline_epoch_ms.is_some() {
                            format!(
                                "Verify and resume assigned ticket {ticket}; sending or acknowledging an order is not uptake"
                            )
                        } else {
                            format!(
                                "Verify the current worker's ownership and status for existing queue head {ticket}; preserve the queue and do not resend or resume work until current ownership is confirmed"
                            )
                        }
                    } else {
                        format!(
                            "Assign the next eligible scoped ticket; ready candidates: {}",
                            observation
                                .inventory
                                .ready
                                .iter()
                                .take(5)
                                .cloned()
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    };
                    if let Some(check) = &lane.focus_check {
                        finding.action.push_str("; ");
                        finding.action.push_str(check);
                    }
                    finding.suppressed = if assignments.is_none()
                        || (kind == ConditionKind::NeedsAssignment
                            && observation.inventory.ready.is_empty())
                    {
                        Some("ownership_or_readiness_unknown".into())
                    } else if observation.observed_ms.saturating_sub(since) < IDLE_AFTER_MS {
                        Some("idle_threshold".into())
                    } else {
                        None
                    };
                    finding.eligible = finding.suppressed.is_none();
                    findings.insert(id, finding);
                }
            }
        }
        let fault_groups = group_faults(&observation.faults, &observation.lanes);
        for (key, group) in &fault_groups {
            let id = condition_id(
                &entry.coordinator,
                program,
                key,
                ConditionKind::SourceFault,
                None,
            )?;
            let mut finding = stored.get(&id).cloned().unwrap_or_else(|| Finding {
                verification_only: false,
                id: id.clone(),
                lane: key.clone(),
                kind: ConditionKind::SourceFault,
                ticket: None,
                action: String::new(),
                idle_since_ms: None,
                reminders: 0,
                next_prompt_ms: None,
                escalated: false,
                eligible: true,
                suppressed: None,
            });
            finding.action = match group {
                FaultGroup::Lane(sources) => format!(
                    "Investigate lane {key}: {}; do not push work using unavailable evidence",
                    sources
                        .iter()
                        .map(|(source, reason)| format!("{source}: {reason}"))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                FaultGroup::Source(reason) if key == "ownership_baseline" => format!(
                    "Run /coordinator-guard {} to reconcile current ownership using the existing status request/replies, read-only roster draft and explicit adoption; {reason}. Preserve current work; do not infer free workers",
                    program.to_uppercase()
                ),
                FaultGroup::Source(reason) => format!(
                    "Investigate source {key}: {reason}; do not push work using unavailable evidence"
                ),
            };
            finding.idle_since_ms = None;
            finding.suppressed = None;
            finding.eligible = true;
            findings.insert(id, finding);
        }
        // Missing evidence breaks the idle run but never erases notification history. Only
        // fresh positive work on the expected ticket or complete no-work is a disposition.
        for (id, mut old) in std::mem::take(&mut stored) {
            if old.kind == ConditionKind::StaleOrder {
                // The former flag-only obligation lacked a current order identity. The
                // attributed receipt source fault is its sole investigation route now.
                transaction.execute("DELETE FROM guard_conditions WHERE coordinator=?1 AND program=?2 AND id=?3", params![entry.coordinator, program, id]).map_err(error)?;
                continue;
            }
            if findings.contains_key(&id) {
                continue;
            }
            if is_parked(&old.lane) {
                // Held unchanged while the lane is parked: not reported, budget kept.
                continue;
            }
            let regrouped = old.kind == ConditionKind::SourceFault
                && fault_lane(&old.lane, &observation.lanes).is_some_and(|lane| lane != old.lane);
            if regrouped || out_of_scope(&old, &observation.lanes) {
                transaction.execute("DELETE FROM guard_conditions WHERE coordinator=?1 AND program=?2 AND id=?3", params![entry.coordinator, program, id]).map_err(error)?;
                continue;
            }
            let row = observation.lanes.iter().find(|lane| lane.lane == old.lane);
            let recovered = match old.kind {
                ConditionKind::SourceFault => {
                    !fault_groups.contains_key(&old.lane)
                        && observation.inventory.complete
                        && observation.binding.is_some()
                }
                ConditionKind::NeedsAssignment => row.is_some_and(|lane| {
                    lane.unavailable.is_none()
                        && (matches!(lane.class, ClassKind::Working | ClassKind::Waiting)
                            || (lane.class == ClassKind::Idle
                                && remaining_assignments(&observation, lane)
                                    .as_ref()
                                    .is_some_and(Vec::is_empty)
                                && observation.inventory.complete
                                && observation.inventory.ready.is_empty()))
                }),
                ConditionKind::AssignedIdle | ConditionKind::StaleOrder => {
                    old.ticket.as_deref().is_some_and(|ticket| {
                        terminal(&observation, ticket)
                            || row.is_some_and(|lane| expected_work(lane, ticket))
                    })
                }
            };
            if recovered {
                transaction.execute("DELETE FROM guard_conditions WHERE coordinator=?1 AND program=?2 AND id=?3", params![entry.coordinator, program, id]).map_err(error)?;
            } else {
                old.idle_since_ms = None;
                old.eligible = false;
                old.suppressed = Some("recovery_unverified".into());
                findings.insert(id, old);
            }
        }
        let mut findings = findings.into_values().collect::<Vec<_>>();
        findings.sort_by(|left, right| {
            finding_priority(left.kind)
                .cmp(&finding_priority(right.kind))
                .then_with(|| left.lane.cmp(&right.lane))
                .then_with(|| left.id.cmp(&right.id))
        });
        for finding in &mut findings {
            apply_suppression(finding, observation.observed_ms);
        }
        let complete = observation.faults.is_empty()
            && observation.inventory.complete
            && observation.binding.is_some()
            && observation
                .lanes
                .iter()
                .filter(|lane| lane.pause.is_none())
                .all(|lane| lane.unavailable.is_none());
        let actionable = findings.iter().any(|finding| {
            finding.kind != ConditionKind::SourceFault && (finding.eligible || finding.escalated)
        });
        let mut active = observation
            .lanes
            .iter()
            .filter(|lane| lane.pause.is_none())
            .peekable();
        let waiting = active.peek().is_some()
            && active.all(|lane| matches!(lane.class, ClassKind::Working | ClassKind::Waiting));
        let result = if observation.binding.is_none() || observation.lanes.is_empty() {
            ResultKind::Unknown
        } else if actionable {
            ResultKind::ActionRequired
        } else if !complete {
            ResultKind::Unknown
        } else if waiting {
            ResultKind::Waiting
        } else if observation.inventory.ready.is_empty()
            && observation
                .lanes
                .iter()
                .filter(|lane| lane.class == ClassKind::Idle)
                .all(|lane| {
                    remaining_assignments(&observation, lane)
                        .as_ref()
                        .is_some_and(Vec::is_empty)
                })
        {
            ResultKind::NoReadyWork
        } else {
            ResultKind::Clear
        };
        let report = Report {
            schema_version: SCHEMA_VERSION,
            generation: attempt.map(str::to_owned),
            program: program.to_owned(),
            coordinator: entry.coordinator.clone(),
            scope_revision: observation.scope_revision,
            observed_ms: observation.observed_ms,
            complete,
            result,
            binding: observation.binding,
            lanes: observation.lanes,
            inventory: observation.inventory,
            findings,
            parked,
        };
        save(&transaction, &report)?;
        transaction.commit().map_err(error)?;
        Ok(report)
    }

    #[implements("FR-054-AC-5", "FR-054-AC-6", "FR-054-AC-7")]
    pub(super) fn claim(
        &mut self,
        program: &str,
        entry: &Program,
        binding: &Binding,
        revision: &str,
        now: i64,
    ) -> Result<Option<String>, GuardError> {
        if !entry.enforce {
            return Ok(None);
        }
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        let Some(mut report) = read_report(&transaction, &entry.coordinator, program)? else {
            return Ok(None);
        };
        let current = current_generation(&self.1, &entry.coordinator, program)?;
        if report.generation != current {
            return Ok(None);
        }
        let valid = report.scope_revision == revision
            && report.binding.as_ref().is_some_and(|cached| {
                cached.session_id == binding.session_id && cached.pane == binding.pane
            })
            && now >= report.observed_ms
            && now.saturating_sub(report.observed_ms) <= CACHE_MAX_AGE_MS;
        if !valid {
            return Ok(None);
        }
        let last: Option<i64> = transaction
            .query_row(
                "SELECT last_prompt_ms FROM guard_prompt_budget WHERE coordinator=?1",
                [&entry.coordinator],
                |row| row.get(0),
            )
            .optional()
            .map_err(error)?;
        if last.is_some_and(|last| now < last.saturating_add(COOLDOWN_MS)) {
            return Ok(None);
        }
        let mut lines = Vec::new();
        let mut staffing_claims = 0;
        let mut staffing_lines = false;
        let mut ownership_line = false;
        let active_roster =
            active_roster_matches(&transaction, &entry.coordinator, program, &report.inventory)?;
        if !active_roster {
            report.findings.sort_by(|left, right| {
                let setup = |finding: &Finding| {
                    finding.kind == ConditionKind::SourceFault
                        && finding.lane == "ownership_baseline"
                };
                setup(right)
                    .cmp(&setup(left))
                    .then_with(|| finding_priority(left.kind).cmp(&finding_priority(right.kind)))
                    .then_with(|| left.lane.cmp(&right.lane))
            });
        }
        let ambiguous_order_ownership = report
            .lanes
            .iter()
            .any(|lane| lane.order_ownership == super::OrderOwnership::Unknown);
        for finding in &mut report.findings {
            if lines.len() >= 5 {
                break;
            }
            if finding.kind == ConditionKind::NeedsAssignment
                && (!active_roster
                    || report.inventory.ownership_baseline_epoch_ms.is_none()
                    || ambiguous_order_ownership
                    || report
                        .lanes
                        .iter()
                        .find(|lane| lane.lane == finding.lane)
                        .is_none_or(|lane| lane.order_ownership != super::OrderOwnership::Clear)
                    || staffing_claims >= report.inventory.ready.len()
                    || report.inventory.observed_ms > now
                    || now.saturating_sub(report.inventory.observed_ms) > CACHE_MAX_AGE_MS)
            {
                continue;
            }
            if finding.kind == ConditionKind::AssignedIdle
                && ((!active_roster && !finding.verification_only)
                    || report
                        .lanes
                        .iter()
                        .find(|lane| lane.lane == finding.lane)
                        .is_none_or(|lane| {
                            lane.unavailable.is_some()
                                || !order_permits_existing(lane, finding.ticket.as_deref())
                        }))
            {
                continue;
            }
            apply_suppression(finding, now);
            if !finding.eligible
                || finding.suppressed.is_some()
                || finding.kind == ConditionKind::StaleOrder
            {
                continue;
            }
            if finding.kind == ConditionKind::NeedsAssignment {
                staffing_claims += 1;
            }
            if matches!(
                finding.kind,
                ConditionKind::NeedsAssignment | ConditionKind::AssignedIdle
            ) {
                staffing_lines = true;
            }
            if finding.kind == ConditionKind::SourceFault && finding.lane == "ownership_baseline" {
                ownership_line = true;
            }
            let single_prompt = reported_once(finding);
            finding.reminders = finding.reminders.saturating_add(1);
            finding.next_prompt_ms = Some(now.saturating_add(COOLDOWN_MS));
            if finding.reminders >= reminder_limit(finding) {
                finding.escalated = true;
            }
            let mut line = format!(
                "{} [{}]: {}{}",
                finding.lane,
                finding.id,
                finding.action,
                match (finding.escalated, single_prompt) {
                    (false, _) => "",
                    (true, true) => {
                        "; reported once; it stays open in `ix-board coordinator check` and will not be repeated"
                    }
                    (true, false) => {
                        "; reminder budget exhausted: route this persistent escalation once"
                    }
                }
            );
            truncate(&mut line, 2_000);
            lines.push(line);
            apply_suppression(finding, now);
        }
        if lines.is_empty() {
            return Ok(None);
        }
        transaction.execute("INSERT INTO guard_prompt_budget(coordinator,last_prompt_ms) VALUES(?1,?2) ON CONFLICT(coordinator) DO UPDATE SET last_prompt_ms=excluded.last_prompt_ms", params![entry.coordinator, now]).map_err(error)?;
        save(&transaction, &report)?;
        transaction.commit().map_err(error)?;
        let guidance = if staffing_lines {
            "Take one bounded action for these findings within the configured scope. The ready pool is shared and finite: assign each ticket at most once through the existing workflow, then refresh the check after a committed assignment. Excess lanes may remain idle when the pool is exhausted. Verify uptake with the next scheduled coordinator check."
        } else if ownership_line {
            "Run the ownership reconciliation named above; route the other evidence faults once to their owners; do not push work on them."
        } else {
            "These are evidence faults: route each once to its owner; do not push work on them."
        };
        let mut prompt = format!(
            "Coordinator obligations for {program}:\n{}\n{guidance}",
            lines.join("\n")
        );
        truncate(&mut prompt, 12_000);
        Ok(Some(prompt))
    }

    #[implements("FR-054-AC-6")]
    pub(super) fn retry(
        &mut self,
        coordinator: &str,
        program: &str,
        id: &str,
    ) -> Result<(), GuardError> {
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        let Some(mut report) = read_report(&transaction, coordinator, program)? else {
            return Err(error("no report for program"));
        };
        let Some(finding) = report.findings.iter_mut().find(|finding| finding.id == id) else {
            return Err(error("condition not found"));
        };
        finding.reminders = 0;
        finding.escalated = false;
        finding.next_prompt_ms = None;
        if matches!(
            finding.suppressed.as_deref(),
            Some("cooldown" | "escalated")
        ) {
            finding.suppressed = None;
        }
        save(&transaction, &report)?;
        transaction.commit().map_err(error)
    }
}

fn condition_id(
    coordinator: &str,
    program: &str,
    lane: &str,
    kind: ConditionKind,
    ticket: Option<&str>,
) -> Result<String, GuardError> {
    super::digest(&(
        coordinator.to_lowercase(),
        program.to_lowercase(),
        lane.to_lowercase(),
        kind,
        ticket.map(str::to_uppercase),
    ))
}

/// Faults for one scoped lane share one condition; other sources stay one condition each.
enum FaultGroup<'a> {
    Lane(Vec<(&'a str, &'a str)>),
    Source(&'a str),
}

#[implements("FR-054-AC-13")]
fn group_faults<'a>(
    faults: &'a BTreeMap<String, String>,
    lanes: &[super::LaneObservation],
) -> BTreeMap<String, FaultGroup<'a>> {
    let mut groups = BTreeMap::new();
    for (source, reason) in faults {
        match fault_lane(source, lanes) {
            Some(lane) => {
                if let FaultGroup::Lane(sources) = groups
                    .entry(lane.to_owned())
                    .or_insert_with(|| FaultGroup::Lane(Vec::new()))
                {
                    sources.push((source.as_str(), reason.as_str()));
                }
            }
            None => {
                groups.insert(source.clone(), FaultGroup::Source(reason.as_str()));
            }
        }
    }
    groups
}

/// The scoped lane a `<source>:<lane>` fault key belongs to.
#[implements("FR-054-AC-13")]
fn fault_lane<'a>(source: &str, lanes: &'a [super::LaneObservation]) -> Option<&'a str> {
    lanes.iter().map(|lane| lane.lane.as_str()).find(|lane| {
        source.len() > lane.len() + 1
            && source.is_char_boundary(source.len() - lane.len() - 1)
            && source[source.len() - lane.len() - 1..]
                .strip_prefix(':')
                .is_some_and(|suffix| suffix.eq_ignore_ascii_case(lane))
    })
}

/// A stored condition naming a lane that left the scoped lane set.
///
/// Staffing conditions hold an exact lane address. A source-fault key must share a host or
/// team with a scoped lane so that three-segment keys such as `probe:<name>:<host>` are not
/// mistaken for lanes.
#[implements("FR-054-AC-13")]
fn out_of_scope(finding: &Finding, lanes: &[super::LaneObservation]) -> bool {
    if lanes.is_empty() {
        return false;
    }
    let key = finding.lane.as_str();
    if finding.kind != ConditionKind::SourceFault {
        return !lanes.iter().any(|lane| lane.lane.eq_ignore_ascii_case(key));
    }
    let segments = key.split(':').collect::<Vec<_>>();
    let Some(candidate) = segments
        .len()
        .checked_sub(3)
        .map(|start| &segments[start..])
    else {
        return false;
    };
    if candidate.iter().any(|part| part.trim().is_empty()) {
        return false;
    }
    let address = candidate.join(":");
    let related = lanes.iter().any(|lane| {
        let mut parts = lane.lane.split(':');
        let host = parts.next().unwrap_or_default();
        let team = parts.next().unwrap_or_default();
        candidate[0].eq_ignore_ascii_case(host) || candidate[1].eq_ignore_ascii_case(team)
    });
    related
        && !lanes
            .iter()
            .any(|lane| lane.lane.eq_ignore_ascii_case(&address))
}

#[implements("FR-054-AC-13")]
fn investigation_reason(class: ClassKind, detail: Option<&str>) -> String {
    match detail.filter(|detail| !detail.trim().is_empty()) {
        Some(detail) => format!("lane requires investigation: {class:?} ({detail})"),
        None => format!("lane requires investigation: {class:?}"),
    }
}

/// Evidence faults cannot be fixed by pushing work, so they are reported once.
#[implements("FR-054-AC-6")]
fn reported_once(finding: &Finding) -> bool {
    finding.kind == ConditionKind::SourceFault && finding.lane != "ownership_baseline"
}

#[implements("FR-054-AC-6")]
fn reminder_limit(finding: &Finding) -> u32 {
    if reported_once(finding) {
        1
    } else {
        REMINDER_LIMIT
    }
}

fn apply_suppression(finding: &mut Finding, now: i64) {
    if !finding.eligible {
        return;
    }
    if finding.escalated {
        finding.suppressed = Some("escalated".into());
    } else if finding.next_prompt_ms.is_some_and(|next| now < next) {
        finding.suppressed = Some("cooldown".into());
    } else if matches!(
        finding.suppressed.as_deref(),
        Some("cooldown" | "escalated")
    ) {
        finding.suppressed = None;
    }
}

#[implements("FR-054-AC-11")]
fn active_roster_matches(
    connection: &Connection,
    coordinator: &str,
    program: &str,
    inventory: &super::Inventory,
) -> Result<bool, GuardError> {
    let Some(proof) = inventory.ownership_baseline_proof_hash.as_ref() else {
        return Ok(false);
    };
    let encoded: Option<String> = connection
        .query_row(
            "SELECT evidence FROM guard_rosters WHERE coordinator=?1 AND program=?2",
            params![coordinator, program],
            |row| row.get(0),
        )
        .optional()
        .map_err(error)?;
    let Some(encoded) = encoded else {
        return Ok(false);
    };
    let state: super::roster::RosterState = serde_json::from_str(&encoded).map_err(error)?;
    Ok(state.baseline.proof_hash == *proof
        && Some(state.baseline.adopted_at_ms) == inventory.ownership_baseline_epoch_ms)
}

fn read_report(
    connection: &Connection,
    coordinator: &str,
    program: &str,
) -> Result<Option<Report>, GuardError> {
    let text: Option<String> = connection
        .query_row(
            "SELECT report FROM guard_reports WHERE coordinator=?1 AND program=?2",
            params![coordinator, program],
            |row| row.get(0),
        )
        .optional()
        .map_err(error)?;
    text.map(|text| {
        let report: Report = serde_json::from_str(&text).map_err(error)?;
        if report.schema_version != SCHEMA_VERSION {
            return Err(error("unsupported cached report schema"));
        }
        Ok(report)
    })
    .transpose()
}

fn read_conditions(
    transaction: &Transaction<'_>,
    coordinator: &str,
    program: &str,
) -> Result<BTreeMap<String, Finding>, GuardError> {
    let mut statement = transaction.prepare("SELECT id,finding FROM guard_conditions WHERE coordinator=?1 AND program=?2 ORDER BY id").map_err(error)?;
    let rows = statement
        .query_map(params![coordinator, program], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(error)?;
    rows.map(|row| {
        let (id, text) = row.map_err(error)?;
        Ok((id, serde_json::from_str(&text).map_err(error)?))
    })
    .collect()
}

fn save(transaction: &Transaction<'_>, report: &Report) -> Result<(), GuardError> {
    let text = serde_json::to_string(report).map_err(error)?;
    transaction.execute("INSERT INTO guard_reports(coordinator,program,report) VALUES(?1,?2,?3) ON CONFLICT(coordinator,program) DO UPDATE SET report=excluded.report", params![report.coordinator, report.program, text]).map_err(error)?;
    for finding in &report.findings {
        let text = serde_json::to_string(finding).map_err(error)?;
        transaction.execute("INSERT INTO guard_conditions(coordinator,program,id,finding) VALUES(?1,?2,?3,?4) ON CONFLICT(coordinator,program,id) DO UPDATE SET finding=excluded.finding", params![report.coordinator, report.program, finding.id, text]).map_err(error)?;
    }
    Ok(())
}

fn marker_path(path: &Path, coordinator: &str, program: &str) -> Result<PathBuf, GuardError> {
    let key = super::digest(&(coordinator.to_lowercase(), program.to_lowercase()))?;
    let name = path
        .file_name()
        .ok_or_else(|| error("state database filename missing"))?
        .to_string_lossy();
    Ok(path.with_file_name(format!("{name}.{key}.attempt")))
}

fn current_generation(
    path: &Path,
    coordinator: &str,
    program: &str,
) -> Result<Option<String>, GuardError> {
    Ok(read_attempt(path, coordinator, program)?.map(|attempt| attempt.generation))
}

fn read_attempt(
    path: &Path,
    coordinator: &str,
    program: &str,
) -> Result<Option<RefreshAttempt>, GuardError> {
    let marker = marker_path(path, coordinator, program)?;
    match std::fs::read(marker) {
        Ok(bytes) if bytes.len() <= 512 => {
            let attempt: RefreshAttempt = serde_json::from_slice(&bytes).map_err(error)?;
            if attempt.schema_version != SCHEMA_VERSION
                || attempt.generation.len() != 64
                || !attempt
                    .generation
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(error("invalid coordinator refresh marker"));
            }
            Ok(Some(attempt))
        }
        Ok(_) => Err(error("coordinator refresh marker exceeds 512 bytes")),
        Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(failure) => Err(error(failure)),
    }
}

fn truncate(text: &mut String, limit: usize) {
    if text.len() <= limit {
        return;
    }
    let mut cutoff = limit;
    while !text.is_char_boundary(cutoff) {
        cutoff = cutoff.saturating_sub(1);
    }
    text.truncate(cutoff);
}

#[implements("FR-054-AC-6")]
fn terminal(observation: &Observation, ticket: &str) -> bool {
    observation
        .inventory
        .member_tickets
        .contains(&ticket.to_uppercase())
        && observation.inventory.observed_ms <= observation.observed_ms
        && observation
            .observed_ms
            .saturating_sub(observation.inventory.observed_ms)
            <= CACHE_MAX_AGE_MS
        && observation
            .inventory
            .terminal_tickets
            .get(&ticket.to_uppercase())
            .is_some_and(|state| {
                matches!(
                    state,
                    crate::WorkflowStateType::Completed
                        | crate::WorkflowStateType::Canceled
                        | crate::WorkflowStateType::Duplicate
                )
            })
}

#[implements("FR-054-AC-6")]
fn expected_work(lane: &super::LaneObservation, ticket: &str) -> bool {
    lane.unavailable.is_none()
        && matches!(lane.class, ClassKind::Working | ClassKind::Waiting)
        && lane
            .focus
            .as_deref()
            .is_some_and(|focus| focus.eq_ignore_ascii_case(ticket))
}

/// The operator pauses of the scoped lanes, in lane order.
#[implements("FR-054-AC-16")]
fn parked_lanes(lanes: &[super::LaneObservation]) -> Vec<relay_work_wire::LanePauseRecord> {
    lanes.iter().filter_map(|lane| lane.pause.clone()).collect()
}

/// How the relay lane focus compares with the lane's assigned ticket: `None` when the lane has
/// no assigned ticket, no focus record, or a focus on that ticket.
#[implements("FR-054-AC-17")]
fn focus_check(lane: &super::LaneObservation, head: Option<&str>) -> Option<String> {
    let (head, target) = (head?, lane.lane_focus.as_ref()?);
    if target.kind == relay_work_wire::FocusTargetKind::Ticket
        && target.id.eq_ignore_ascii_case(head)
    {
        return None;
    }
    Some(format!(
        "lane focus {}:{} is not its assigned ticket {head}",
        target.kind.as_str(),
        target.id
    ))
}

#[implements("FR-054-AC-4", "FR-054-AC-6")]
fn order_permits_existing(lane: &super::LaneObservation, head: Option<&str>) -> bool {
    match lane.order_ownership {
        super::OrderOwnership::Clear => true,
        super::OrderOwnership::Unknown => false,
        super::OrderOwnership::Pending => head.is_some_and(|head| {
            !lane.pending_order_tickets.is_empty()
                && lane
                    .pending_order_tickets
                    .iter()
                    .all(|ticket| ticket.eq_ignore_ascii_case(head))
        }),
    }
}

fn finding_priority(kind: ConditionKind) -> u8 {
    match kind {
        ConditionKind::AssignedIdle => 0,
        ConditionKind::NeedsAssignment => 1,
        ConditionKind::StaleOrder => 2,
        ConditionKind::SourceFault => 3,
    }
}

#[implements("FR-054-AC-4", "FR-054-AC-6")]
fn remaining_assignments(
    observation: &Observation,
    lane: &super::LaneObservation,
) -> Option<Vec<String>> {
    lane.assignments.as_ref().map(|tickets| {
        tickets
            .iter()
            .filter(|ticket| !terminal(observation, ticket))
            .cloned()
            .collect()
    })
}

#[cfg(test)]
mod generation_race_tests {
    use super::*;
    use crate::coordinator::{Inventory, SCHEMA_VERSION};
    use ix_trace_rs::trace;
    use std::cell::RefCell;
    use std::sync::mpsc::{self, Receiver, Sender};

    thread_local! {
        static SQL_WAIT: RefCell<Option<(Sender<()>, Receiver<()>)>> = const { RefCell::new(None) };
    }

    fn wait_for_release(_attempt: i32) -> bool {
        SQL_WAIT.with(|slot| {
            if let Some((entered, release)) = slot.borrow_mut().take() {
                entered.send(()).expect("signal real SQLite contention");
                release.recv().expect("wait for newer committed refresh");
            }
        });
        true
    }

    #[test]
    #[trace("FR-054-AC-5", "FR-054-AC-8")]
    fn superseded_writer_rechecks_generation_after_the_sql_transaction_wait() {
        let directory = tempfile::tempdir().expect("scratch state");
        let path = directory.path().join("guard.sqlite3");
        let entry = Program {
            coordinator: "draco:qsl:plan".into(),
            scope: "/tmp/scope.toml".into(),
            enforce: false,
        };
        let mut older = Store::open(&path).expect("older connection");
        let first = Store::begin_refresh(&path, &entry.coordinator, "qsl").expect("first attempt");
        let lock = Connection::open(&path).expect("external transaction");
        lock.execute_batch("BEGIN IMMEDIATE")
            .expect("hold SQL write gate");
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let older_entry = entry.clone();
        let older_write = std::thread::spawn(move || {
            SQL_WAIT.with(|slot| *slot.borrow_mut() = Some((entered_tx, release_rx)));
            older
                .0
                .busy_handler(Some(wait_for_release))
                .expect("observe native SQL wait");
            older.observe_attempt(
                "qsl",
                &older_entry,
                Observation {
                    observed_ms: 1_000,
                    scope_revision: "older".into(),
                    binding: None,
                    lanes: Vec::new(),
                    inventory: Inventory {
                        historical_ownership_gaps: Vec::new(),
                        ownership_baseline_epoch_ms: None,
                        ownership_baseline_proof_hash: None,
                        observed_ms: 1_000,
                        ready: Vec::new(),
                        open_tickets: BTreeMap::new(),
                        member_tickets: Default::default(),
                        terminal_tickets: BTreeMap::new(),
                        complete: false,
                        unavailable: Vec::new(),
                    },
                    faults: BTreeMap::new(),
                },
                &first,
            )
        });
        entered_rx
            .recv()
            .expect("older writer passed initial marker check and hit real SQL lock");
        let second = Store::begin_refresh(&path, &entry.coordinator, "qsl")
            .expect("superseding attempt independent of SQL");
        let newer = Report {
            schema_version: SCHEMA_VERSION,
            generation: Some(second.clone()),
            program: "qsl".into(),
            coordinator: entry.coordinator.clone(),
            scope_revision: "newer".into(),
            observed_ms: 2_000,
            complete: false,
            result: ResultKind::Unknown,
            binding: None,
            lanes: Vec::new(),
            findings: Vec::new(),
            parked: Vec::new(),
            inventory: Inventory {
                historical_ownership_gaps: Vec::new(),
                ownership_baseline_epoch_ms: None,
                ownership_baseline_proof_hash: None,
                observed_ms: 2_000,
                ready: Vec::new(),
                open_tickets: BTreeMap::new(),
                member_tickets: Default::default(),
                terminal_tickets: BTreeMap::new(),
                complete: false,
                unavailable: Vec::new(),
            },
        };
        lock.execute(
            "INSERT INTO guard_reports(coordinator,program,report) VALUES(?1,?2,?3)",
            params![
                entry.coordinator,
                "qsl",
                serde_json::to_string(&newer).expect("typed newest cache")
            ],
        )
        .expect("newer writer owns gate first");
        lock.execute_batch("COMMIT").expect("publish newer cache");
        release_tx.send(()).expect("release older SQL waiter");
        assert!(older_write.join().expect("older writer thread").is_err());
        let cached = Store::open(&path)
            .expect("reopen")
            .read(&entry.coordinator, "qsl")
            .expect("read")
            .expect("newest cache remains");
        assert_eq!(cached.scope_revision, "newer");
        assert_eq!(cached.generation.as_deref(), Some(second.as_str()));
    }
}

#[cfg(test)]
mod status_request_tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    #[trace("FR-054-AC-14")]
    fn recorded_status_requests_are_read_back_newest_first_and_bounded() {
        let directory = tempfile::tempdir().expect("scratch state");
        let mut store = Store::open(&directory.path().join("guard.sqlite3")).expect("store");
        for at in 0..10_i64 {
            let id: relay_core::StatusRequestId =
                format!("status-{at}-1").parse().expect("request id");
            store
                .record_status_requests("draco:qsl:arch", "qsl", &[(id, at)])
                .expect("record");
        }

        let requests = store
            .status_requests("draco:qsl:arch", "qsl")
            .expect("read");

        assert_eq!(requests.len(), 8);
        assert_eq!(requests[0].as_str(), "status-9-1");
        assert_eq!(requests[7].as_str(), "status-2-1");
        assert!(
            store
                .status_requests("draco:qsl:arch", "other")
                .expect("read")
                .is_empty()
        );
    }

    #[test]
    #[trace("FR-054-AC-11", "FR-054-AC-14")]
    fn recording_an_old_request_again_keeps_its_creation_order() {
        let directory = tempfile::tempdir().expect("scratch state");
        let mut store = Store::open(&directory.path().join("guard.sqlite3")).expect("store");
        let old: relay_core::StatusRequestId = "status-old".parse().expect("request id");
        let fresh: relay_core::StatusRequestId = "status-fresh".parse().expect("request id");
        store
            .record_status_requests("draco:qsl:arch", "qsl", &[(old.clone(), 100)])
            .expect("record old");
        store
            .record_status_requests("draco:qsl:arch", "qsl", &[(fresh.clone(), 200)])
            .expect("record fresh");
        store
            .record_status_requests("draco:qsl:arch", "qsl", &[(old.clone(), 300)])
            .expect("record old again");

        let requests = store
            .status_requests("draco:qsl:arch", "qsl")
            .expect("read");

        assert_eq!(requests, [fresh, old]);
    }
}
