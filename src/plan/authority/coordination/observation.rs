// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The M08 partition is evaluated once on the sealed run. A scoped gap
//! does not invalidate independently proved work on another lane.
use ix_trace_rs::implements;
use crate::coordinator::ResultKind;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Gap {
    RosterUnavailable,
    PlanUnavailable,
    NoReadableLanes,
}

pub(crate) struct Cut {
    pub(crate) roster: bool,
    pub(crate) plan: bool,
    pub(crate) readable: bool,
    pub(crate) due: bool,
    pub(crate) pending: bool,
    pub(crate) exhausted: bool,
}

impl Cut {
    #[implements("FR-054-AC-29")]
    pub(crate) fn evaluate(&self) -> (ResultKind, Option<Gap>) {
        let global = if !self.roster {
            Some(Gap::RosterUnavailable)
        } else if !self.plan {
            Some(Gap::PlanUnavailable)
        } else if !self.readable {
            Some(Gap::NoReadableLanes)
        } else {
            None
        };
        let result = if global.is_some() {
            ResultKind::Unknown
        } else if self.due {
            ResultKind::ActionRequired
        } else if self.pending {
            ResultKind::Waiting
        } else if self.exhausted {
            ResultKind::NoReadyWork
        } else {
            ResultKind::Clear
        };
        (result, global)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-29")]
    fn all_global_gaps_and_competing_discriminators_have_one_winner() {
        use ResultKind::*;
        let mut totals = [0; 5];
        for flags in 0..64 {
            let bit = |n| flags & (1_i32 << n) != 0;
            let cut = Cut {
                roster: bit(0),
                plan: bit(1),
                readable: bit(2),
                due: bit(3),
                pending: bit(4),
                exhausted: bit(5),
            };
            let (result, cause) = cut.evaluate();
            let expected = match flags & 7 {
                0 | 2 | 4 | 6 => Some(Gap::RosterUnavailable),
                1 | 5 => Some(Gap::PlanUnavailable),
                3 => Some(Gap::NoReadableLanes),
                _ => None,
            };
            assert_eq!(cause, expected);
            let verdict = match result {
                Unknown => 0,
                ActionRequired => 1,
                Waiting => 2,
                NoReadyWork => 3,
                Clear => 4,
            };
            assert_eq!(
                verdict,
                if expected.is_some() {
                    0
                } else {
                    [4, 1, 2, 1, 3, 1, 2, 1][flags as usize >> 3]
                }
            );
            totals[verdict] += 1;
        }
        assert_eq!(totals, [56, 4, 2, 1, 1]);
    }
}
