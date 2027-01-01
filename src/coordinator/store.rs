// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One atomic store for observation continuity, cached reports and reminder claims.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ix_trace_rs::implements;

use crate::program_review::AssignmentMode;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use super::{Binding, ConditionKind, Finding, GuardError, Observation, Program, Report};
use super::{
    CACHE_MAX_AGE_MS, COOLDOWN_MS, IDLE_AFTER_MS, MAX_GAP_MS, REMINDER_LIMIT, SCHEMA_VERSION,
};
use crate::fleet::ClassKind;

mod collection;
pub(super) use collection::Collection;

pub(super) struct Store(Connection, PathBuf);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RefreshAttempt {
    schema_version: u32,
    generation: String,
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
        discard_other_versions(&connection)?;
        connection
            .execute_batch(
                "PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS guard_meta(version INTEGER NOT NULL);
",
            )
            .map_err(error)?;
        connection
            .execute(
                "INSERT INTO guard_meta SELECT ?1 WHERE NOT EXISTS(SELECT 1 FROM guard_meta)",
                [SCHEMA_VERSION],
            )
            .map_err(error)?;
        connection.execute_batch("
            CREATE TABLE IF NOT EXISTS guard_reports(coordinator TEXT NOT NULL,program TEXT NOT NULL,report TEXT NOT NULL,PRIMARY KEY(coordinator,program));
            CREATE TABLE IF NOT EXISTS guard_conditions(coordinator TEXT NOT NULL,program TEXT NOT NULL,id TEXT NOT NULL,finding TEXT NOT NULL,PRIMARY KEY(coordinator,program,id));
            CREATE TABLE IF NOT EXISTS guard_binding_hints(coordinator TEXT NOT NULL,program TEXT NOT NULL,binding TEXT NOT NULL,PRIMARY KEY(coordinator,program));
            CREATE TABLE IF NOT EXISTS guard_prompt_budget(coordinator TEXT PRIMARY KEY,last_prompt_ms INTEGER NOT NULL);")
            .map_err(error)?;
        connection
            .execute_batch(collection::SCHEMA)
            .map_err(error)?;
        let version: u32 = connection
            .query_row("SELECT version FROM guard_meta", [], |row| row.get(0))
            .map_err(error)?;
        if version != SCHEMA_VERSION {
            return Err(error(
                "unsupported coordinator store version; delete the state database to reset it",
            ));
        }
        Ok(Self(connection, path.to_owned()))
    }

