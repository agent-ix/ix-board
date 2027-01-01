// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pure planner of `fleet tick` (FR-038): conditions from evidence, ids and ladder rungs
//! from the open actions of the ledger.

use super::{
    Action, ActionKind, Severity, StandingOrders, Suppressed, Target, TickFacts, TickSettings,
};
use crate::fleet::{ClassKind, DefectKind, FleetReport, LaneRow};
use ix_trace_rs::implements;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// One unresolved action row of the ledger.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenAction {
    /// Ledger id.
    pub id: i64,
    /// Kind.
    pub kind: ActionKind,
    /// The subject stored in the lane column.
    pub subject: String,
    /// Relay time the condition started.
    pub started_at: i64,
    /// Relay time the minder had to execute it by.
    pub due_by: i64,
    /// Rung of the row.
    pub rung: Option<u8>,
    /// Condition action of a rung row.
    pub parent: Option<i64>,
}

/// Capacity state the ledger holds for `add_lane` and `escalate_drain` (FR-041).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Capacity {
    /// Hosts (lower case) with an open capacity run.
    pub open_runs: BTreeSet<String>,
    /// Host to its current recorded sustainable level.
    pub levels: BTreeMap<String, u32>,
    /// Host to the end of its cool-off after a step-down.
    pub cool_off_until: BTreeMap<String, i64>,
    /// Draining lane (lower case) to its host and the relay time of its mark.
    pub draining: BTreeMap<String, (String, i64)>,
}

/// Everything one plan reads.
pub struct PlanInput<'a> {
    /// The `fleet status` report of this tick.
    pub report: &'a FleetReport,
    /// First-seen relay time per report defect, in report order.
    pub first_seen: &'a [Option<i64>],
    /// Tick settings.
    pub settings: &'a TickSettings,
    /// Tick interval in milliseconds.
    pub interval_ms: i64,
    /// Facts from the other sources.
    pub facts: &'a TickFacts,
    /// Capacity state.
    pub capacity: &'a Capacity,
    /// Standing-order file state.
    pub orders: &'a StandingOrders,
    /// Unresolved actions of earlier ticks.
    pub open: &'a [OpenAction],
}

/// A planned action and its condition key.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    /// The action; `id` is 0 until the ledger assigns it.
    pub action: Action,
    /// The condition's key; a rung names its parent's.
    pub key: (ActionKind, String),
    /// The action is not yet in the ledger.
    pub is_new: bool,
    /// The row is recorded but not sent (a rung 2 with no lead).
    pub record_only: bool,
}

/// The plan of one tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Actions in emission order; rung rows follow their condition's order by severity.
    pub actions: Vec<Planned>,
    /// Open actions whose condition cleared in this tick, with the condition's current state.
    pub resolved: Vec<OpenAction>,
    /// Suppressions.
    pub suppressed: Vec<Suppressed>,
}

struct Cond {
    kind: ActionKind,
    subject: String,
    lane: Option<String>,
    target: Target,
    reason: String,
    severity: Severity,
    evidence: Vec<String>,
    detail: Value,
}

fn severity_of(kind: ActionKind) -> Severity {
    match kind {
        ActionKind::EscalateBlock
        | ActionKind::EscalateStuck
        | ActionKind::EscalateStalePr
        | ActionKind::EscalateDrain => Severity::High,
        ActionKind::FixSource
        | ActionKind::InvestigateLane
        | ActionKind::RouteDeadLane
        | ActionKind::RouteIdleLane
        | ActionKind::NeedReadyTickets => Severity::Medium,
        _ => Severity::Low,
    }
}

struct Ctx<'a> {
    input: &'a PlanInput<'a>,
    conds: Vec<Cond>,
    off_roster: Vec<Suppressed>,
}

