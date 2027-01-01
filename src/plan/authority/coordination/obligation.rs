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
#[ix_trace_rs::implements("FR-1571-AC-3", "FR-1571-AC-4")]
pub(crate) fn unassigned(
    program: &crate::program_review::ProgramScope,
    lane: &str,
    session: &str,
    idle: &impl serde::Serialize,
) -> Result<Label, super::Hold> {
    use super::*;
    let mut store = crate::program_registry::connect().map_err(|_| Hold::Stale)?;
    let p =
        crate::program_registry::fetch(&mut store, &program.program).map_err(|_| Hold::Stale)?;
    if p.scope().report_revision() != program.report_revision() {
        return Err(Hold::Stale);
    }
    let mut j = Journal::open(&mut store, &p)?;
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
#[ix_trace_rs::implements("FR-1571-AC-3")]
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
