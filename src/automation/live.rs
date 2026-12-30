// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Watcher effects. Only a verified planner can start a project and only a verified
//! orchestrator can replenish. Neither operation takes a wake claim.

use super::{
    ProgramDefinition, ProgramScope, Queue, Start, StartState, cached_snapshot, matches_role, plan,
    program_registry, snapshot,
};
use crate::{
    Deadline, LinearGraphQlSource, SystemClock, WorkspaceSnapshot, WorkspaceSource,
    agents::{WorkerRole, WorkerState},
    fleet::{ClassKind, FleetConfig, FleetReport, LaneRow, lane_scope, ledger},
    lead,
    work_scope::{Scope, now_ms},
};
use ix_trace_rs::implements;
use relay_core::{DirectoryRead, Message, Relay, Target, program::ProgramDoc};
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};

struct Program<'a> {
    relay: &'a mut Relay,
    doc: ProgramDoc,
    program: ProgramScope,
}

impl Program<'_> {
    #[implements("FR-061-AC-3", "FR-061-AC-4")]
    fn persist(&mut self, caller: &str) -> Result<(), String> {
        let body = self.program.to_body().map_err(|e| e.to_string())?;
        self.doc = self
            .relay
            .put_program_doc(&self.doc.name, Some(self.doc.revision), &body, caller)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[implements("FR-061-AC-4")]
    fn activate(
        &mut self,
        caller: &str,
        start: &Start,
        baseline: &WorkspaceSnapshot,
    ) -> Result<(), String> {
        let source = LinearGraphQlSource::from_env().map_err(|e| e.to_string())?;
        source.start_approved(&start.project, &start.updated_at, || {
            // The pass snapshot may now be old. Force one bounded delta per actual
            // claim, including when several projects are considered in one pass.
            let deadline = Deadline::start(&SystemClock, Duration::from_secs(15));
            let fresh = source
                .refresh_workspace_evaluated(Some(baseline), Some(&deadline))
                .map_err(|e| e.to_string())?;
            plan::confirm_start(&self.program, &fresh, start, now_ms() / 1000)?;
            deadline.remaining().map_err(|e| e.to_string())?;
            let grant = self
                .program
                .automation
                .starts
                .iter_mut()
                .find(|s| *s == start)
                .ok_or("project approval changed")?;
            grant.state = StartState::Claimed;
            self.persist(caller)
        })?;
        self.program
            .automation
            .starts
            .retain(|s| s.project != start.project);
        self.persist(caller)
    }

    #[implements("FR-061-AC-3")]
    fn shortage(&mut self, queue: &Queue, caller: &str) -> Result<&'static str, String> {
        let planner = &queue.approved_by;
        let recipient = if caller.eq_ignore_ascii_case(planner) {
            None
        } else {
            let addr = planner.parse().map_err(|_| "invalid planner")?;
            let DirectoryRead::Unique(r) = self
                .relay
                .directory_recipient(&addr)
                .map_err(|e| e.to_string())?
            else {
                return Err("no unique verified planner".into());
            };
            Some(r)
        };
        let grant = self
            .program
            .automation
            .queues
            .iter_mut()
            .find(|q| *q == queue)
            .ok_or("approval changed")?;
        grant.shortage_reported = true;
        self.persist(caller)?;
        let Some(r) = recipient else {
            return Ok("planner-local");
        };
        let msg = Message {
            from: caller.parse().map_err(|_| "invalid orchestrator")?,
            to: Target::Agent(r.registration.name.clone()),
            text: format!(
                "No eligible tickets remain in the approved {} queue {}. Review the queue and approve additional work if needed.",
                self.doc.name, queue.name
            ),
            sent_at_ms: now_ms(),
            forwarded: false,
        };
        self.relay
            .send_directory(&msg, &r)
            .map_err(|e| format!("planner notice unconfirmed: {e}"))?;
        Ok("queued")
    }
}

