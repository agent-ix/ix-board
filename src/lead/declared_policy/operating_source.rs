// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Parse actual approved machine sources with the owning semantic engine, retaining stable IDs.
//! This structural adapter does not authenticate approval/current native authority or select a
//! business move. Its production caller must install the exact qualified role/task/model source.

use std::collections::{BTreeMap, BTreeSet};

use ix_factory_contracts::{
    Validate,
    error::{ContractError, ErrorCode},
    identity::SubjectRevision,
    machine::{MachineGuardMode, MachineOperatingContract, MachineTransitionBinding},
};
use ix_trace_rs::implements;
use quire_rs::{
    SemanticContext, extract_semantic,
    semantic::{AvailabilityState, ModelDeclarations, RequiredSections, TransitionDecl},
};

/// Parsed source and typed engine model; no local mirror of the semantic transition format.
pub(crate) struct OperatingSource {
    source: SubjectRevision,
    contract: MachineOperatingContract,
    model: ModelDeclarations,
    rows: BTreeMap<String, usize>,
}

fn malformed() -> ContractError {
    ContractError::new(
        ErrorCode::Unreadable,
        "declared operating source is incomplete or inconsistent",
    )
}

impl OperatingSource {
    /// Extract the real bytes under the supplied approved module/corpus context. A caller cannot
    /// supply a separately fabricated extraction result for a different original source document.
    #[implements("FR-1592-AC-6")]
    pub(crate) fn parse(
        source: &SubjectRevision,
        bytes: &[u8],
        context: &SemanticContext,
        required: &RequiredSections,
    ) -> Result<Self, ContractError> {
        source.validate()?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(malformed());
        }
        let raw = std::str::from_utf8(bytes).map_err(|_| malformed())?;
        let header = quire_rs::parser::frontmatter::extract_frontmatter(raw);
        if header.status != quire_rs::parser::frontmatter::FrontmatterStatus::Present
            || !header.repeated_keys.is_empty()
        {
            return Err(malformed());
        }
        let extracted = extract_semantic(raw, context, required);
        if !extracted.diagnostics.is_empty()
            || !extracted
                .availability
                .model
                .as_ref()
                .is_some_and(|availability| {
                    availability.state == AvailabilityState::Available && !availability.lossy
                })
            || !extracted
                .availability
                .record_keys
                .as_ref()
                .and_then(|keys| keys.get("operating_contract"))
                .is_some_and(|availability| {
                    // The engine composes frontmatter after table availability. NotApplicable
                    // denotes no body table; a present typed record below remains required.
                    availability.state != AvailabilityState::Unavailable && !availability.lossy
                })
        {
            return Err(malformed());
        }
        let record = extracted.record.ok_or_else(malformed)?;
        let value = record.get("operating_contract").ok_or_else(malformed)?;
        // One shared declared type decodes the intentionally open engine record member.
        let contract: MachineOperatingContract =
            serde_json::from_value(value.clone()).map_err(|_| malformed())?;
        Self::compile(
            source.clone(),
            contract,
            extracted.model.ok_or_else(malformed)?,
        )
    }

    #[implements("FR-1592-AC-6")]
    fn compile(
        source: SubjectRevision,
        contract: MachineOperatingContract,
        model: ModelDeclarations,
    ) -> Result<Self, ContractError> {
        contract.validate()?;
        if model.identity.as_ref().map(|identity| &identity.value)
            != Some(&source.subject.issued_id)
        {
            return Err(ContractError::new(
                ErrorCode::MismatchedPins,
                "source machine identity differs",
            ));
        }
        let states = model.states.as_ref().ok_or_else(malformed)?;
        let names: BTreeSet<_> = states.iter().map(|state| state.value.as_str()).collect();
        if names.len() != states.len()
            || !names.contains(contract.initial_state.as_str())
            || contract
                .terminal_states
                .iter()
                .any(|state| !names.contains(state.as_str()))
        {
            return Err(malformed());
        }
        let model_rows = model.transitions.as_ref().ok_or_else(malformed)?;
        if model_rows.len() != contract.transitions.len() {
            return Err(malformed());
        }
        let mut operations = BTreeMap::new();
        for (index, row) in model_rows.iter().enumerate() {
            if !names.contains(row.from.as_str())
                || !names.contains(row.to.as_str())
                || operations
                    .insert(row.trigger.as_str(), (index, row))
                    .is_some()
            {
                return Err(malformed());
            }
        }
        let mut rows = BTreeMap::new();
        for binding in &contract.transitions {
            let (index, row) = operations
                .get(binding.operation.as_str())
                .ok_or_else(malformed)?;
            if row.guard_expression.is_some() {
                return Err(ContractError::new(
                    ErrorCode::UnsupportedBoundary,
                    "operating adapter requires a qualified clause decoder for this expression",
                ));
            }
            match (binding.guard_mode, row.guard.as_deref()) {
                (MachineGuardMode::Unconditional, None) => {}
                (MachineGuardMode::Clause, Some(clause))
                    if contract.guards.iter().any(|guard| guard.clause == clause) => {}
                _ => return Err(malformed()),
            }
            if row
                .emits
                .as_ref()
                .is_some_and(|event| !binding.emitted_events.contains(event))
            {
                return Err(malformed());
            }
            // This private offset is an index into the unchanged typed model, never a row ID.
            rows.insert(binding.id.clone(), *index);
        }
        Ok(Self {
            source,
            contract,
            model,
            rows,
        })
    }

    /// Resolve only the actual authored stable row at the exact imported model revision.
    /// This lookup never maps legacy operation names or authorizes a caller.
    #[implements("FR-1592-AC-6")]
    pub(crate) fn transition(
        &self,
        row_id: &str,
        expected: &SubjectRevision,
    ) -> Result<(&MachineTransitionBinding, &TransitionDecl), ContractError> {
        if &self.source != expected {
            return Err(ContractError::new(
                ErrorCode::MismatchedPins,
                "owning model revision differs",
            ));
        }
        let binding = self
            .contract
            .transitions
            .iter()
            .find(|binding| binding.id == row_id)
            .ok_or_else(|| {
                ContractError::new(ErrorCode::MismatchedPins, "unknown authored transition")
            })?;
        let index = self.rows.get(row_id).ok_or_else(malformed)?;
        let row = self
            .model
            .transitions
            .as_ref()
            .and_then(|rows| rows.get(*index))
            .ok_or_else(malformed)?;
        Ok((binding, row))
    }

    /// The Board M31 release carries the same source bytes as the accepted
    /// declaration. Approval of this exact revision is checked by the owner.
    #[implements("FR-1592-AC-6")]
    pub(crate) fn installed_m31(source: &SubjectRevision) -> Result<Self, ContractError> {
        use sha2::{Digest, Sha256};
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/spec/machines/protected-effect/machine_m31.md"
        ));
        if source.subject.issuer != "agent-ix/ix-board"
            || source.subject.kind != "state_machine"
            || source.subject.issued_id != "M31"
            || source.revision != format!("{:x}", Sha256::digest(bytes))
        {
            return Err(malformed());
        }
        let context = machine_context("spec/machines/protected-effect/machine_m31.md");
        Self::parse(source, bytes, &context, &RequiredSections::default())
    }

    /// Exact supplied source pin, which must be qualified by the actual declaration owner.
    pub(crate) fn source(&self) -> &SubjectRevision {
        &self.source
    }

    #[cfg(test)]
    pub(crate) fn test_rows(
        &self,
    ) -> impl Iterator<Item = (&MachineTransitionBinding, &TransitionDecl)> {
        self.contract.transitions.iter().map(|binding| {
            (
                binding,
                &self.model.transitions.as_ref().unwrap()[self.rows[&binding.id]],
            )
        })
    }
}

