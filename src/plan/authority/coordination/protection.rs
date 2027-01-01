// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The durable conflict claim is the linearization point for M31 dispatch.
//! A lost writer reply leaves the original attempt in custody. Recovery can
//! inspect the immutable attempt after a fence without authorizing a caller.
use super::*;
use ix_factory_contracts::{
    Validate,
    protected_effect::{EffectIdentity, EffectInput},
    scope::CaseAuthorityCut,
};
use ix_trace_rs::implements;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Protection {
    assignment: Original,
    case: String,
    key: String,
    attempt: Original,
    dispatch: Original,
    settlement: Option<Original>,
}

impl Protection {
    fn outstanding<'a>(rows: &'a [journal::Record], key: &str) -> Option<&'a Self> {
        records(rows)
            .rev()
            .find_map(|(_, r)| match &r.movement {
                Movement::Protection(p) if p.key == key => Some(p),
                _ => None,
            })
            .filter(|p| p.settlement.is_none())
    }

    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    pub(super) fn fence(&self, index: &mut Index, rows: &[journal::Record]) -> Result<(), Hold> {
        if let Some(prior) = Self::outstanding(rows, &self.key) {
            let mut expected = prior.clone();
            expected.settlement = self.settlement.clone();
            if self.settlement.is_none()
                || *self != expected
                || index.claims.get(&self.key) != Some(&self.attempt)
            {
                return Err(Hold::Conflict);
            }
            index.claims.remove(&self.key);
        } else if self.settlement.is_some()
            || index
                .claims
                .insert(self.key.clone(), self.attempt.clone())
                .is_some()
        {
            return Err(Hold::Conflict);
        }
        Ok(())
    }
}

#[implements("FR-1572-AC-1", "FR-1572-AC-3")]
pub(super) fn busy(
    rows: &[journal::Record],
    assignment: &Original,
    cases: Option<&BTreeSet<String>>,
) -> bool {
    records(rows).any(|(_, r)| {
        matches!(&r.movement,Movement::Protection(p)
        if p.assignment==*assignment && cases.is_none_or(|c|c.contains(&p.case))
        && Protection::outstanding(rows,&p.key)==Some(p))
    })
}

pub(crate) struct Owner<'a>(Journal<'a>);

impl<'a> Owner<'a> {
    pub(crate) fn open(
        store: &'a mut dyn crate::program_store::ProgramStore,
        scope: &CaseAuthorityCut,
    ) -> Result<Self, Hold> {
        let program = crate::program_registry::fetch(store, &scope.program.subject.issued_id)
            .map_err(|_| Hold::Unverified("M03 program"))?;
        Ok(Self(Journal::recover(store, &program)?))
    }
    #[implements("FR-1572-AC-2", "FR-1592-AC-8")]
    pub(crate) fn current(
        &mut self,
        scope: &CaseAuthorityCut,
        action: &impl Serialize,
    ) -> Result<(), Hold> {
        current(&mut self.0, scope, action)
    }
    #[implements("FR-1572-AC-2", "FR-1592-AC-8")]
    pub(crate) fn original(
        &mut self,
        identity: &EffectIdentity,
        action: &impl Serialize,
    ) -> Result<(), Hold> {
        original(&mut self.0, identity, action)
    }
    #[implements("FR-1572-AC-2", "FR-1592-AC-8")]
    pub(crate) fn transition(
        &mut self,
        identity: &EffectIdentity,
        input: &EffectInput,
    ) -> Result<(), Hold> {
        transition(&mut self.0, identity, input)
    }
    #[implements("FR-1572-AC-2", "FR-1592-AC-8")]
    pub(crate) fn settle(
        &mut self,
        identity: &EffectIdentity,
        input: &EffectInput,
    ) -> Result<(), Hold> {
        settle(&mut self.0, identity, input)
    }
}
#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
fn current(
    j: &mut Journal<'_>,
    scope: &CaseAuthorityCut,
    action: &impl Serialize,
) -> Result<(), Hold> {
    if !matches!(j.phase, "Active" | "Paused" | "Completing") {
        return Err(Hold::Stale);
    }
    assignment::qualify(&j.rows, scope, true)?;
    let subject = (scope, action);
    for owner in ["Seat", "Dispatch", "Declaration", "Case", "Custody"] {
        ingress::require(j, owner, &subject)?;
    }
    Ok(())
}