#[implements("FR-061-AC-2", "FR-061-AC-3")]
fn eligible(row: &LaneRow, config: &FleetConfig) -> Result<(), String> {
    if row.pause.is_some()
        || !matches!(
            row.class,
            ClassKind::Working | ClassKind::Idle | ClassKind::Waiting
        )
    {
        return Err("lane unavailable or paused".into());
    }
    let activity = row.activity.as_ref().ok_or("activity unknown")?;
    let session = row.session_id.as_ref().ok_or("session unknown")?;
    if !activity.sources.complete()
        || activity
            .sources
            .turn
            .value
            .as_ref()
            .and_then(|t| t.session_id.value())
            != Some(session)
        || !activity.sources.pane_live
        || activity.sources.workers.value.as_ref().is_none_or(|ws| {
            ws.iter().any(|w| {
                w.role != WorkerRole::Internal
                    && (w.state == WorkerState::Unknown || !w.issues.is_empty())
            })
        })
    {
        return Err("incomplete lane evidence".into());
    }
    let path = ledger::resolve_path(config).map_err(|e| e.to_string())?;
    let history = ledger::capacity::status(&path).map_err(|e| e.to_string())?;
    if history.hosts.iter().any(|h| {
        h.draining_lanes
            .iter()
            .any(|l| l.eq_ignore_ascii_case(&row.lane))
    }) {
        return Err("lane draining".into());
    }
    Ok(())
}

struct Allocation<'a> {
    programs: program_registry::Programs,
    config: &'a FleetConfig,
    data: &'a WorkspaceSnapshot,
    caller: Option<&'a str>,
    held: BTreeMap<String, Scope>,
    // Exact spelling and timestamps from the same read, including broad and parent scopes.
    fence: BTreeMap<String, relay_core::LaneScope>,
}

impl Allocation<'_> {
    #[implements("FR-061-AC-2", "FR-061-AC-3")]
    fn replenish(
        &mut self,
        p: &mut Program<'_>,
        q: &Queue,
        row: &LaneRow,
        spent: &[String],
    ) -> Result<(Value, bool), String> {
        // Replenishment is how a ready queue feeds lanes; other modes assign work explicitly.
        if !p.program.assignment.is_ready_queue() {
            return Err("assignment_mode".into());
        }
        let lane = &row.lane;
        plan::unique_owner(&self.programs, &p.doc.name, lane)?;
        let prior = self.held.get(&lane.to_lowercase());
        if prior != row.scope.as_ref() {
            return Err("scope changed".into());
        }
        let inventory = plan::inventory(&p.program, q, lane, self.data, &self.held, spent)?;
        let mut result = json!({"lane":lane,"inventory":inventory,"target":q.target_inventory,"effect":"observe"});
        if let Err(reason) = eligible(row, self.config) {
            result["suppressed"] = json!(reason);
            return Ok((result, false));
        }
        if inventory.append.is_empty() {
            return Ok((result, inventory.actionable < q.target_inventory));
        }
        let actor = p.program.orchestrator.as_deref().ok_or("no orchestrator")?;
        let mut next = plan::append(prior, &inventory.append, actor);
        for entry in next.refs.iter_mut().rev().take(inventory.append.len()) {
            entry.label = Some(
                plan::member(&p.program, self.data, &entry.id)?
                    .title
                    .clone(),
            );
        }
        if self.caller.is_some() {
            let session = row.session_id.as_ref().ok_or("session unknown")?;
            let work = lead::read_work_with_timeout(
                &lead::Target {
                    lane: lane.clone(),
                    program: p.doc.name.clone(),
                },
                None,
                Duration::from_secs(2),
            )?;
            let binding = &work.binding;
            let (fresh, revision) = lane_scope::read_versioned(p.relay, lane)?;
            // Another program can add this lane without advancing our own revision.
            let current = program_registry::Programs::load_within(Duration::from_secs(2))
                .map_err(|e| e.to_string())?;
            plan::unique_owner(&current, &p.doc.name, lane)?;
            if work.version != 3
                || work.paused.is_some()
                || !binding.address.eq_ignore_ascii_case(lane)
                || binding.session != *session
                || fresh.as_ref() != prior
                || work.scope != prior.map(Into::into)
                || !(-250..=10_000).contains(&now_ms().saturating_sub(work.observed_at_ms))
                || !(0..=60).contains(&(now_ms() / 1000).saturating_sub(self.data.fetched_at))
            {
                return Err("stale or conflicting scope, session, pause or tracker".into());
            }
            let target = relay_core::AgentName::for_session(
                &binding.machine.parse().map_err(|_| "invalid machine")?,
                &session.parse().map_err(|_| "invalid session")?,
            );
            let assigned = p
                .relay
                .assign_approved(
                    lane,
                    &(&next).into(),
                    &target,
                    binding.process_id,
                    revision,
                    &p.doc,
                    &q.name,
                    &self.fence,
                )
                .map_err(|e| e.to_string())?;
            result["effect"] = json!("appended");
            result["scope_set_at_ms"] = json!(assigned.scope.set_at_ms);
            next.set_at_ms = assigned.scope.set_at_ms;
            self.fence
                .retain(|address, _| !address.eq_ignore_ascii_case(&assigned.lane));
            self.fence.insert(assigned.lane, assigned.scope);
        }
        // Reserve in the preview too, so a second lane cannot see the first lane's picks.
        self.held.insert(lane.to_lowercase(), next);
        Ok((result, false))
    }
}

