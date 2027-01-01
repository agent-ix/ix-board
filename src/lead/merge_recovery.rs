// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Corroborate a previously adopted merge on an explicit check from its native lead.

use std::{collections::BTreeSet, time::Duration};

use ix_trace_rs::implements;

use super::{Target, declared_policy::Policy, epochs};
use crate::{
    WorkflowStateType, WorkspaceSnapshot,
    agents::lead_eval,
    fleet::{
        FleetConfig,
        ledger::declared_cases::{CaseRecord, CaseStore, Projection, adopt},
    },
    program_registry::{ProgramDefinition, connect_within, fetch},
};
use relay_work_wire::Snapshot;

const SOURCE_TIMEOUT: Duration = Duration::from_secs(1);

#[implements("FR-057-AC-27")]
pub(super) fn recover(
    fleet: &FleetConfig,
    program: &ProgramDefinition,
    policy: &Policy,
    cut: &adopt::VerifiedTarget<'_>,
    cases: &Projection,
) -> Result<Option<Projection>, &'static str> {
    if !cases.cases.iter().any(needs_merge_proof) {
        return Ok(None);
    }
    let binding = &cut.work.binding;
    if std::env::var("CODEX_THREAD_ID").as_deref() != Ok(binding.session.as_str()) {
        return Ok(None);
    }
    let Ok((caller, true)) = lead_eval::lead_stop_caller(program.name(), binding) else {
        return Ok(None);
    };
    if program.scope().protected() {
        let mut relay = connect_within(SOURCE_TIMEOUT).map_err(|_| "M06 program readback")?;
        let case = cases
            .cases
            .iter()
            .find(|c| needs_merge_proof(c))
            .ok_or("M06 case unavailable")?;
        crate::plan::authority::change::merge(
            &mut relay,
            program,
            &case.ticket,
            &case.case_id,
            case.revision,
        )
        .map_err(|_| "M06 requires E201, M47 permission and M48 delivery readback")?;
        return Ok(None);
    }
    let target = Target {
        program: program.name().into(),
        lane: binding.address.clone(),
    };
    let recheck = || {
        caller.check_current().map_err(str::to_owned)?;
        let fresh =
            super::read_work_on(&target, None, None, SOURCE_TIMEOUT).map_err(str::to_owned)?;
        if fresh.version != relay_work_wire::SNAPSHOT_VERSION
            || fresh.binding != *binding
            || fresh.scope != cut.work.scope
            || !super::fresh_ms(crate::work_scope::now_ms(), fresh.observed_at_ms, 10_000)
            || epochs::read_assignment_revision(&fresh).as_ref() != Some(cut.assignment)
        {
            return Err(
                "native binding, scope or assignment epoch changed during merge corroboration"
                    .into(),
            );
        }
        let mut relay = connect_within(SOURCE_TIMEOUT).map_err(|error| error.to_string())?;
        let latest = fetch(&mut relay, &target.program).map_err(|error| error.to_string())?;
        if latest.revision() != program.revision() || latest.name() != program.name() {
            return Err("program authority changed during merge corroboration".into());
        }
        caller.check_current().map_err(str::to_owned)?;
        Ok(fresh)
    };
    let mut store =
        CaseStore::existing_writer_for_fleet(fleet).map_err(|_| "protected_case_merge_storage")?;
    let mut wrote = false;
    for case in cases.cases.iter().filter(|case| needs_merge_proof(case)) {
        let stored =
            store.corroborate_recorded_merge(program, case, crate::work_scope::now_ms(), || {
                recheck().map(|_| ())
            });
        wrote |= stored.is_ok_and(|record| record.is_some());
    }
    let fresh = recheck().map_err(|_| "protected_merge_assignment_changed")?;
    if !wrote {
        return Ok(None);
    }
    store
        .project(
            policy,
            &target.program,
            &target.lane,
            &fresh,
            cut.native,
            cut.assignment,
            crate::work_scope::now_ms(),
        )
        .map(Some)
        .map_err(|_| "protected_merge_case_projection")
}

fn needs_merge_proof(case: &CaseRecord) -> bool {
    case.state == "Merged" && adopt::verified_merge_for_case(case).is_none()
}

pub(super) struct ClosureRefresh {
    pub(super) assignment: epochs::AssignmentRevision,
    closed: BTreeSet<String>,
}

impl ClosureRefresh {
    pub(super) fn snapshot_confirms_closure(&self, snapshot: &WorkspaceSnapshot) -> bool {
        self.closed.iter().all(|ticket| {
            let mut matching = snapshot
                .issues
                .iter()
                .filter(|issue| issue.identifier.eq_ignore_ascii_case(ticket));
            matching
                .next()
                .is_some_and(|issue| issue.state_type == WorkflowStateType::Completed)
                && matching.next().is_none()
        })
    }
}

/// Veto a cached tracker result only for an exact, already verified protected closure.
#[implements("FR-057-AC-27")]
pub(super) fn stale_after_verified_close(
    program: &ProgramDefinition,
    policy: &Policy,
    work: &Snapshot,
    native: &super::native::Evidence,
    snapshot: &WorkspaceSnapshot,
    now_ms: i64,
) -> Option<ClosureRefresh> {
    policy.verified_merge_trigger_facts()?;
    let assignment = epochs::read_assignment_revision(work)?;
    let settings = crate::settings_value().ok()?;
    let mut fleet = FleetConfig::from_toml(settings.as_ref(), None).ok()?;
    fleet.apply_program(program).ok()?;
    let cases = CaseStore::reader_for_fleet(&fleet)
        .ok()??
        .project(
            policy,
            program.name(),
            &work.binding.address,
            work,
            native,
            &assignment,
            now_ms,
        )
        .ok()?;
    let closed = cases
        .cases
        .iter()
        .filter(|case| adopt::verified_close_for_case(case))
        .map(|case| case.ticket.clone())
        .collect();
    let witness = ClosureRefresh { assignment, closed };
    (!witness.snapshot_confirms_closure(snapshot)).then_some(witness)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-27")]
    fn a_refreshed_snapshot_must_confirm_the_exact_protected_closed_ticket() {
        let (_, _, mut snapshot) = crate::lead::tests::fixture();
        let ticket = snapshot.issues[0].identifier.clone();
        let witness = ClosureRefresh {
            assignment: epochs::AssignmentRevision {
                revision: "1".into(),
                set_at_ms: 42,
                tickets: [(ticket.clone(), 42)].into(),
            },
            closed: [ticket].into(),
        };
        snapshot.issues[0].state_type = WorkflowStateType::Started;
        assert!(!witness.snapshot_confirms_closure(&snapshot));
        snapshot.issues[0].state_type = WorkflowStateType::Completed;
        assert!(witness.snapshot_confirms_closure(&snapshot));
        snapshot.issues.push(snapshot.issues[0].clone());
        assert!(!witness.snapshot_confirms_closure(&snapshot));
    }
}
