// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Validates opt-in handoff bindings against their governing factory exports.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[cfg(target_os = "linux")]
use ix_trace_rs::implements;

use super::{Operation, OperationSubject, Scope};
use crate::{flow::pack::Trigger, plan::rules::KindRules};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Effect {
    Assign,
    Dispatch,
    StartBuild,
    Merge,
    Close,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum EvidenceKind {
    AgreedInterface,
    LandedCode,
    WitnessedProof,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    subject: OperationSubject,
    lifecycle: String,
    from: String,
    operation: String,
    to: String,
    before: Effect,
    evidence: BTreeSet<EvidenceKind>,
    checks: Vec<Check>,
    #[serde(skip)]
    observed_by: Vec<Trigger>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct ExecutionRef {
    role: String,
    command_or_producer: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum CheckEntry {
    PlanAssignment,
    BatchAdmission,
    BuildDispatch,
    TrackerClose,
    CaseReservation,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "authority", rename_all = "snake_case", deny_unknown_fields)]
enum Check {
    Board {
        entrypoint: CheckEntry,
    },
    ProtectedRuntime {
        entrypoint: CheckEntry,
        execution: Option<ExecutionRef>,
    },
}

impl Binding {
    pub(crate) fn accepts(&self, scope: &Scope) -> bool {
        self.evidence.contains(&match scope {
            Scope::AgreedInterface { .. } => EvidenceKind::AgreedInterface,
            Scope::LandedCode { .. } => EvidenceKind::LandedCode,
            Scope::WitnessedProof { .. } => EvidenceKind::WitnessedProof,
        })
    }

    pub(super) fn is_before(&self, effect: Effect) -> bool {
        self.before == effect
    }

    /// Whether the export has the protected runtime check this operation before `effect`.
    #[cfg(target_os = "linux")]
    #[implements("FR-094-AC-5")]
    pub(super) fn checked_by_runtime(&self, effect: Effect) -> bool {
        self.is_before(effect)
            && self.checks.iter().any(|check| {
                matches!(
                    check,
                    Check::ProtectedRuntime {
                        entrypoint: CheckEntry::CaseReservation,
                        ..
                    }
                )
            })
    }

    pub(crate) fn operation(&self, ticket: &str) -> Operation {
        Operation {
            change: ticket.to_owned(),
            subject: self.subject,
            from: self.from.clone(),
            operation: self.operation.clone(),
            to: self.to.clone(),
        }
    }

    pub(crate) fn triggered(&self, event: &str, payload: &serde_json::Value) -> bool {
        self.observed_by.iter().any(|on| on.matches(event, payload))
    }

    pub(crate) fn dispatch_stage(&self) -> Option<crate::factory::event::Stage> {
        use crate::factory::event::Stage;
        let spec = self.triggered(
            "plan.dispatch_recorded",
            &serde_json::json!({"stage": "spec"}),
        );
        let code = self.triggered(
            "plan.dispatch_recorded",
            &serde_json::json!({"stage": "code"}),
        );
        match (spec, code) {
            (true, false) => Some(Stage::Spec),
            (false, true) => Some(Stage::Code),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingExport {
    format: String,
    lifecycle_format: String,
    execution_format: String,
    flow_pack_format: String,
    sources: BTreeMap<String, String>,
    bindings: Vec<Binding>,
}

#[derive(Deserialize)]
struct ExecutionExport {
    format: String,
    lifecycles: BTreeMap<String, ExecutionLifecycle>,
}

#[derive(Deserialize)]
struct ExecutionLifecycle {
    operations: BTreeMap<String, ExecutionOperation>,
}

#[derive(Deserialize)]
struct ExecutionOperation {
    bindings: Vec<ExecutionBinding>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExecutionBinding {
    role: String,
    command_or_producer: String,
    evidence: String,
}

pub(crate) struct Bindings {
    pub(crate) revision: String,
    bindings: Vec<Binding>,
}

impl Bindings {
    pub(crate) fn load(rules: &KindRules) -> Result<Self, String> {
        let root = rules
            .pack
            .dir
            .parent()
            .ok_or("no governing export directory")?;
        let binding_file = root.join("lifecycle-handoffs.json");
        let execution_file = root.join("lifecycle-execution.json");
        let binding_bytes = std::fs::read(&binding_file)
            .map_err(|err| format!("{}: {err}", binding_file.display()))?;
        let execution_bytes = std::fs::read(&execution_file)
            .map_err(|err| format!("{}: {err}", execution_file.display()))?;
        let export: BindingExport =
            serde_json::from_slice(&binding_bytes).map_err(|err| err.to_string())?;
        let execution: ExecutionExport =
            serde_json::from_slice(&execution_bytes).map_err(|err| err.to_string())?;
        if export.format != "lifecycle-handoffs/1"
            || export.lifecycle_format != "lifecycle/1"
            || export.execution_format != "lifecycle-execution/1"
            || export.execution_format != execution.format
            || export.flow_pack_format != "flow-rule-pack/2"
        {
            return Err("incompatible lifecycle handoff exports".into());
        }
        for (path, expected) in &export.sources {
            let path = Path::new(path);
            if path
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            {
                return Err(format!("invalid governing export path {}", path.display()));
            }
            let actual = std::fs::read(root.join(path)).map_err(|error| error.to_string())?;
            if *expected != format!("{:x}", Sha256::digest(actual)) {
                return Err(format!("governing export {} changed", path.display()));
            }
        }
        let pack = rules.pack.dir.join("pack.json");
        let lifecycle = rules
            .pack
            .lifecycle_file
            .as_ref()
            .ok_or("missing lifecycle path")?
            .canonicalize()
            .map_err(|error| error.to_string())?;
        for (path, actual) in [
            (pack.as_path(), rules.pack.fingerprint.as_str()),
            (lifecycle.as_path(), rules.lifecycle.fingerprint()),
            (
                execution_file.as_path(),
                &format!("{:x}", Sha256::digest(&execution_bytes)),
            ),
        ] {
            let relative = path.strip_prefix(root).map_err(|error| error.to_string())?;
            if export
                .sources
                .get(relative.to_str().ok_or("invalid export path")?)
                .is_none_or(|expected| expected != actual)
            {
                return Err(format!(
                    "export {} does not belong to the bound revision",
                    path.display()
                ));
            }
        }
        let executed = execution
            .lifecycles
            .get(&rules.lifecycle.id)
            .ok_or("lifecycle missing from execution export")?;
        let mut bindings: Vec<_> = export
            .bindings
            .into_iter()
            .filter(|binding| binding.lifecycle == rules.lifecycle.id)
            .collect();
        let mut transitions = BTreeSet::new();
        for entry in &mut bindings {
            let declared = rules
                .pack
                .operations
                .get(&entry.operation)
                .ok_or("operation missing from flow pack")?;
            let execution = executed
                .operations
                .get(&entry.operation)
                .ok_or("operation missing from execution export")?;
            if !transitions.insert((&entry.from, &entry.operation, &entry.to))
                || !rules
                    .lifecycle
                    .moves(&entry.from, &entry.operation)
                    .any(|step| step.to == entry.to)
                || entry.evidence.is_empty()
                || declared.on.is_empty()
                || !entry.checks_match(execution)
            {
                return Err(format!(
                    "invalid handoff binding for {} from {}",
                    entry.operation, entry.from
                ));
            }
            entry.observed_by.clone_from(&declared.on);
        }
        let mut digest = Sha256::new();
        digest.update(Sha256::digest(binding_bytes));
        digest.update(Sha256::digest(execution_bytes));
        digest.update(rules.lifecycle.fingerprint());
        Ok(Self {
            revision: format!("{:x}", digest.finalize()),
            bindings,
        })
    }

    pub(crate) fn matching(&self, operation: &Operation) -> Option<&Binding> {
        self.bindings.iter().find(|binding| {
            binding.subject == operation.subject
                && binding.from == operation.from
                && binding.operation == operation.operation
                && binding.to == operation.to
        })
    }

    pub(crate) fn for_effect(
        &self,
        effect: Effect,
        subject: OperationSubject,
    ) -> impl Iterator<Item = &Binding> {
        self.bindings
            .iter()
            .filter(move |binding| binding.before == effect && binding.subject == subject)
    }
}

impl Binding {
    fn checks_match(&self, execution: &ExecutionOperation) -> bool {
        let (board, runtime, execution_ref) = match (self.subject, self.before) {
            (OperationSubject::BatchMember, Effect::Dispatch) => {
                (Some(CheckEntry::BatchAdmission), true, false)
            }
            (OperationSubject::Change, Effect::Assign) => {
                (Some(CheckEntry::PlanAssignment), true, true)
            }
            (OperationSubject::Change, Effect::StartBuild) => {
                (Some(CheckEntry::BuildDispatch), true, true)
            }
            (OperationSubject::Change, Effect::Merge) => (None, true, true),
            (OperationSubject::Change, Effect::Close) => {
                (Some(CheckEntry::TrackerClose), false, false)
            }
            _ => return false,
        };
        self.checks.len() == usize::from(board.is_some()) + usize::from(runtime)
            && board.is_none_or(|expected| self.checks.iter()
                .filter(|check| matches!(check, Check::Board { entrypoint } if *entrypoint == expected))
                .count() == 1)
            && (!runtime || self.checks.iter().any(|check| {
                matches!(check, Check::ProtectedRuntime { entrypoint: CheckEntry::CaseReservation, execution: named }
                    if if execution_ref {
                        named.as_ref().is_some_and(|known| execution.bindings.iter().any(|binding| {
                            binding.role == known.role && binding.command_or_producer == known.command_or_producer
                                && !binding.evidence.trim().is_empty()
                        }))
                    } else {
                        named.is_none() && execution.bindings.is_empty()
                    })
            }))
    }
}
