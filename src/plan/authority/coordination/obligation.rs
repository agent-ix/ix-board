// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M11 consumes per-case selections. Assignment order is used only after
//! the individual case owner has resolved each candidate.
use ix_trace_rs::implements;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Label {
    Paused,
    Continue,
    Unknown,
    Unassigned,
    InFlight,
    Blocked,
    Available,
    Complete,
}
impl Label {
    #[implements("FR-1571-AC-4")]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Paused => "PAUSED",
            Self::Continue => "CONTINUE",
            Self::Unknown => "UNKNOWN",
            Self::Unassigned => "UNASSIGNED",
            Self::InFlight => "IN_FLIGHT",
            Self::Blocked => "BLOCKED",
            Self::Available => "AVAILABLE",
            Self::Complete => "COMPLETE",
        }
    }
}

#[derive(Default)]
pub(crate) struct Role {
    pub(crate) paused: bool,
    pub(crate) pause_exempt: bool,
    pub(crate) shared_gap: bool,
    pub(crate) due: bool,
    pub(crate) local_gap: bool,
    pub(crate) empty_idle: bool,
    pub(crate) executing: bool,
    pub(crate) all_blocked: bool,
    pub(crate) subscribed_capacity: bool,
    pub(crate) discharged: bool,
}

impl Role {
    #[implements("FR-1571-AC-1", "FR-1571-AC-2", "FR-1571-AC-3")]
    pub(crate) fn select(&self) -> Label {
        if self.paused && !(self.pause_exempt && self.due && !self.shared_gap) {
            Label::Paused
        } else if self.shared_gap {
            Label::Unknown
        } else if self.due {
            Label::Continue
        } else if self.local_gap {
            Label::Unknown
        } else if self.empty_idle {
            Label::Unassigned
        } else if self.executing {
            Label::InFlight
        } else if self.all_blocked {
            Label::Blocked
        } else if self.subscribed_capacity {
            Label::Available
        } else if self.discharged {
            Label::Complete
        } else {
            Label::Unknown
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-1571-AC-1", "FR-1571-AC-2", "FR-1571-AC-3")]
    fn unknown_scope_blocks_only_the_actions_that_depend_on_it() {
        use Label::*;
        let mut role = Role {
            paused: true,
            due: true,
            local_gap: true,
            ..Role::default()
        };
        assert_eq!(role.select(), Paused);
        role.pause_exempt = true;
        assert_eq!(role.select(), Continue);
        role.shared_gap = true;
        assert_eq!(role.select(), Paused);
        role.paused = false;
        assert_eq!(role.select(), Unknown);
        role.shared_gap = false;
        assert_eq!(role.select(), Continue);
        role.due = false;
        assert_eq!(role.select(), Unknown);
        for (role, label) in [
            (Role::default(), Unknown),
            (
                Role {
                    empty_idle: true,
                    ..Role::default()
                },
                Unassigned,
            ),
            (
                Role {
                    executing: true,
                    ..Role::default()
                },
                InFlight,
            ),
            (
                Role {
                    all_blocked: true,
                    ..Role::default()
                },
                Blocked,
            ),
            (
                Role {
                    subscribed_capacity: true,
                    ..Role::default()
                },
                Available,
            ),
            (
                Role {
                    discharged: true,
                    ..Role::default()
                },
                Complete,
            ),
        ] {
            assert_eq!(role.select(), label);
            assert_eq!(
                Role {
                    local_gap: true,
                    ..role
                }
                .select(),
                Unknown
            );
        }
    }
}

/// A missing work snapshot supplies no vacancy proof. The M12 index, lane
/// policy, native session and the M10 idle interval must name the same lane.
#[implements("FR-1571-AC-3", "FR-1571-AC-4")]
pub(crate) fn unassigned(
    program: &crate::program_review::ProgramScope,
    lane: &str,
    session: &str,
    idle: &impl serde::Serialize,
) -> Result<Label, super::Hold> {
    use super::*;
    let mut store = crate::program_registry::connect().map_err(|_| Hold::Stale)?;
    unassigned_on(&mut store, program, lane, session, idle)
}
pub(crate) fn unassigned_on(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &crate::program_review::ProgramScope,
    lane: &str,
    session: &str,
    idle: &impl serde::Serialize,
) -> Result<Label, super::Hold> {
    use super::*;
    let p = crate::program_registry::fetch(store, &program.program).map_err(|_| Hold::Stale)?;
    if p.scope().report_revision() != program.report_revision() {
        return Err(Hold::Stale);
    }
    let mut j = Journal::open(store, &p)?;
    let (revision, overlay) = control::capacity_state(&j, lane)?;
    if overlay.is_some() || session.trim().is_empty() || !assignment::lane_free(&j.rows, lane) {
        return Err(Hold::Stale);
    }
    let pin = (lane, session, revision, idle);
    for source in ["Declaration", "Seat", "Custody"] {
        ingress::require(&mut j, source, &pin)?;
    }
    Ok(Role {
        empty_idle: true,
        ..Role::default()
    }
    .select())
}
#[implements("FR-1571-AC-3")]
pub(crate) fn subscribed(program: &str, lane: &str, session: &str) -> bool {
    use super::*;
    let read = || -> Result<(), Hold> {
        let mut store = crate::program_registry::connect().map_err(|_| Hold::Stale)?;
        let p = crate::program_registry::fetch(&mut store, program).map_err(|_| Hold::Stale)?;
        let mut j = Journal::open(&mut store, &p)?;
        let s = capacity::latest(&j.rows, lane).ok_or(Hold::Stale)?.clone();
        if control::capacity_state(&j, lane)? != (s.control, None)
            || s.room(&s.kind, crate::work_scope::now_ms())
                .is_none_or(|n| n == 0)
        {
            return Err(Hold::Stale);
        }
        for source in ["Declaration", "Seat", "Resource"] {
            ingress::require(&mut j, source, &(&s, session))?;
        }
        Ok(())
    };
    read().is_ok()
}

/// The owner-approved action for an independently ranked case duty.
/// Ledger identifiers and the attempt ordinal are assigned by their owners.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TickChoice {
    pub(super) assignment_order: u64,
    pub(super) kind: crate::fleet::tick::ActionKind,
    pub(super) role: String,
    pub(super) address: String,
    pub(super) reason: String,
    pub(super) severity: crate::fleet::tick::Severity,
    pub(super) evidence: Vec<String>,
    pub(super) detail: serde_json::Value,
}
impl TickChoice {
    #[implements("FR-1571-AC-1", "FR-1571-AC-2", "FR-1574-AC-4")]
    pub(super) fn action(
        &self,
        subject: &str,
        at: i64,
        expires: i64,
    ) -> Result<crate::fleet::tick::Action, super::Hold> {
        use crate::fleet::tick::{Action, Target};
        let role = match self.role.as_str() {
            "lane" => "lane",
            "lead" => "lead",
            "orchestrator" => "orchestrator",
            "planner" => "planner",
            "host" => "host",
            _ => return Err(super::Hold::Conflict),
        };
        if self.address.trim().is_empty()
            || self.reason.trim().is_empty()
            || self.evidence.is_empty()
            || at >= expires
        {
            return Err(super::Hold::Stale);
        }
        Ok(Action {
            intervention: None,
            id: 0,
            kind: self.kind,
            subject: subject.to_owned(),
            target: Target {
                role,
                addr: Some(self.address.clone()),
            },
            reason: self.reason.clone(),
            severity: self.severity,
            due_by: expires,
            condition_started_at: at,
            rung: None,
            parent_action_id: None,
            evidence: self.evidence.clone(),
            detail: self.detail.clone(),
        })
    }
}

#[cfg(test)]
pub(crate) fn vacancy_fixture() -> (
    crate::program_store::MemoryStore,
    crate::program_review::ProgramScope,
) {
    use super::*;
    let (mut db, p) = super::super::governing::Record::ready_fixture();
    enroll(&mut db, &p);
    let mut j = Journal::open(&mut db, &p).unwrap();
    control::enabled(&mut j, "host:work:lane").unwrap();
    let scope = j.program.scope().clone();
    (db, scope)
}

#[implements("FR-1571-AC-1", "FR-1571-AC-2")]
pub(super) fn first_due<T>(mut choices: Vec<(u64, T)>) -> Result<T, super::Hold> {
    choices.sort_by_key(|(order, _)| *order);
    let mut choices = choices.into_iter();
    let (order, item) = choices
        .next()
        .ok_or(super::Hold::Unverified("M11 due action"))?;
    if choices.next().is_some_and(|(other, _)| order == other) {
        return Err(super::Hold::Conflict);
    }
    Ok(item)
}

#[cfg(test)]
use ix_trace_rs::trace;
#[cfg(test)]
#[test]
#[trace("FR-1571-AC-1", "FR-1571-AC-2")]
fn first_due_preserves_assignment_order_and_holds_an_ambiguous_case() {
    assert_eq!(first_due(vec![(9, "later"), (1, "first")]), Ok("first"));
    assert_eq!(
        first_due(vec![(1, "left"), (1, "right")]),
        Err(super::Hold::Conflict)
    );
}