    pub(super) fn read(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Option<Report>, GuardError> {
        read_report(&self.0, coordinator, program)
    }

    #[implements("FR-054-AC-25")]
    pub(super) fn read_current(
        &self,
        coordinator: &str,
        program: &str,
    ) -> Result<Option<Report>, GuardError> {
        let report = self.read(coordinator, program)?;
        let current = current_generation(&self.1, coordinator, program)?;
        Ok(report.filter(|report| report.generation == current))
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
        "FR-054-AC-29",
        "FR-054-AC-1",
        "FR-054-AC-2",
        "FR-054-AC-3",
        "FR-054-AC-4",
        "FR-054-AC-5",
        "FR-054-AC-6",
        "FR-054-AC-13",
        "FR-054-AC-16",
        "FR-054-AC-17",
        "FR-054-AC-22",
        "FR-054-AC-23",
        "FR-054-AC-24",
        "FR-059-AC-5"
    )]
    fn observe_inner(
        &mut self,
        program: &str,
        entry: &Program,
        mut observation: Observation,
        attempt: Option<&str>,
    ) -> Result<Report, GuardError> {
        let managed = match attempt {
            Some(id) => collection::qualified(&self.0, id, entry, program, &observation)?,
            None => false,
        };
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
            observation.inventory.evidence_complete = false;
            observation.inventory.ready.clear();
            observation.faults.insert(
                "scope_inventory_freshness".into(),
                "scoped inventory expired or is future dated at observation completion".into(),
            );
        }
        // Membership comes from the workspace alone; missing ownership evidence leaves it.
        let members_known =
            observation.inventory.evidence_complete || observation.inventory.membership_read;
        for lane in &mut observation.lanes {
            if lane.pause.is_some() {
                // A parked lane keeps its queue and order reservations but raises nothing.
                continue;
            }
            let fleet_reason = observation
                .faults
                .get(&format!("lane:{}", lane.lane))
                .cloned()
                .or_else(|| lane.unavailable.clone());
            if !inventory_fresh {
                lane.unavailable = Some("scoped ownership snapshot is not fresh".into());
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
            let known_incident = matches!(
                lane.class,
                ClassKind::Dead | ClassKind::Blocked | ClassKind::Loop | ClassKind::Stuck
            );
            if !(entry.scope.protected() && known_incident)
                && !matches!(
                    lane.class,
                    ClassKind::Working | ClassKind::Waiting | ClassKind::Idle
                )
            {
                let reason = investigation_reason(lane.class, fleet_reason.as_deref());
                lane.unavailable = Some(reason.clone());
                observation
                    .faults
                    .insert(format!("lane:{}", lane.lane), reason);
            }
            if members_known
                && lane.assignments.as_ref().is_some_and(|tickets| {
                    tickets.iter().any(|ticket| {
                        !observation
                            .inventory
                            .member_tickets
                            .contains(&ticket.to_uppercase())
                    })
                })
            {
                let reason = "assignment scope membership is unverified; preserve the queue and investigate the scope conflict".to_owned();
                lane.unavailable.get_or_insert_with(|| reason.clone());
                observation
                    .faults
                    .insert(format!("scope:{}", lane.lane), reason);
            }
        }
        if !managed
            && let Some(attempt) = attempt
            && current_generation(&self.1, &entry.coordinator, program)?.as_deref() != Some(attempt)
        {
            return Err(error("collection superseded by a newer refresh"));
        }
        let transaction = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        if !managed
            && let Some(attempt) = attempt
            && current_generation(&self.1, &entry.coordinator, program)?.as_deref() != Some(attempt)
        {
            return Err(error(
                "collection superseded while waiting for state transaction",
            ));
        }
        let previous = read_report(&transaction, &entry.coordinator, program)?;
        if managed {
            transaction
                .execute_batch("SAVEPOINT evaluation")
                .map_err(error)?;
        }
        if let Some(binding) = observation
            .binding
            .as_ref()
            .or_else(|| previous.as_ref().and_then(|report| report.binding.as_ref()))
        {
            let encoded = serde_json::to_string(binding).map_err(error)?;
            transaction.execute("INSERT INTO guard_binding_hints(coordinator,program,binding) VALUES(?1,?2,?3) ON CONFLICT(coordinator,program) DO UPDATE SET binding=excluded.binding", params![entry.coordinator, program, encoded]).map_err(error)?;
        }
        let mut stored = read_conditions(&transaction, &entry.coordinator, program)?;
        let ready_queue = observation.assignment.is_ready_queue();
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
                    && old.assignments == lane.assignments
                    && old.scope.as_ref().map(|scope| scope.set_at_ms)
                        == lane.scope.as_ref().map(|scope| scope.set_at_ms)
                    && old.signals.as_ref().and_then(|s| s.scope_set_at_ms)
                        == lane.signals.as_ref().and_then(|s| s.scope_set_at_ms)
            });
            let remaining = remaining_assignments(&observation, lane);
            let assignments = remaining.as_deref();
            if lane.class == ClassKind::Idle && lane.unavailable.is_none() {
                let selected = lane
                    .signals
                    .as_ref()
                    .and_then(|signals| signals.report_duty(entry.scope.protected()));
                let first_ticket = assignments
                    .and_then(|tickets| {
                        tickets.iter().find(|ticket| {
                            (lane.signals.is_none()
                                || selected.is_some_and(|(id, _)| ticket.eq_ignore_ascii_case(id)))
                                && observation
                                    .inventory
                                    .actionable_tickets
                                    .contains(&ticket.to_ascii_uppercase())
                        })
                    })
                    .cloned();
                if first_ticket.is_none() && assignments.is_some_and(|tickets| !tickets.is_empty())
                {
                    // Open but blocked work still reserves the lane.
                    continue;
                }
                if first_ticket.is_none()
                    && lane
                        .signals
                        .as_ref()
                        .is_some_and(|signals| !signals.can_staff())
                {
                    continue;
                }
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
                let since = since
                    .max(lane.scope.as_ref().map_or(0, |s| s.set_at_ms))
                    .max(
                        lane.signals
                            .as_ref()
                            .and_then(|s| s.scope_set_at_ms)
                            .unwrap_or_default(),
                    );
                // Outside the ready queue an idle unassigned lane needs work whatever the queue holds.
                if first_ticket.is_some() || !ready_queue || !observation.inventory.ready.is_empty()
                {
                    let mut finding = prior.cloned().unwrap_or_else(|| Finding {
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
                    finding.action = if let Some((ticket, action)) = selected {
                        format!(
                            "Verify {action} for assigned ticket {ticket} against the latest lead check before intervening"
                        )
                    } else if let Some(ticket) = &first_ticket {
                        format!(
                            "Resume assigned ticket {ticket}, the first actionable item in the lane's assignment list"
                        )
                    } else if observation.assignment == AssignmentMode::Blocks {
                        "Assign the next Block: `ix-board fleet assign <lane> --block <slug> <tickets>` (no ready queue in blocks mode)".to_owned()
                    } else if observation.assignment == AssignmentMode::Chunks {
                        "Assign the next plan chunk (`ix-board scope plan`); no ready queue in chunks mode".to_owned()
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
                    if let Some(check) = &lane.out_of_scope {
                        finding.action.push_str("; ");
                        finding.action.push_str(check);
                    }
                    finding.suppressed = if !ready_queue && assignments.is_none() {
                        Some("ownership_unknown".into())
                    } else if ready_queue
                        && (assignments.is_none()
                            || (kind == ConditionKind::NeedsAssignment
                                && observation.inventory.ready.is_empty()))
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
                    if observation
                        .lanes
                        .iter()
                        .any(|lane| lane.lane.eq_ignore_ascii_case(&old.lane))
                    {
                        !fault_groups.contains_key(&old.lane)
                    } else {
                        !fault_groups.contains_key(&old.lane)
                            && observation.inventory.evidence_complete
                            && observation.binding.is_some()
                    }
                }
                ConditionKind::NeedsAssignment if !ready_queue => row.is_some_and(|lane| {
                    lane.unavailable.is_none()
                        && (matches!(lane.class, ClassKind::Working | ClassKind::Waiting)
                            || lane
                                .assignments
                                .as_ref()
                                .is_some_and(|held| !held.is_empty()))
                }),
                ConditionKind::NeedsAssignment => row.is_some_and(|lane| {
                    lane.unavailable.is_none()
                        && (matches!(lane.class, ClassKind::Working | ClassKind::Waiting)
                            || (lane.class == ClassKind::Idle
                                && remaining_assignments(&observation, lane)
                                    .as_ref()
                                    .is_some_and(Vec::is_empty)
                                && observation.inventory.evidence_complete
                                && observation.inventory.ready.is_empty()))
                }),
                ConditionKind::AssignedIdle => old.ticket.as_deref().is_some_and(|ticket| {
                    terminal(&observation, ticket)
                        || row.is_some_and(|lane| expected_work(lane, ticket))
                }),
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
            && observation.inventory.evidence_complete
            && observation.binding.is_some()
            && observation
                .lanes
                .iter()
                .filter(|lane| lane.pause.is_none())
                .all(|lane| lane.unavailable.is_none());
        let actionable = findings.iter().any(|finding| {
            finding.kind != ConditionKind::SourceFault && (finding.eligible || finding.escalated)
        });
        let exhausted = ready_queue
            && observation.inventory.ready.is_empty()
            && observation
                .lanes
                .iter()
                .filter(|lane| lane.class == ClassKind::Idle)
                .all(|lane| {
                    remaining_assignments(&observation, lane)
                        .as_ref()
                        .is_some_and(Vec::is_empty)
                });
        // Local diagnostic reports can describe a caller's slice. A protected
        // observation always requires the exact published roster and plan.
        let protected = entry.scope.protected();
        let expected = entry
            .scope
            .lanes
            .iter()
            .map(|l| l.address.to_lowercase())
            .collect::<std::collections::BTreeSet<_>>();
        let actual = observation
            .lanes
            .iter()
            .map(|l| l.lane.to_lowercase())
            .collect::<std::collections::BTreeSet<_>>();
        let mut active = observation
            .lanes
            .iter()
            .filter(|lane| lane.pause.is_none())
            .peekable();
        let waiting = active.peek().is_some()
            && active.all(|lane| matches!(lane.class, ClassKind::Working | ClassKind::Waiting));
        let contained = waiting
            && observation.inventory.membership_read
            && !observation.faults.is_empty()
            && observation.faults.keys().all(|source| {
                source.starts_with("github.")
                    || (source.starts_with("annotation:")
                        && fault_lane(source, &observation.lanes).is_some())
            })
            && observation
                .lanes
                .iter()
                .all(|lane| lane.pause.is_some() || lane.unavailable.is_none());
        let cut = crate::plan::authority::coordination::observation::Cut {
            roster: !observation.lanes.is_empty()
                && if protected {
                    actual == expected
                        && actual.len() == observation.lanes.len()
                        && expected.len() == entry.scope.lanes.len()
                } else {
                    observation.binding.is_some()
                },
            plan: if protected {
                inventory_fresh && members_known
            } else {
                actionable || complete || contained
            },
            readable: !protected
                || observation
                    .lanes
                    .iter()
                    .any(|lane| lane.pause.is_some() || lane.class != ClassKind::Unknown),
            due: actionable,
            pending: if !protected {
                waiting
            } else {
                !complete
                    || !findings.is_empty()
                    || observation.lanes.iter().any(|lane| {
                        lane.pause.is_some()
                            || matches!(
                                lane.class,
                                ClassKind::Working
                                    | ClassKind::Waiting
                                    | ClassKind::Unknown
                                    | ClassKind::Dead
                                    | ClassKind::Blocked
                                    | ClassKind::Loop
                                    | ClassKind::Stuck
                            )
                    })
            },
            exhausted,
        };
        let (result, global_gap) = cut.evaluate();
        if protected && let Some(gap) = global_gap {
            observation
                .inventory
                .unavailable
                .insert(0, format!("{gap:?}"));
            observation.inventory.evidence_complete = false;
        }
        let report = Report {
            schema_version: SCHEMA_VERSION,
            generation: attempt.map(str::to_owned),
            program: program.to_owned(),
            coordinator: entry.coordinator.clone(),
            scope_revision: observation.scope_revision,
            observed_ms: observation.observed_ms,
            evidence_complete: complete && (!protected || global_gap.is_none()),
            assignment: observation.assignment,
            result,
            binding: observation.binding,
            lanes: observation.lanes,
            inventory: observation.inventory,
            findings,
            parked,
        };
        if managed {
            let older = previous
                .as_ref()
                .is_some_and(|prior| prior.observed_ms > report.observed_ms)
                || current_generation(&self.1, &entry.coordinator, program)?.as_deref() != attempt;
            collection::publish(transaction, &report, older)?;
            return Ok(report);
        }
        save(&transaction, &report)?;
        transaction.commit().map_err(error)?;
        Ok(report)
    }

    #[implements(
        "FR-1574-AC-1",
        "FR-054-AC-5",
        "FR-054-AC-6",
        "FR-054-AC-7",
        "FR-054-AC-22",
        "FR-054-AC-23"
    )]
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
        if entry.scope.protected() {
            for finding in &report.findings {
                if finding.eligible
                    && !finding.escalated
                    && finding.suppressed.is_none()
                    && let Ok(receipt) =
                        crate::plan::authority::coordination::intervention::reminder(
                            program,
                            &finding.lane,
                            &finding.id,
                            &binding.session_id,
                            now,
                        )
                {
                    return Ok(Some(format!(
                        "{} [{}] {} [E086 {receipt}]",
                        finding.lane, finding.id, finding.action
                    )));
                }
            }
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
        for finding in &mut report.findings {
            if lines.len() >= 5 {
                break;
            }
            if finding.kind != ConditionKind::SourceFault
                && (report.inventory.observed_ms > now
                    || now.saturating_sub(report.inventory.observed_ms) > CACHE_MAX_AGE_MS)
            {
                continue;
            }
            // Older cached reports lack positive delivery eligibility evidence.
            let actionable = |ticket: &str| {
                report
                    .inventory
                    .actionable_tickets
                    .contains(&ticket.to_ascii_uppercase())
            };
            // Outside the ready queue staffing does not draw on ready tickets.
            if finding.kind == ConditionKind::NeedsAssignment
                && report.assignment.is_ready_queue()
                && (staffing_claims >= report.inventory.ready.len()
                    || !report
                        .inventory
                        .ready
                        .iter()
                        .all(|ticket| actionable(ticket)))
            {
                continue;
            }
            if finding.kind == ConditionKind::AssignedIdle
                && !finding.ticket.as_deref().is_some_and(actionable)
            {
                continue;
            }
            if finding.kind == ConditionKind::AssignedIdle
                && report
                    .lanes
                    .iter()
                    .find(|lane| lane.lane == finding.lane)
                    .is_none_or(|lane| lane.unavailable.is_some())
            {
                continue;
            }
            apply_suppression(finding, now);
            if !finding.eligible || finding.suppressed.is_some() {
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
    finding.kind == ConditionKind::SourceFault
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

/// Drops every table of a store written at another schema version, so it is rebuilt empty.
/// The store only caches state; nothing is converted.
#[implements("FR-054-AC-21")]
fn discard_other_versions(connection: &Connection) -> Result<(), GuardError> {
    let has_meta: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='guard_meta')",
            [],
            |row| row.get(0),
        )
        .map_err(error)?;
    if !has_meta {
        return Ok(());
    }
    let version: Option<u32> = connection
        .query_row("SELECT version FROM guard_meta", [], |row| row.get(0))
        .optional()
        .map_err(error)?;
    if version.is_none_or(|version| version == SCHEMA_VERSION) {
        return Ok(());
    }
    connection
        .execute_batch(
            "DROP TABLE IF EXISTS guard_reports; DROP TABLE IF EXISTS guard_conditions;
             DROP TABLE IF EXISTS guard_binding_hints; DROP TABLE IF EXISTS guard_prompt_budget;
             DROP TABLE IF EXISTS guard_collections; DROP TABLE IF EXISTS guard_meta;",
        )
        .map_err(error)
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
            .observed
            .as_deref()
            .is_some_and(|observed| observed.eq_ignore_ascii_case(ticket))
}

/// The operator pauses of the scoped lanes, in lane order.
#[implements("FR-054-AC-16")]
fn parked_lanes(lanes: &[super::LaneObservation]) -> Vec<relay_work_wire::LanePauseRecord> {
    lanes.iter().filter_map(|lane| lane.pause.clone()).collect()
}

fn finding_priority(kind: ConditionKind) -> u8 {
    match kind {
        ConditionKind::AssignedIdle => 0,
        ConditionKind::NeedsAssignment => 1,
        ConditionKind::SourceFault => 2,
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
    #[trace("FR-054-AC-21")]
    fn a_store_of_another_schema_version_is_discarded_and_rebuilt() {
        let directory = tempfile::tempdir().expect("scratch state");
        let path = directory.path().join("guard.sqlite3");
        drop(Store::open(&path).expect("new store"));
        let old = Connection::open(&path).expect("old store");
        old.execute_batch(
            "UPDATE guard_meta SET version=2;
             INSERT INTO guard_reports VALUES('a:b:c','qsl','{\"schema_version\":2,\"lanes\":[{\"focus\":null}]}');",
        )
        .expect("plant an old report");
        drop(old);
        let store = Store::open(&path).expect("an old store is discarded, not refused");
        assert!(
            store
                .read("a:b:c", "qsl")
                .expect("no decode error")
                .is_none()
        );
        let version: u32 = store
            .0
            .query_row("SELECT version FROM guard_meta", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    #[trace("FR-054-AC-5", "FR-054-AC-8")]
    fn superseded_writer_rechecks_generation_after_the_sql_transaction_wait() {
        let directory = tempfile::tempdir().expect("scratch state");
        let path = directory.path().join("guard.sqlite3");
        let entry = Program {
            coordinator: "draco:qsl:plan".into(),
            scope: Box::new(crate::program_review::ProgramScope::new("qsl")),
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
                        observed_ms: 1_000,
                        ready: Vec::new(),
                        open_tickets: BTreeMap::new(),
                        member_tickets: Default::default(),
                        membership_read: false,
                        actionable_tickets: Default::default(),
                        terminal_tickets: BTreeMap::new(),
                        evidence_complete: false,
                        unavailable: Vec::new(),
                    },
                    faults: BTreeMap::new(),
                    assignment: Default::default(),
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
            evidence_complete: false,
            assignment: Default::default(),
            result: crate::coordinator::ResultKind::Unknown,
            binding: None,
            lanes: Vec::new(),
            findings: Vec::new(),
            parked: Vec::new(),
            inventory: Inventory {
                observed_ms: 2_000,
                ready: Vec::new(),
                open_tickets: BTreeMap::new(),
                member_tickets: Default::default(),
                membership_read: false,
                actionable_tickets: Default::default(),
                terminal_tickets: BTreeMap::new(),
                evidence_complete: false,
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