fn coordinates(identity: &EffectIdentity) -> Result<(String, Original), Hold> {
    identity.validate().map_err(|_| Hold::Conflict)?;
    Ok((
        digest(&("M31", &identity.conflict_key))?,
        journal::key("M31", identity)?,
    ))
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
fn original(
    j: &mut Journal<'_>,
    identity: &EffectIdentity,
    action: &impl Serialize,
) -> Result<(), Hold> {
    let scope = &identity.decision.scope;
    assignment::qualify(&j.rows, scope, false)?;
    let (key, attempt) = coordinates(identity)?;
    let prior =
        Protection::outstanding(&j.rows, &key).ok_or(Hold::Unverified("M31 original dispatch"))?;
    if prior.attempt != attempt || prior.case != scope.case.issued_id {
        return Err(Hold::Conflict);
    }
    let dispatch = prior.dispatch.clone();
    ingress::require(j, "Reconciliation", &(identity, action, dispatch))?;
    Ok(())
}

pub(crate) fn reconciliation(input: &EffectInput) -> bool {
    input.row_id.starts_with("m31_t32_")
        || matches!(
            input.row_id.split('_').nth(1),
            Some("t21" | "t22" | "t23" | "t24" | "t25" | "t26committed" | "t26abandoned")
        )
}

#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
fn transition(
    j: &mut Journal<'_>,
    identity: &EffectIdentity,
    input: &EffectInput,
) -> Result<(), Hold> {
    input.validate().map_err(|_| Hold::Conflict)?;
    let (key, attempt) = coordinates(identity)?;
    let scope = &identity.decision.scope;
    if input.row_id.starts_with("m31_t32_") {
        let actor = match input.event.as_str() {
            "ix://agent-ix/ix-runtime/E384" => matches!(
                input.actor.as_str(),
                "authorized_native_dispatcher" | "authorized_launcher" | "authorized_operator"
            ),
            "ix://agent-ix/ix-runtime/E149" => input.actor == "runtime_authority",
            "ix://agent-ix/ix-runtime/E162" => {
                matches!(input.actor.as_str(), "native_harness" | "runtime")
            }
            _ => false,
        };
        if !actor {
            return Err(Hold::Refused("M31 original control actor"));
        }
        ingress::require(j, "Runtime", &(identity, input))?;
        return original(j, identity, input);
    }
    if matches!(
        input.row_id.split('_').nth(1),
        Some("t21" | "t22" | "t23" | "t24" | "t25" | "t26committed" | "t26abandoned")
    ) {
        return original(j, identity, input);
    }
    current(j, scope, &(identity, input))?;
    if input.row_id == "m31_t10_dispatching_1_1" {
        let native = input
            .facts
            .native_claim
            .as_ref()
            .ok_or(Hold::Unverified("M31 original native claim"))?;
        identity
            .validate_binding(&native.binding)
            .map_err(|_| Hold::Conflict)?;
        let dispatch = journal::key("M31-claim", &native.original)?;
        let claim = Protection {
            assignment: Original {
                issuer: "M12".into(),
                id: scope.assignment.subject.issued_id.clone(),
            },
            case: scope.case.issued_id.clone(),
            key,
            attempt: attempt.clone(),
            dispatch,
            settlement: None,
        };
        if let Some(old) = Protection::outstanding(&j.rows, &claim.key) {
            return if old == &claim {
                Ok(())
            } else {
                Err(Hold::Conflict)
            };
        }
        if j.get(&attempt, "coordination.v1").is_some() {
            return Err(Hold::Conflict);
        }
        commit(j, &attempt, Movement::Protection(claim))?;
    }
    Ok(())
}

/// The caller supplies an exact settlement after durable M31 readback.
/// Neither interruption nor a handoff alone can release custody.
#[implements("FR-1572-AC-2", "FR-1592-AC-8")]
fn settle(j: &mut Journal<'_>, identity: &EffectIdentity, input: &EffectInput) -> Result<(), Hold> {
    let (key, attempt) = coordinates(identity)?;
    let receipt = journal::key("M31-final", &(identity, input))?;
    if j.get(&receipt, "coordination.v1").is_some() {
        return Ok(());
    }
    let mut claim = Protection::outstanding(&j.rows, &key)
        .cloned()
        .ok_or(Hold::Stale)?;
    if claim.attempt != attempt {
        return Err(Hold::Conflict);
    }
    // The adapter calls only after comparing the durable final record to
    // this exact reduction. E009 accounting can already have advanced M14.
    claim.settlement = Some(receipt.clone());
    commit(j, &receipt, Movement::Protection(claim))
}

#[cfg(test)]
pub(crate) fn claim_fixture(claim: &ix_factory_contracts::scope::OriginalEvidence) -> Original {
    journal::key("M31-claim", claim).unwrap()
}

impl Owner<'_> {
    #[implements("FR-1574-AC-3")]
    pub(crate) fn verify_claim(
        &self,
        source: &ix_factory_contracts::protected_effect::ReconciliationRead,
    ) -> Result<(), Hold> {
        intervention::original_claim(&self.0, source).map(drop)
    }
    #[implements("FR-1574-AC-3")]
    pub(crate) fn handoff(
        &mut self,
        source: &ix_factory_contracts::protected_effect::ReconciliationRead,
        acceptance: &ix_factory_contracts::identity::SubjectRevision,
        spent: Option<bool>,
    ) -> Result<(), Hold> {
        intervention::handoff(&mut self.0, source, acceptance, spent)
    }
}
/// A replay can finish the same local write after a crash. Only a matching
/// readback releases it. The reservation prevents a generation or case fence
/// from overtaking the SQLite transaction.
#[implements("FR-1572-AC-3", "FR-1592-AC-3")]
pub(super) fn writing(rows: &[journal::Record], assignment: &Original) -> bool {
    records(rows).any(|(_,r)| matches!(&r.movement,Movement::Protection(p) if p.attempt.issuer=="M29" && p.assignment==*assignment && Protection::outstanding(rows,&p.key)==Some(p)))
}