impl Ctx<'_> {
    fn lead_target(&self, lane: &str) -> (Target, String) {
        match self.input.settings.leads.get(&lane.to_lowercase()) {
            Some(lead) => (
                Target {
                    role: "lead",
                    addr: Some(lead.clone()),
                },
                String::new(),
            ),
            None => (
                Target {
                    role: "orchestrator",
                    addr: self.input.settings.orchestrator.clone(),
                },
                "lead_unresolved".to_owned(),
            ),
        }
    }

    fn lane_cond(&mut self, kind: ActionKind, row: &LaneRow, reason: &str, detail: Value) {
        let (target, reason) =
            if matches!(kind, ActionKind::EscalateBlock | ActionKind::EscalateStuck) {
                let (target, unresolved) = self.lead_target(&row.lane);
                let reason = if unresolved.is_empty() {
                    reason.to_owned()
                } else {
                    unresolved
                };
                (target, reason)
            } else if matches!(kind, ActionKind::RouteDeadLane | ActionKind::RouteIdleLane) {
                (
                    Target {
                        role: "orchestrator",
                        addr: self.input.settings.orchestrator.clone(),
                    },
                    reason.to_owned(),
                )
            } else {
                (
                    Target {
                        role: "lane",
                        addr: Some(row.lane.clone()),
                    },
                    reason.to_owned(),
                )
            };
        self.push(Cond {
            kind,
            subject: row.lane.clone(),
            lane: Some(row.lane.clone()),
            target,
            reason,
            severity: severity_of(kind),
            evidence: row.evidence.iter().map(|e| e.item.clone()).collect(),
            detail,
        });
    }

    /// The one gate every condition passes: a condition naming a lane outside the selected
    /// program's roster is recorded as suppressed and never becomes an action.
    #[implements("FR-038-AC-35")]
    fn push(&mut self, cond: Cond) {
        let off_roster = cond.lane.as_deref().is_some_and(|lane| {
            self.input
                .settings
                .roster
                .as_ref()
                .is_some_and(|roster| !roster.contains(&lane.to_lowercase()))
        });
        if off_roster {
            self.off_roster.push(Suppressed {
                kind: cond.kind,
                subject: cond.subject,
                reason: "off_roster".to_owned(),
            });
            return;
        }
        self.conds.push(cond);
    }

    fn blocked(&mut self, row: &LaneRow) {
        let class = row.reason.as_deref().unwrap_or("");
        let answerable = class == "dialog";
        let detail = |extra: Value| {
            let mut detail = json!({"class": class});
            if let (Some(base), Some(add)) = (detail.as_object_mut(), extra.as_object()) {
                base.extend(add.clone());
            }
            detail
        };
        if answerable {
            match self.input.orders {
                StandingOrders::Present => {
                    return self.lane_cond(
                        ActionKind::AnswerDialog,
                        row,
                        "standing_order",
                        detail(json!({"standing_order": null, "order_match": "swm_226_pending"})),
                    );
                }
                StandingOrders::Missing => {
                    return self.lane_cond(
                        ActionKind::EscalateBlock,
                        row,
                        "standing_orders_missing",
                        detail(json!({})),
                    );
                }
                StandingOrders::Unreadable(why) => {
                    return self.lane_cond(
                        ActionKind::EscalateBlock,
                        row,
                        "standing_orders_unreadable",
                        detail(json!({"error": why})),
                    );
                }
            }
        }
        let reason = match class {
            "dialog" => "no_standing_order",
            other => other,
        };
        self.lane_cond(ActionKind::EscalateBlock, row, reason, detail(json!({})));
    }

    #[implements("FR-038-AC-10", "FR-038-AC-25")]
    fn undetermined(&mut self) {
        let report = self.input.report;
        let mut lanes: BTreeMap<String, (Option<&LaneRow>, Vec<String>)> = BTreeMap::new();
        for row in report
            .rows
            .iter()
            .filter(|row| row.class == ClassKind::Unknown)
        {
            let mut evidence = row
                .contradictions
                .iter()
                .map(|item| {
                    format!(
                        "source={} rule=contradiction evidence={}",
                        item.source, item.item
                    )
                })
                .collect::<Vec<_>>();
            for (index, defect) in report.defects.iter().enumerate().filter(|(_, defect)| {
                defect
                    .lane
                    .as_deref()
                    .is_some_and(|lane| lane.eq_ignore_ascii_case(&row.lane))
            }) {
                let first_seen = self
                    .input
                    .first_seen
                    .get(index)
                    .copied()
                    .flatten()
                    .or(defect.first_seen_ms)
                    .unwrap_or(defect.observed_ms);
                evidence.push(format!(
                    "source={} rule={:?} age_ms={} evidence={}",
                    defect.source,
                    defect.kind,
                    report.run_ms.saturating_sub(first_seen),
                    defect.reason
                ));
            }
            lanes.insert(row.lane.clone(), (Some(row), evidence));
        }
        for (index, defect) in report.defects.iter().enumerate() {
            if !defect.kind.is_lane_evidence() || defect.repaired_by_orchestrator() {
                continue;
            }
            let Some(lane) = defect.lane.as_ref() else {
                continue;
            };
            let row = report
                .rows
                .iter()
                .find(|row| row.lane.eq_ignore_ascii_case(lane));
            if row.is_some_and(|row| row.class == ClassKind::Unreachable) {
                continue;
            }
            let entry = lanes.entry(lane.clone()).or_default();
            if entry.0.is_none() {
                entry.0 = row;
            }
            let first_seen = self
                .input
                .first_seen
                .get(index)
                .copied()
                .flatten()
                .or(defect.first_seen_ms)
                .unwrap_or(defect.observed_ms);
            entry.1.push(format!(
                "source={} rule={:?} age_ms={} evidence={}",
                defect.source,
                defect.kind,
                report.run_ms.saturating_sub(first_seen),
                defect.reason
            ));
        }
        for (lane, (row, mut evidence)) in lanes {
            evidence.sort();
            evidence.dedup();
            if evidence.is_empty() {
                evidence.push(format!(
                    "rule={} evidence=primary lane evidence unavailable",
                    row.and_then(|row| row.reason.as_deref())
                        .unwrap_or("unknown")
                ));
            }
            let blocked = row.is_some_and(|row| row.class == ClassKind::Blocked);
            let (target, reason) = if blocked {
                let (target, unresolved) = self.lead_target(&lane);
                let reason = if unresolved.is_empty() {
                    "lane_blocked_route_to_lead".to_owned()
                } else {
                    unresolved
                };
                (target, reason)
            } else {
                (
                    Target {
                        role: "lane",
                        addr: Some(lane.clone()),
                    },
                    "unknown_lane_state".to_owned(),
                )
            };
            self.push(Cond {
                kind: ActionKind::InvestigateLane,
                subject: lane.clone(),
                lane: Some(lane),
                target,
                reason,
                severity: severity_of(ActionKind::InvestigateLane),
                evidence: evidence.clone(),
                detail: json!({
                    "class": row.map(|row| row.class),
                    "reason": row.and_then(|row| row.reason.as_deref()),
                    "evidence": evidence,
                }),
            });
        }
    }

    #[implements("FR-038-AC-9")]
    fn fix_source(&mut self) {
        let input = self.input;
        for (defect, seen) in input.report.defects.iter().zip(input.first_seen) {
            let lane_scoped = defect.lane.is_some()
                && defect.kind.is_lane_evidence()
                && !defect.repaired_by_orchestrator();
            if matches!(
                defect.kind,
                DefectKind::StaleRegistration
                    | DefectKind::UnknownLane
                    | DefectKind::Contradiction
                    | DefectKind::NoEvents
            ) || lane_scoped
            {
                continue;
            }
            let Some(seen) = seen else { continue };
            let subject = format!(
                "defect:{:?}/{}/{}/{}",
                defect.kind,
                defect.source,
                defect.host.as_deref().unwrap_or("-"),
                defect.lane.as_deref().unwrap_or("-")
            );
            self.push(Cond {
                kind: ActionKind::FixSource,
                subject,
                lane: None,
                target: Target {
                    role: "orchestrator",
                    addr: input.settings.orchestrator.clone(),
                },
                reason: "source_defect".to_owned(),
                severity: severity_of(ActionKind::FixSource),
                evidence: vec![defect.reason.clone()],
                detail: json!({
                    "defect": format!("{:?}", defect.kind),
                    "source": defect.source,
                    "host": defect.host,
                    "lane": defect.lane,
                    "first_seen_ms": seen,
                }),
            });
        }
    }

    fn stale_prs(&mut self) {
        let input = self.input;
        let Some(prs) = &input.facts.prs else { return };
        let limit = millis(input.settings.stale_pr_after);
        let mut by_lane: BTreeMap<&str, Vec<&super::LanePr>> = BTreeMap::new();
        for pr in prs {
            if input.report.run_ms.saturating_sub(pr.last_activity_ms) > limit {
                by_lane.entry(pr.lane.as_str()).or_default().push(pr);
            }
        }
        for (lane, mut stale) in by_lane {
            stale.sort_by(|a, b| a.pr.cmp(&b.pr));
            let (target, unresolved) = self.lead_target(lane);
            let reason = if unresolved.is_empty() {
                "stale_pr".to_owned()
            } else {
                unresolved
            };
            self.push(Cond {
                kind: ActionKind::EscalateStalePr,
                subject: lane.to_owned(),
                lane: Some(lane.to_owned()),
                target,
                reason,
                severity: severity_of(ActionKind::EscalateStalePr),
                evidence: stale.iter().map(|p| p.pr.clone()).collect(),
                detail: json!({
                    "pull_requests": stale.iter().map(|p| json!({
                        "pr": p.pr, "last_activity_ms": p.last_activity_ms})).collect::<Vec<_>>(),
                }),
            });
        }
    }

    fn drains(&mut self) {
        let input = self.input;
        let cap = millis(input.settings.drain_cap);
        for (lane, (host, since)) in &input.capacity.draining {
            if input.report.run_ms.saturating_sub(*since) <= cap {
                continue;
            }
            let subject = input
                .report
                .rows
                .iter()
                .find(|r| r.lane.eq_ignore_ascii_case(lane))
                .map_or_else(|| lane.clone(), |r| r.lane.clone());
            let (target, unresolved) = self.lead_target(&subject);
            let reason = if unresolved.is_empty() {
                "drain_over_cap".to_owned()
            } else {
                unresolved
            };
            self.push(Cond {
                kind: ActionKind::EscalateDrain,
                subject: subject.clone(),
                lane: Some(subject),
                target,
                reason,
                severity: severity_of(ActionKind::EscalateDrain),
                evidence: vec![format!("draining_mark at {since}")],
                detail: json!({"host": host, "draining_since_ms": since}),
            });
        }
    }

    fn add_lanes(&mut self, suppressed: &mut Vec<Suppressed>) {
        let input = self.input;
        let (Some(busy), Some(ready)) = (&input.facts.host_busy, &input.facts.ready) else {
            return;
        };
        for host in &input.report.hosts {
            let key = host.host.to_lowercase();
            let host_unreachable = input.report.defects.iter().any(|d| {
                d.kind == DefectKind::StaleHostRegistry
                    && d.host
                        .as_deref()
                        .is_some_and(|h| h.eq_ignore_ascii_case(&key))
            });
            let (Some(ratio), Some(capacity)) =
                (busy.get(&key), input.settings.lane_capacity.get(&key))
            else {
                continue;
            };
            let target = input
                .settings
                .busy_targets
                .get(&key)
                .copied()
                .unwrap_or(input.settings.default_busy_target);
            let lanes = input
                .report
                .rows
                .iter()
                .filter(|r| r.host.eq_ignore_ascii_case(&key))
                .filter(|r| !input.capacity.draining.contains_key(&r.lane.to_lowercase()))
                .count();
            let lanes = u32::try_from(lanes).unwrap_or(u32::MAX);
            if host_unreachable || *ratio >= target || ready.unassigned == 0 || lanes >= *capacity {
                continue;
            }
            let reason = if input.capacity.open_runs.contains(&key) {
                Some("discovery_active")
            } else if !input.capacity.levels.contains_key(&key) {
                Some("no_recorded_level")
            } else if input
                .capacity
                .levels
                .get(&key)
                .is_some_and(|level| lanes >= *level)
            {
                Some("at_recorded_level")
            } else if input
                .capacity
                .cool_off_until
                .get(&key)
                .is_some_and(|until| *until > input.report.run_ms)
            {
                Some("cool_off")
            } else {
                None
            };
            if let Some(reason) = reason {
                suppressed.push(Suppressed {
                    kind: ActionKind::AddLane,
                    subject: host.host.clone(),
                    reason: reason.to_owned(),
                });
                continue;
            }
            self.push(Cond {
                kind: ActionKind::AddLane,
                subject: host.host.clone(),
                lane: None,
                target: Target {
                    role: "host",
                    addr: Some(host.host.clone()),
                },
                reason: "busy_below_target".to_owned(),
                severity: severity_of(ActionKind::AddLane),
                evidence: vec![format!("busy_ratio={ratio} target={target}")],
                detail: json!({
                    "busy_ratio": ratio, "target": target, "lanes": lanes,
                    "lane_capacity": capacity, "ready_unassigned": ready.unassigned,
                }),
            });
        }
    }

    #[implements("FR-038-AC-24")]
    #[implements("FR-041-AC-24")]
    fn ready_buffer(&mut self) {
        let Some(projects) = &self.input.facts.need_ready_tickets else {
            return;
        };
        for project in projects.iter().filter(|project| project.need > 0) {
            self.push(Cond {
                kind: ActionKind::NeedReadyTickets,
                subject: project.project.clone(),
                lane: None,
                target: Target {
                    role: "planner",
                    addr: Some(project.planner.clone()),
                },
                reason: "ready_buffer_deficit".to_owned(),
                severity: severity_of(ActionKind::NeedReadyTickets),
                evidence: vec!["ix_fleet_ready_buffer_deficit".to_owned()],
                detail: json!({
                    "project": project.project,
                    "need": project.need,
                    "ready": project.ready,
                    "lanes": project.lanes,
                }),
            });
        }
    }
}

