// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Corroborate a previously adopted merge on an explicit check from its native lead.

use std::time::Duration;

use ix_trace_rs::implements;

use super::{Target, declared_policy::Policy, epochs};
use crate::{
    agents::lead_eval,
    fleet::{
        FleetConfig,
        ledger::declared_cases::{CaseRecord, CaseStore, Projection, adopt},
    },
    program_registry::{ProgramDefinition, connect_within, fetch},
};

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