impl Owner<'_> {
    #[implements("FR-1572-AC-3", "FR-1592-AC-3")]
    pub(crate) fn reserve_write(
        &mut self,
        scope: &CaseAuthorityCut,
        action: &impl Serialize,
    ) -> Result<Original, Hold> {
        let key = digest(&("M29", &scope.case))?;
        let attempt = journal::key("M29", &(scope, action))?;
        let claim = Protection {
            assignment: Original {
                issuer: "M12".into(),
                id: scope.assignment.subject.issued_id.clone(),
            },
            case: scope.case.issued_id.clone(),
            key: key.clone(),
            attempt: attempt.clone(),
            dispatch: journal::key("M29-write", action)?,
            settlement: None,
        };
        if let Some(prior) = Protection::outstanding(&self.0.rows, &key) {
            if *prior == claim {
                return Ok(attempt);
            }
            return Err(Hold::Conflict);
        }
        self.current(scope, action)?;
        if self.0.get(&attempt, "coordination.v1").is_none() {
            commit(&mut self.0, &attempt, Movement::Protection(claim))?;
        }
        Ok(attempt)
    }
    #[implements("FR-1572-AC-3", "FR-1592-AC-3")]
    pub(crate) fn finish_write(
        &mut self,
        scope: &CaseAuthorityCut,
        attempt: &Original,
        bytes: &[u8],
    ) -> Result<(), Hold> {
        let key = digest(&("M29", &scope.case))?;
        let op = journal::key("M29-readback", &(attempt, bytes))?;
        if self.0.get(&op, "coordination.v1").is_some() {
            return Ok(());
        }
        let mut claim = Protection::outstanding(&self.0.rows, &key)
            .cloned()
            .ok_or(Hold::Stale)?;
        if &claim.attempt != attempt {
            return Err(Hold::Conflict);
        }
        claim.settlement = Some(op.clone());
        commit(&mut self.0, &op, Movement::Protection(claim))
    }
}