fn millis(d: std::time::Duration) -> i64 {
    i64::try_from(d.as_millis()).unwrap_or(i64::MAX)
}

/// Plans one tick.
#[implements("FR-038-AC-24", "FR-038-AC-10", "FR-034-AC-45", "FR-038-AC-26")]
#[implements("FR-041-AC-24")]
#[implements("FR-038-AC-20", "FR-059-AC-5", "FR-038-AC-35")]
pub fn plan(input: &PlanInput<'_>) -> Plan {
    let mut ctx = Ctx {
        input,
        conds: Vec::new(),
        off_roster: Vec::new(),
    };
    let mut out = Plan::default();
    for row in &input.report.rows {
        match row.class {
            ClassKind::Idle => {
                if !input.settings.legacy_idle_dispatch() {
                    continue;
                }
                let investigation_pending = input
                    .report
                    .defects
                    .iter()
                    .any(|defect| defect.is_lane_evidence_for(&row.lane));
                if investigation_pending {
                    continue;
                }
                let key = row.lane.to_lowercase();
                match input.facts.next_assigned(&key) {
                    Some((position, ticket)) if row.activity.as_ref().is_none_or(|a| a.signals.next_duty().is_some_and(|(selected, _)| selected.eq_ignore_ascii_case(ticket))) => ctx.lane_cond(
                        ActionKind::PushNextTicket,
                        row,
                        "idle_with_assignment",
                        json!({"ticket": ticket, "duty": row.activity.as_ref().and_then(|a| a.signals.continuation.as_ref()), "assignment_list": {
                            "source": "ix-relay FR-072", "position": position}}),
                    ),
                    None if input.facts.remaining_count(&key) == Some(0) && row.activity.as_ref().is_none_or(|a| a.signals.can_staff()) => ctx.lane_cond(
                        ActionKind::RouteIdleLane,
                        row,
                        "idle_assignment_list_empty",
                        json!({"class": "IDLE"}),
                    ),
                    _ => {}
                }
            }
            ClassKind::Blocked => ctx.blocked(row),
            ClassKind::Dead => ctx.lane_cond(
                ActionKind::RouteDeadLane,
                row,
                "lane_dead",
                json!({"class": "DEAD"}),
            ),
            ClassKind::Stuck | ClassKind::Loop => {
                let reason = if row.class == ClassKind::Stuck {
                    "stuck"
                } else {
                    "loop"
                };
                ctx.lane_cond(ActionKind::EscalateStuck, row, reason, json!({}));
            }
            _ => {}
        }
    }
    ctx.undetermined();
    ctx.fix_source();
    ctx.stale_prs();
    ctx.drains();
    ctx.add_lanes(&mut out.suppressed);
    ctx.ready_buffer();
    let conds = std::mem::take(&mut ctx.conds);
    out.suppressed.append(&mut ctx.off_roster);
    let now = input.report.run_ms;
    let interval = input.interval_ms;
    let open_by_key: BTreeMap<(ActionKind, &str), &OpenAction> = input
        .open
        .iter()
        .filter(|o| o.kind != ActionKind::LadderRung)
        .map(|o| ((o.kind, o.subject.as_str()), o))
        .collect();
    let mut live: BTreeSet<(ActionKind, String)> = BTreeSet::new();
    let mut rungs = Vec::new();
    for cond in conds {
        let key = (cond.kind, cond.subject.clone());
        let existing = open_by_key
            .get(&(cond.kind, cond.subject.as_str()))
            .copied();
        let (id, started, due_by) =
            existing.map_or((0, now, now + interval), |o| (o.id, o.started_at, o.due_by));
        live.insert(key.clone());
        let ladder = cond.kind.has_ladder();
        let lead_target = cond
            .lane
            .as_deref()
            .map(|lane| input.settings.leads.get(&lane.to_lowercase()));
        let planned = Planned {
            action: Action {
                intervention: None,
                id,
                kind: cond.kind,
                subject: cond.subject.clone(),
                target: cond.target,
                reason: cond.reason,
                severity: cond.severity,
                due_by,
                condition_started_at: started,
                rung: ladder.then_some(0),
                parent_action_id: None,
                evidence: cond.evidence,
                detail: cond.detail,
            },
            key: key.clone(),
            is_new: existing.is_none(),
            record_only: false,
        };
        out.actions.push(planned);
        let Some(lane) = cond.lane.filter(|_| ladder && existing.is_some()) else {
            continue;
        };
        let age = now - started;
        let sent: BTreeSet<u8> = input
            .open
            .iter()
            .filter(|o| o.parent == Some(id))
            .filter_map(|o| o.rung)
            .collect();
        let lead = lead_target.flatten();
        for rung in 1u8..=3 {
            let lead_missing = lead.is_none();
            let due = age >= i64::from(rung) * interval
                || (rung == 3 && lead_missing && age >= 2 * interval);
            if !due || sent.contains(&rung) {
                continue;
            }
            let (role, addr, reason, record_only) = match rung {
                // Rung 1 is the minder's own action: recorded, sent to no one. No rung sends
                // to the worker lane.
                1 => ("minder", input.settings.minder.clone(), "minder", true),
                2 => match lead {
                    Some(lead) => ("lead", Some(lead.clone()), "lead", false),
                    None => ("lead", None, "lead_unresolved", true),
                },
                _ if lead_missing => (
                    "orchestrator",
                    input.settings.orchestrator.clone(),
                    "lead_unresolved_fallthrough",
                    false,
                ),
                _ => (
                    "orchestrator",
                    input.settings.orchestrator.clone(),
                    "orchestrator",
                    false,
                ),
            };
            if record_only && rung == 2 {
                out.suppressed.push(Suppressed {
                    kind: ActionKind::LadderRung,
                    subject: lane.clone(),
                    reason: reason.to_owned(),
                });
            }
            rungs.push(Planned {
                action: Action {
                    intervention: None,
                    id: 0,
                    kind: ActionKind::LadderRung,
                    subject: lane.clone(),
                    target: Target { role, addr },
                    reason: reason.to_owned(),
                    severity: if rung == 3 {
                        Severity::High
                    } else {
                        Severity::Medium
                    },
                    due_by: now + interval,
                    condition_started_at: started,
                    rung: Some(rung),
                    parent_action_id: Some(id),
                    evidence: vec![format!("{} persists since {started}", key.0.name())],
                    detail: json!({"parent_kind": key.0.name()}),
                },
                key: key.clone(),
                is_new: true,
                record_only,
            });
        }
    }
    out.actions.extend(rungs);
    for open in input.open {
        let cleared = if open.kind == ActionKind::LadderRung {
            open.parent.is_some_and(|p| {
                !input
                    .open
                    .iter()
                    .any(|o| o.id == p && live.contains(&(o.kind, o.subject.clone())))
            })
        } else {
            !live.contains(&(open.kind, open.subject.clone()))
        };
        let source_unavailable = match open.kind {
            ActionKind::NeedReadyTickets => {
                input.facts.need_ready_tickets.is_none()
                    || input.facts.need_ready_tickets_complete == Some(false)
            }
            ActionKind::EscalateStalePr => {
                input.facts.prs.is_none()
                    || input.facts.pr_unavailable.iter().any(|unavailable| {
                        match unavailable.lane.as_deref() {
                            Some(lane) => lane.eq_ignore_ascii_case(&open.subject),
                            None => matches!(
                                unavailable.source_basis.as_str(),
                                "relay_assignment_lists"
                                    | "fleet_ledger_assignment_history"
                                    | "agent_msg_work_events"
                                    | "relay_assignment_lists+fleet_ledger_assignment_history+agent_msg_work_events"
                            ),
                        }
                    })
            }
            _ => false,
        };
        if cleared && !source_unavailable {
            out.resolved.push(open.clone());
        }
    }
    out.actions.sort_by(|a, b| {
        let key = |p: &Planned| {
            (
                p.action.severity,
                p.action.subject.to_lowercase(),
                p.action.kind,
                p.action.rung,
            )
        };
        key(a).cmp(&key(b))
    });
    out.suppressed
        .sort_by(|a, b| (&a.subject, &a.reason).cmp(&(&b.subject, &b.reason)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::classify::Evidence;
    use crate::fleet::report::Defect;
    use crate::fleet::tick::{LanePrUnavailable, NeedReadyTickets};
    use crate::fleet::{FleetReport, HostSummary};
    use ix_trace_rs::trace;

    #[trace("FR-038-AC-10", "FR-1692-AC-3")]
    #[test]
    fn unknown_and_lane_defect_rows_get_investigation_without_idle_actions() {
        let unknown_lane = "host-a:team:unknown";
        let idle_with_defect = "host-a:team:quiet";
        let row = |lane: &str, class: ClassKind, reason: &str| LaneRow {
            activity: None,
            lane: lane.to_owned(),
            session_id: None,
            state_evidence: None,
            host: "host-a".to_owned(),
            class,
            reason: Some(reason.to_owned()),
            contradictions: if class == ClassKind::Unknown {
                vec![Evidence {
                    item: "turn says closed; owned build running".to_owned(),
                    ts_ms: Some(900),
                    source: "owned_build".to_owned(),
                }]
            } else {
                Vec::new()
            },
            state_age_secs: Some(10),
            last_event_ms: Some(900),
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: None,
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: 3,
        };
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: false,
            run_ms: 1_000,
            rows: vec![
                row(unknown_lane, ClassKind::Unknown, "contradiction"),
                row(
                    idle_with_defect,
                    ClassKind::Idle,
                    "turn_closed_no_running_tasks",
                ),
            ],
            hosts: vec![HostSummary {
                host: "host-a".to_owned(),
                lanes: 2,
                working: 0,
                not_working: 2,
                evidence_complete: true,
            }],
            defects: vec![Defect::for_lane(
                DefectKind::NoEvents,
                "relay.activity",
                "host-a",
                idle_with_defect,
                "hook silence exceeded threshold",
                900,
            )],
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let mut assignments = BTreeMap::new();
        assignments.insert(unknown_lane.to_lowercase(), vec!["SWM-1".to_owned()]);
        assignments.insert(idle_with_defect.to_lowercase(), vec!["SWM-2".to_owned()]);
        let settings = TickSettings::default();
        let facts = TickFacts {
            assignments: Some(assignments),
            ..TickFacts::default()
        };
        let capacity = Capacity::default();
        let orders = StandingOrders::Missing;
        let output = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 60_000,
            facts: &facts,
            capacity: &capacity,
            orders: &orders,
            open: &[],
        });

        let investigations = output
            .actions
            .iter()
            .filter(|planned| planned.action.kind == ActionKind::InvestigateLane)
            .collect::<Vec<_>>();
        assert_eq!(investigations.len(), 2);
        assert!(investigations.iter().any(|planned| {
            planned.action.subject == unknown_lane
                && planned
                    .action
                    .evidence
                    .iter()
                    .any(|evidence| evidence.contains("contradiction"))
        }));
        assert!(investigations.iter().any(|planned| {
            planned.action.subject == idle_with_defect
                && planned
                    .action
                    .evidence
                    .iter()
                    .any(|evidence| evidence.contains("NoEvents"))
        }));
        assert!(output.actions.iter().all(|planned| {
            !matches!(
                planned.action.kind,
                ActionKind::PushNextTicket | ActionKind::RouteIdleLane
            )
        }));
        let mut report = report;
        report.defects.clear();
        report.rows.retain(|row| row.class == ClassKind::Idle);
        let inputs = PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 60_000,
            facts: &facts,
            capacity: &capacity,
            orders: &orders,
            open: &[],
        };
        assert!(
            plan(&inputs)
                .actions
                .iter()
                .any(|planned| planned.action.kind == ActionKind::PushNextTicket)
        );
        let governed = TickSettings {
            governed_program: Some("factory".into()),
            ..TickSettings::default()
        };
        let governed = plan(&PlanInput {
            settings: &governed,
            ..inputs
        });
        assert!(governed.actions.iter().all(|planned| !matches!(
            planned.action.kind,
            ActionKind::PushNextTicket | ActionKind::RouteIdleLane
        )));
    }

    #[test]
    #[trace("FR-038-AC-35")]
    fn an_off_roster_condition_is_suppressed_and_never_an_action() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: true,
            run_ms: 20_000_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings {
            roster: Some(BTreeSet::from(["host-a:prog:lane-1".to_owned()])),
            ..TickSettings::default()
        };
        let capacity = Capacity {
            draining: BTreeMap::from([
                ("host-a:prog:lane-1".to_owned(), ("host-a".to_owned(), 0)),
                ("host-a:prog:retired".to_owned(), ("host-a".to_owned(), 0)),
            ]),
            ..Capacity::default()
        };
        let output = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 60_000,
            facts: &TickFacts::default(),
            capacity: &capacity,
            orders: &StandingOrders::Missing,
            open: &[],
        });
        let drains = output
            .actions
            .iter()
            .filter(|planned| planned.action.kind == ActionKind::EscalateDrain)
            .map(|planned| planned.action.subject.as_str())
            .collect::<Vec<_>>();
        assert_eq!(drains, ["host-a:prog:lane-1"]);
        assert!(output.suppressed.iter().any(|suppressed| {
            suppressed.kind == ActionKind::EscalateDrain
                && suppressed.subject == "host-a:prog:retired"
                && suppressed.reason == "off_roster"
        }));

        let unscoped = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &TickSettings::default(),
            interval_ms: 60_000,
            facts: &TickFacts::default(),
            capacity: &capacity,
            orders: &StandingOrders::Missing,
            open: &[],
        });
        assert_eq!(
            unscoped
                .actions
                .iter()
                .filter(|planned| planned.action.kind == ActionKind::EscalateDrain)
                .count(),
            2,
            "without a program every lane is on the roster"
        );
    }

    #[test]
    #[trace("FR-041-AC-24")]
    fn unattributed_pr_does_not_keep_a_lane_stale_pr_action_open() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: true,
            run_ms: 2_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings::default();
        let facts = TickFacts {
            prs: Some(Vec::new()),
            pr_unavailable: vec![LanePrUnavailable {
                lane: None,
                ticket: Some("QSL-1".to_owned()),
                pr: None,
                source_basis: "linear.pull_request_attachment".to_owned(),
                reason: "repository scan scope unavailable".to_owned(),
            }],
            ..TickFacts::default()
        };
        let open = [OpenAction {
            id: 1,
            kind: ActionKind::EscalateStalePr,
            subject: "host-a:ws:lane".to_owned(),
            started_at: 1_000,
            due_by: 2_000,
            rung: None,
            parent: None,
        }];
        let result = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &open,
        });
        assert_eq!(result.resolved, open);

        let source_wide_failure = TickFacts {
            prs: Some(Vec::new()),
            pr_unavailable: vec![LanePrUnavailable {
                lane: None,
                ticket: None,
                pr: None,
                source_basis: "agent_msg_work_events".to_owned(),
                reason: "work event source unavailable".to_owned(),
            }],
            ..TickFacts::default()
        };
        let unresolved = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &source_wide_failure,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &open,
        });
        assert!(unresolved.resolved.is_empty());

        let mapped_unavailable = TickFacts {
            prs: Some(vec![super::super::LanePr {
                lane: "host-a:ws:lane".to_owned(),
                pr: "https://example.invalid/pr/1".to_owned(),
                last_activity_ms: 0,
            }]),
            pr_unavailable: vec![LanePrUnavailable {
                lane: Some("host-a:ws:lane".to_owned()),
                ticket: Some("QSL-1".to_owned()),
                pr: Some("https://example.invalid/pr/1".to_owned()),
                source_basis: "github_repository_title_branch_scan".to_owned(),
                reason: "repository scan scope unavailable".to_owned(),
            }],
            ..TickFacts::default()
        };
        let still_open = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &mapped_unavailable,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &open,
        });
        assert!(still_open.resolved.is_empty());
    }

    #[trace("FR-038-AC-24")]
    #[test]
    fn positive_ready_buffer_deficit_routes_to_its_project_planner() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: true,
            run_ms: 1_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings::default();
        let facts = TickFacts {
            need_ready_tickets: Some(vec![NeedReadyTickets {
                project: "QSL".to_owned(),
                planner: "host-a:factory:minder".to_owned(),
                need: 3,
                ready: 1,
                lanes: 2,
            }]),
            ..TickFacts::default()
        };
        let plan = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity {
                open_runs: BTreeSet::new(),
                levels: BTreeMap::new(),
                cool_off_until: BTreeMap::new(),
                draining: BTreeMap::new(),
            },
            orders: &StandingOrders::Missing,
            open: &[],
        });
        let action = plan
            .actions
            .iter()
            .find(|planned| planned.action.kind == ActionKind::NeedReadyTickets)
            .expect("positive deficit emits a planner action");
        assert_eq!(action.action.subject, "QSL");
        assert_eq!(
            action.action.target.addr.as_deref(),
            Some("host-a:factory:minder")
        );
        assert_eq!(action.action.detail["need"], 3);
    }

    #[trace("FR-041-AC-24")]
    #[test]
    fn unavailable_saturation_or_pr_source_does_not_resolve_open_conditions() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: false,
            run_ms: 2_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings::default();
        let facts = TickFacts::default();
        let capacity = Capacity::default();
        let orders = StandingOrders::Missing;
        for kind in [ActionKind::NeedReadyTickets, ActionKind::EscalateStalePr] {
            let open = [OpenAction {
                id: 9,
                kind,
                subject: "QSL".to_owned(),
                started_at: 1_000,
                due_by: 2_000,
                rung: None,
                parent: None,
            }];
            let plan = plan(&PlanInput {
                report: &report,
                first_seen: &[],
                settings: &settings,
                interval_ms: 300_000,
                facts: &facts,
                capacity: &capacity,
                orders: &orders,
                open: &open,
            });
            assert!(plan.resolved.is_empty(), "{kind:?} source is unavailable");
        }
    }

    #[trace("FR-041-AC-24")]
    #[test]
    fn partial_saturation_emits_known_need_and_preserves_other_project_condition() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: false,
            run_ms: 2_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings::default();
        let facts = TickFacts {
            need_ready_tickets: Some(vec![NeedReadyTickets {
                project: "QSL".to_owned(),
                planner: "host-a:factory:minder".to_owned(),
                need: 2,
                ready: 1,
                lanes: 1,
            }]),
            need_ready_tickets_complete: Some(false),
            ..TickFacts::default()
        };
        let open = [OpenAction {
            id: 9,
            kind: ActionKind::NeedReadyTickets,
            subject: "Other project".to_owned(),
            started_at: 1_000,
            due_by: 2_000,
            rung: None,
            parent: None,
        }];
        let result = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &open,
        });
        assert!(result.actions.iter().any(|action| {
            action.action.kind == ActionKind::NeedReadyTickets && action.action.subject == "QSL"
        }));
        assert!(result.resolved.is_empty());
    }

    #[trace("FR-038-AC-34")]
    #[test]
    fn a_complete_empty_need_read_emits_nothing_and_resolves_open_requests() {
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 1,
            evidence_complete: true,
            run_ms: 2_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings::default();
        let facts = TickFacts {
            need_ready_tickets: Some(Vec::new()),
            need_ready_tickets_complete: Some(true),
            ..TickFacts::default()
        };
        let open = [OpenAction {
            id: 9,
            kind: ActionKind::NeedReadyTickets,
            subject: "PROG".to_owned(),
            started_at: 1_000,
            due_by: 2_000,
            rung: None,
            parent: None,
        }];
        let result = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &settings,
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &open,
        });
        assert!(
            result
                .actions
                .iter()
                .all(|action| action.action.kind != ActionKind::NeedReadyTickets)
        );
        assert_eq!(result.resolved.len(), 1);
    }

    /// Only the orchestrator can rewrite a corrupt scope record, so it is told at once.
    #[trace("FR-034-AC-54", "FR-038-AC-9")]
    #[test]
    fn a_corrupt_lane_scope_is_routed_to_the_orchestrator_not_the_lane() {
        let lane = "host-a:team:quiet";
        let report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: false,
            run_ms: 1_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: vec![Defect::for_lane(
                DefectKind::UnreadableSource,
                "relay.lane_scope",
                "host-a",
                lane,
                "record did not decode",
                1_000,
            )],
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let settings = TickSettings {
            orchestrator: Some("host-a:team:orchestrator".to_owned()),
            ..TickSettings::default()
        };
        let actions = plan(&PlanInput {
            report: &report,
            first_seen: &[Some(1_000)],
            settings: &settings,
            interval_ms: 300_000,
            facts: &TickFacts::default(),
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &[],
        })
        .actions;
        let routed: Vec<_> = actions
            .iter()
            .map(|a| (a.action.kind, a.action.target.role))
            .collect();
        assert_eq!(routed, [(ActionKind::FixSource, "orchestrator")]);
    }
}