/// Filter the projection only. The relay still fences the unmodified program document.
#[implements("FR-058-AC-4", "FR-061-AC-5")]
pub(super) fn selected_queues(policy: &super::Policy, selected: Option<&[String]>) -> Vec<Queue> {
    policy
        .queues
        .iter()
        .filter_map(|q| {
            let Some(lanes) = selected else {
                return Some(q.clone());
            };
            let selected_lanes: Vec<_> = q
                .lanes
                .iter()
                .filter(|address| lanes.iter().any(|l| l.eq_ignore_ascii_case(address)))
                .cloned()
                .collect();
            (!selected_lanes.is_empty()).then(|| Queue {
                lanes: selected_lanes,
                ..q.clone()
            })
        })
        .collect()
}

#[implements("FR-058-AC-4", "FR-061-AC-3")]
pub(super) fn queue_shortage(
    selected: Option<&[String]>,
    q: &Queue,
    lanes: &[Value],
    low: bool,
) -> Option<bool> {
    (selected.is_none()
        && lanes.len() == q.lanes.len()
        && lanes.iter().all(|l| l.get("error").is_none()))
    .then_some(low)
}

#[implements("FR-058-AC-4", "FR-061-AC-2", "FR-061-AC-3", "FR-061-AC-5")]
fn queues(
    p: &mut Program<'_>,
    config: &FleetConfig,
    fleet: &FleetReport,
    data: &WorkspaceSnapshot,
    caller: Option<&str>,
    selected: Option<&[String]>,
) -> Result<Vec<Value>, String> {
    let grants = selected_queues(&p.program.automation, selected);
    if grants.is_empty() {
        return Ok(vec![]);
    }
    if caller.is_some_and(|c| !matches_role(&p.program.orchestrator, c)) {
        return Err("replenishment requires verified program orchestrator".into());
    }
    let fence = p.relay.lane_scopes().map_err(|e| e.to_string())?;
    let mut supply = Allocation {
        programs: program_registry::Programs::load_within(Duration::from_secs(2))
            .map_err(|e| e.to_string())?,
        config,
        data,
        caller,
        held: fence
            .iter()
            .map(|(address, scope)| (address.to_lowercase(), Scope::from(scope.clone())))
            .collect(),
        fence,
    };
    if supply.held.len() != supply.fence.len() {
        return Err("ambiguous lane scope identity".into());
    }
    let mut results = Vec::new();
    for q in grants {
        let spent = p
            .relay
            .spent_approvals(&p.doc, &q.name)
            .map_err(|e| e.to_string())?;
        let mut shortage = false;
        let mut lanes = Vec::new();
        for lane in &q.lanes {
            let Some(row) = fleet
                .rows
                .iter()
                .find(|r| r.lane.eq_ignore_ascii_case(lane))
            else {
                continue;
            };
            match supply.replenish(p, &q, row, &spent) {
                Ok((result, low)) => {
                    shortage |= low;
                    lanes.push(result);
                }
                Err(reason) => lanes.push(json!({"lane":lane,"error":reason})),
            }
        }
        // Never infer a queue-wide shortage from a partial lane event.
        let shortage = queue_shortage(selected, &q, &lanes, shortage);
        let mut report = json!({"queue":q.name,"spent":spent,"lanes":lanes,"shortage":shortage});
        if shortage == Some(true)
            && !q.shortage_reported
            && let Some(actor) = caller
        {
            report["notice"] = json!(p.shortage(&q, actor)?);
        }
        results.push(report);
    }
    Ok(results)
}

