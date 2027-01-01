// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Entry points join the protected Board stream before touching a case.
//! A historical read never mints current role or dispatch authority.
use super::super::protected_effect;
use super::*;
use crate::plan::authority::coordination::protection::Owner;
use ix_factory_contracts::{
    protected_effect::{EffectIdentity, EffectInput, EffectLookup, EffectReadback, EffectRecord},
    scope::CaseAuthorityCut,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Operation {
    Decision(Box<OriginalDecisionRecord>),
    Commit(
        Box<OriginalDecisionRecord>,
        Box<OriginalMoveCommit>,
        Box<CaseRecord>,
    ),
    Read(Box<M29ReadRequest>),
    Effect(Box<EffectIdentity>, Box<EffectInput>),
    Lookup(Box<EffectLookup>),
    Reconcile(Box<EffectLookup>),
    Handoff(
        Box<EffectIdentity>,
        Box<ix_factory_contracts::protected_effect::ReconciliationRead>,
        u64,
        u64,
    ),
}

impl Operation {
    pub(crate) fn execute(&self, program: &str) -> Result<(), ContractError> {
        let scope = match self {
            Self::Decision(r) | Self::Commit(r, ..) => &r.scope,
            Self::Read(r) => &r.expected_scope,
            Self::Effect(i, _) | Self::Handoff(i, ..) => &i.decision.scope,
            Self::Lookup(q) | Self::Reconcile(q) => &q.identity.decision.scope,
        };
        if scope.program.subject.issued_id != program {
            return Err(mismatch());
        }
        match self {
            Self::Decision(r) => record_decision(r).map(drop),
            Self::Commit(d, c, next) => commit_move(d, c, next).map(drop),
            Self::Read(r) => read_original(r).map(drop),
            Self::Effect(i, input) => protected_transition(i, input).map(drop),
            Self::Lookup(q) => protected_lookup(q).map(drop),
            Self::Reconcile(q) => lookup(q, true).map(drop),
            Self::Handoff(identity, source, revision, now) => {
                identity.validate()?;
                let d = &identity.decision;
                with_owner(&d.key, &d.scope, |owner| {
                    owner
                        .original(identity, &(source, revision, now))
                        .map_err(denied)?;
                    owner.verify_claim(source).map_err(denied)?;
                    let mut store = cases(true)?;
                    let acceptance = protected_effect::accept_m14_custody(
                        &mut store,
                        identity,
                        *revision,
                        source,
                        &identity.clock,
                        *now,
                    )?;
                    owner.handoff(source, &acceptance, None).map_err(denied)
                })
            }
        }
    }
}

fn denied<T>(_: T) -> ContractError {
    ContractError::new(
        ErrorCode::Unauthorized,
        "original assignment or current source permission unavailable",
    )
}

#[implements("FR-1572-AC-2")]
fn with_owner<T>(
    key: &OriginalDecisionKey,
    scope: &CaseAuthorityCut,
    operation: impl FnOnce(&mut Owner<'_>) -> Result<T, ContractError>,
) -> Result<T, ContractError> {
    key.validate()?;
    scope.validate()?;
    if key.case != scope.case
        || key.pre_revision != scope.pre_revision
        || key.case_kind != scope.declarations.case_kind.subject
    {
        return Err(mismatch());
    }
    if scope.assignment.subject.issuer != "Board" || scope.assignment.subject.kind != "assignment" {
        return Err(ContractError::new(
            ErrorCode::UnsupportedBoundary,
            "assignment issuer has no installed owner",
        ));
    }
    let mut db = crate::program_registry::connect().map_err(|_| unavailable())?;
    let mut owner = Owner::open(&mut db, scope).map_err(denied)?;
    operation(&mut owner)
}

fn cases(write: bool) -> Result<CaseStore, ContractError> {
    let settings = crate::settings_value().map_err(|_| unavailable())?;
    let config =
        crate::fleet::FleetConfig::from_toml(settings.as_ref(), None).map_err(|_| unavailable())?;
    if write {
        CaseStore::existing_writer_for_fleet(&config).map_err(|_| unavailable())
    } else {
        CaseStore::reader_for_fleet(&config)
            .map_err(|_| unavailable())?
            .ok_or_else(unavailable)
    }
}

#[implements("FR-1572-AC-2")]
fn prior(store: &CaseStore, scope: &CaseAuthorityCut) -> Result<CaseRecord, ContractError> {
    let mut query = store
        .connection
        .prepare(
            "SELECT payload FROM declared_case_current WHERE program=?1 AND case_id=?2 LIMIT 2",
        )
        .map_err(|_| unavailable())?;
    let mut rows = query
        .query_map(
            params![scope.program.subject.issued_id, scope.case.issued_id],
            |row| row.get::<_, String>(0),
        )
        .map_err(|_| unavailable())?;
    let raw = rows
        .next()
        .ok_or_else(mismatch)?
        .map_err(|_| unreadable())?;
    if rows.next().is_some() || raw.len() > super::super::MAX_CASE_BYTES {
        return Err(mismatch());
    }
    let case: CaseRecord = serde_json::from_str(&raw).map_err(|_| unreadable())?;
    if case.program != scope.program.subject.issued_id
        || case.case_id != scope.case.issued_id
        || case.state != scope.state
        || case.revision.to_string() != scope.pre_revision
        || case.scope_revision != scope.assignment.revision
        || case.lane != scope.holder.issued_id
        || case.assignment_epoch_ms.to_string() != scope.assignment_epoch
        || case.binding.session != scope.native_session.issued_id
    {
        return Err(mismatch());
    }
    Ok(case)
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
pub(crate) fn record_decision(record: &OriginalDecisionRecord) -> Result<Vec<u8>, ContractError> {
    record.validate()?;
    with_owner(&record.key, &record.scope, |owner| {
        let mut store = cases(true)?;
        let case = prior(&store, &record.scope)?;
        let attempt = owner.reserve_write(&record.scope, record).map_err(denied)?;
        let bytes = super::record_decision(&mut store, &case, record)?;
        if stored_decision(&store.connection, &key_bytes(&record.key)?)?.as_ref() != Some(&bytes) {
            return Err(mismatch());
        }
        owner
            .finish_write(&record.scope, &attempt, &bytes)
            .map_err(denied)?;
        Ok(bytes)
    })
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
pub(crate) fn commit_move(
    decision: &OriginalDecisionRecord,
    commit: &OriginalMoveCommit,
    next: &CaseRecord,
) -> Result<Vec<u8>, ContractError> {
    decision.validate()?;
    commit.validate()?;
    with_owner(&decision.key, &decision.scope, |owner| {
        let mut store = cases(true)?;
        let key = key_bytes(&decision.key)?;
        let case = if stored_commit(&store.connection, &key)?.is_some() {
            let raw: Vec<u8> = store
                .connection
                .query_row(
                    "SELECT prior_case_payload FROM original_move_commit WHERE original_key=?1",
                    params![&key],
                    |r| r.get(0),
                )
                .map_err(|_| unreadable())?;
            serde_json::from_slice(&raw).map_err(|_| unreadable())?
        } else {
            prior(&store, &decision.scope)?
        };
        let bytes =
            stored_decision(&store.connection, &key_bytes(&decision.key)?)?.ok_or_else(mismatch)?;
        if codec::encode(decision)? != bytes {
            return Err(mismatch());
        }
        let attempt = owner
            .reserve_write(&decision.scope, &(decision, commit, next))
            .map_err(denied)?;
        let bytes = super::commit_original_move(&mut store, &case, next.clone(), commit)?;
        if stored_commit(&store.connection, &key)?.as_ref() != Some(&bytes) {
            return Err(mismatch());
        }
        owner
            .finish_write(&decision.scope, &attempt, &bytes)
            .map_err(denied)?;
        Ok(bytes)
    })
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
pub(crate) fn read_original(request: &M29ReadRequest) -> Result<M29ReadResponse, ContractError> {
    request.validate()?;
    with_owner(&request.key, &request.expected_scope, |owner| {
        owner
            .current(&request.expected_scope, request)
            .map_err(denied)?;
        let store = cases(false)?;
        prior(&store, &request.expected_scope)?;
        super::read_original(&store, request)
    })
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
pub(crate) fn protected_transition(
    identity: &EffectIdentity,
    input: &EffectInput,
) -> Result<EffectRecord, ContractError> {
    identity.validate()?;
    input.validate()?;
    let decision = &identity.decision;
    with_owner(&decision.key, &decision.scope, |owner| {
        let mut store = cases(true)?;
        let bytes =
            stored_decision(&store.connection, &key_bytes(&decision.key)?)?.ok_or_else(mismatch)?;
        if bytes != codec::encode(decision)? {
            return Err(mismatch());
        }
        if input.row_id == "m31_t19_verified_1_1" {
            let commit = input.facts.business_commit.as_ref().ok_or_else(mismatch)?;
            if commit.key != decision.key
                || stored_commit(&store.connection, &key_bytes(&decision.key)?)?.as_ref()
                    != Some(&codec::encode(commit)?)
            {
                return Err(mismatch());
            }
        } else if !crate::plan::authority::coordination::protection::reconciliation(input) {
            prior(&store, &decision.scope)?;
        }
        protected_effect::accept(&mut store, owner, identity, input)
    })
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
pub(crate) fn protected_lookup(request: &EffectLookup) -> Result<EffectReadback, ContractError> {
    lookup(request, false)
}
fn lookup(request: &EffectLookup, historical: bool) -> Result<EffectReadback, ContractError> {
    request.validate()?;
    let decision = &request.identity.decision;
    with_owner(&decision.key, &decision.scope, |owner| {
        if historical {
            owner.original(&request.identity, request).map_err(denied)?;
        } else {
            owner.current(&decision.scope, request).map_err(denied)?;
        }
        let store = cases(false)?;
        if !historical {
            prior(&store, &decision.scope)?;
        }
        protected_effect::lookup(&store, request)
    })
}