#[cfg(test)]
pub(crate) fn test_machine_context(path: &str) -> SemanticContext {
    machine_context(path)
}

fn machine_context(path: &str) -> SemanticContext {
    let module = quire_rs::SemanticModule {
        contract_version: "1.0.0".into(),
        package: "agent-ix/ix-board".into(),
        exports: vec!["state_machine".into()],
        imports: BTreeMap::new(),
        import_types: BTreeMap::new(),
        targets: vec![],
        compatibility_posture: "strict".into(),
        legacy_forms: "forbid".into(),
        mappings: vec!["record-sections".into()],
    };
    let dsl = serde_json::from_value(serde_json::json!({"yield_pattern":{"match":{
        "states":{"from":"table_row","under_section":"States","assert":{"columns":["State","Description"]}},
        "transitions":{"from":"table_row","under_section":"Transitions","assert":{"columns":["From","To","Trigger","Guard","Emits"],"optional_columns":["Guard","Emits"]}}
    }}})).unwrap();
    SemanticContext::new(module, path, quire_rs::BundleIndex::default())
        .with_source_identity("ix://agent-ix/ix-board/spec")
        .with_object_type("state_machine")
        .with_record_schema(
            &serde_json::json!({"type":"object","properties":{
                "operating_contract":{"type":"object","properties":{}}
            }}),
            &BTreeMap::new(),
        )
        .with_body_extraction(&dsl)
}

#[cfg(test)]
mod tests;