#[implements("FR-061-AC-4", "FR-061-AC-5")]
fn starts(
    p: &mut Program<'_>,
    data: &WorkspaceSnapshot,
    caller: Option<&str>,
) -> Result<Vec<Value>, String> {
    if p.program.automation.starts.is_empty() {
        return Ok(vec![]);
    }
    if caller.is_some_and(|c| !matches_role(&p.program.planner, c)) {
        return Err("activation requires verified program planner".into());
    }
    let mut results = Vec::new();
    for start in p.program.automation.starts.clone() {
        let mut report = json!({"project":start.project});
        match plan::start_ready(&p.program, data, &start) {
            Ok(true) => {
                if let Some(actor) = caller {
                    p.activate(actor, &start, data)?;
                    report["effect"] = json!("started");
                } else {
                    report["effect"] = json!("would_start")
                }
            }
            Ok(false) => report["effect"] = json!("waiting"),
            Err(reason) => report["error"] = json!(reason),
        }
        results.push(report);
    }
    Ok(results)
}

#[implements("FR-058-AC-4", "FR-061-AC-5")]
pub(crate) fn tick(
    def: &ProgramDefinition,
    config: &FleetConfig,
    fleet: &FleetReport,
    replenish: bool,
    activate: bool,
    selected: Option<&[String]>,
) -> Result<Value, String> {
    tick_mode(def, config, fleet, replenish, activate, selected, false)
}

#[implements("FR-058-AC-2", "FR-061-AC-5", "FR-062-AC-3")]
pub(crate) fn tick_observer(
    def: &ProgramDefinition,
    config: &FleetConfig,
    fleet: &FleetReport,
    replenish: bool,
    activate: bool,
    selected: Option<&[String]>,
) -> Result<Value, String> {
    tick_mode(def, config, fleet, replenish, activate, selected, true)
}

fn tick_mode(
    def: &ProgramDefinition,
    config: &FleetConfig,
    fleet: &FleetReport,
    replenish: bool,
    activate: bool,
    selected: Option<&[String]>,
    observer: bool,
) -> Result<Value, String> {
    let policy = &def.scope().automation;
    if policy.is_empty()
        || selected.is_some_and(|lanes| {
            !policy.queues.iter().any(|queue| {
                queue
                    .lanes
                    .iter()
                    .any(|lane| lanes.iter().any(|l| l.eq_ignore_ascii_case(lane)))
            })
        })
    {
        return Ok(Value::Null);
    }
    let mut relay = lane_scope::connect(Duration::from_secs(2))?;
    let doc = relay
        .program_doc(def.name())
        .map_err(|e| e.to_string())?
        .ok_or("missing program")?;
    let program = ProgramScope::from_body(&doc.name, &doc.body).map_err(|e| e.to_string())?;
    if doc.revision != def.revision() || fleet.relay_unavailable {
        return Err("stale program or relay unavailable".into());
    }
    let mut p = Program {
        relay: &mut relay,
        doc,
        program,
    };
    let caller = if replenish || (activate && selected.is_none()) {
        program_registry::caller_address()?
    } else {
        String::new()
    };
    let data = snapshot_for_tick(
        observer && !replenish && !activate,
        || cached_snapshot(Duration::from_secs(60)),
        || snapshot(Duration::from_secs(60)),
    )?;
    let supply = queues(
        &mut p,
        config,
        fleet,
        &data,
        replenish.then_some(caller.as_str()),
        selected,
    );
    let projects = if selected.is_none() {
        starts(&mut p, &data, activate.then_some(caller.as_str()))
    } else {
        Ok(vec![])
    };
    // Report each enabled effect independently, including partial success.
    let mut errors = vec![];
    let queues = supply.unwrap_or_else(|error| {
        errors.push(error);
        Vec::new()
    });
    let starts = projects.unwrap_or_else(|error| {
        errors.push(error);
        Vec::new()
    });
    let complete = errors.is_empty()
        && starts.iter().all(|s| s.get("error").is_none())
        && queues.iter().all(|q| {
            q["lanes"]
                .as_array()
                .is_some_and(|rows| rows.iter().all(|l| l.get("error").is_none()))
        });
    Ok(json!({"queues":queues,"starts":starts,"complete":complete,"errors":errors}))
}

pub(super) fn snapshot_for_tick<T, E>(
    cache_only: bool,
    cached: impl FnOnce() -> Result<T, E>,
    refresh: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    if cache_only { cached() } else { refresh() }
}
