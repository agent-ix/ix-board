// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_trace_rs::trace;

use super::*;
use crate::plan::authority::delivery::{
    row_cases,
    tests::{original, reference, revision},
};

#[test]
#[trace("FR-1690-AC-3")]
fn each_merge_clock_binding() {
    row_cases::run(Machine::MergeClock, |row| {
        let (kind, arm) = match row.binding.operation.as_str() {
            "project_t01" => (ClockKind::Authorization, true),
            "project_t02" => (ClockKind::Duty, true),
            "project_t03" => (ClockKind::Reconciliation, true),
            "project_t04" => (ClockKind::Authorization, false),
            "project_t05" => (ClockKind::Duty, false),
            "project_t06" => (ClockKind::Reconciliation, false),
            operation => panic!("missing M47 clock fixture {operation}"),
        };
        let data = ClockProjection {
            kind,
            arm,
            clock: Clock {
                instance: revision("clock", "original elapsed timer"),
                owner: reference("clock", "merge owner"),
                armed_at: 20,
                expires: 60,
            },
            core: original("core", "exact qualified timer decision"),
        };
        let input = super::super::Input {
            scope: Scope {
                machine: Machine::MergeClock,
                subject: revision("merge", "original"),
                revision: 0,
            },
            event: "ix://agent-ix/ix-board/M47-MergeClockProjectionReadback".into(),
            actor: "clock".into(),
            occurrence: original("M47-MergeClockProjectionReadback", "original timer"),
            data: Data::MergeClock(Box::new(data.clone())),
        };
        let before = Record {
            input,
            next: super::super::State::MergeClock(Box::new(data.clone())),
            phase: "Pending".into(),
            row: "admit".into(),
            evidence: Vec::new(),
            effects: Vec::new(),
            pend: None,
        };
        (before, Data::MergeClock(Box::new(data)))
    });
}
