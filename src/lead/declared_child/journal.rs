// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Versioned child lifecycle for one verified parent thread.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use relay_work_wire::Binding;
use serde::{Deserialize, Serialize};

use super::{Call, DeclaredBinding, Dispatch, MAX_BINDINGS, Parent, valid_child_id};

const VERSION: u64 = 2;
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_CALLS: usize = 4 * MAX_BINDINGS;

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub(super) enum Error {
    #[error("protected child journal is malformed")]
    Malformed,
    #[error("protected child journal version {0} is unsupported")]
    Unsupported(u64),
    #[error("protected child journal contains conflicting evidence")]
    Conflict,
    #[error("protected child journal has an unresolved native operation")]
    Pending,
    #[error("protected child journal cannot retain another outcome")]
    Capacity,
    #[error("native child call is already recorded")]
    Replay,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Coverage {
    pub(super) program: String,
    pub(super) binding: Binding,
    pub(super) hook_digest: String,
    pub(super) established_at_ms: i64,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Operation {
    Spawn {
        dispatch: Dispatch,
        envelope_digest: String,
    },
    Close {
        child: String,
        spawn_call: Call,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Outcome {
    Spawned { child: String },
    Closed,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub(super) parent: Parent,
    pub(super) call: Call,
    pub(super) operation: Operation,
    // The first protected record time. For a terminal PRE denial this is the denial time.
    pub(super) reserved_at_ms: i64,
    pub(super) result: Option<Observation>,
    #[serde(default)]
    pub(super) process_generation: Option<u64>,
    #[serde(default)]
    provider_outcome: Option<Observation>,
    #[serde(default)]
    pub(super) recovered: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    pub(super) outcome: Outcome,
    pub(super) observed_at_ms: i64,
}

impl Receipt {
    pub(super) fn original_outcome(&self) -> Option<&Observation> {
        self.provider_outcome.as_ref()
    }

    pub(super) fn terminal_pre_refusal(&self) -> bool {
        self.provider_outcome.is_none()
            && self
                .result
                .as_ref()
                .is_some_and(|result| result.outcome == Outcome::Rejected)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Journal {
    schema: u64,
    revision: u64,
    pub(super) coverage: Coverage,
    calls: Vec<Receipt>,
    #[serde(default)]
    repairs: Vec<DeclaredBinding>,
    #[serde(default)]
    conflicting: bool,
}

impl Journal {
    pub(super) fn new(coverage: Coverage) -> Self {
        Self {
            schema: VERSION,
            revision: 1,
            coverage,
            calls: Vec::new(),
            repairs: Vec::new(),
            conflicting: false,
        }
    }

    pub(super) fn decode(raw: &str) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Version {
            schema: u64,
        }

        if raw.len() > MAX_BYTES {
            return Err(Error::Malformed);
        }
        let version: Version = serde_json::from_str(raw).map_err(|_| Error::Malformed)?;
        if version.schema != VERSION {
            return Err(Error::Unsupported(version.schema));
        }
        let journal: Self = serde_json::from_str(raw).map_err(|_| Error::Malformed)?;
        journal.validate()?;
        Ok(journal)
    }

    pub(super) fn encode(&self) -> Result<String, Error> {
        self.validate()?;
        let encoded = serde_json::to_string(self).map_err(|_| Error::Malformed)?;
        // Pending records reserve enough space for a UUID and exact terminal receipt.
        let pending = self
            .calls
            .iter()
            .filter(|call| call.result.is_none())
            .count();
        if encoded.len().saturating_add(pending * 256) > MAX_BYTES {
            return Err(Error::Capacity);
        }
        Ok(encoded)
    }

    fn validate(&self) -> Result<(), Error> {
        let coverage = &self.coverage;
        if !valid_child_id(&coverage.binding.session)
            || coverage.binding.kind != "codex"
            || coverage.binding.process_id == 0
            || coverage.established_at_ms <= 0
            || self.calls.len() > MAX_CALLS
        {
            return Err(Error::Malformed);
        }
        let mut ids = BTreeSet::new();
        let mut revision = 1;
        for receipt in &self.calls {
            self.check_parent(&receipt.parent, &receipt.call)?;
            if receipt.reserved_at_ms < coverage.established_at_ms
                || !ids.insert((
                    receipt.call.turn_id.as_str(),
                    receipt.call.tool_use_id.as_str(),
                ))
            {
                return Err(Error::Conflict);
            }
            revision += 1;
            if let Some(provider) = &receipt.provider_outcome {
                if receipt.process_generation.is_none_or(|value| value == 0)
                    || provider.observed_at_ms < receipt.reserved_at_ms
                    || !matches_operation(&receipt.operation, &provider.outcome)
                    || receipt
                        .result
                        .as_ref()
                        .is_some_and(|result| result != provider)
                {
                    return Err(Error::Conflict);
                }
                revision += 1;
            }
            if receipt.recovered && (receipt.result.is_none() || receipt.provider_outcome.is_none())
            {
                return Err(Error::Conflict);
            }
            if let Some(observation) = &receipt.result {
                if observation.observed_at_ms < receipt.reserved_at_ms
                    || !matches_operation(&receipt.operation, &observation.outcome)
                {
                    return Err(Error::Conflict);
                }
                revision += 1;
            }
        }
        if self.repairs.len() > MAX_CALLS
            || self.revision != revision + self.repairs.len() as u64 + u64::from(self.conflicting)
        {
            return Err(Error::Conflict);
        }
        self.fold_occupancy().map(|_| ())
    }

    fn check_parent(&self, parent: &Parent, call: &Call) -> Result<(), Error> {
        if self.coverage.program != parent.program
            || !same_thread(&self.coverage.binding, &parent.binding)
            || call.session_id != parent.binding.session
            || call.turn_id.is_empty()
            || call.tool_use_id.is_empty()
        {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    fn fold_occupancy(&self) -> Result<BTreeMap<&str, &Receipt>, Error> {
        let mut live: BTreeMap<&str, &Receipt> = BTreeMap::new();
        let mut spawned = BTreeSet::new();
        for receipt in &self.calls {
            let Some(observation) = &receipt.result else {
                continue;
            };
            match &observation.outcome {
                Outcome::Spawned { child } => {
                    if !spawned.insert(child.as_str()) || spawned.len() > MAX_BINDINGS {
                        return Err(Error::Conflict);
                    }
                    live.insert(child, receipt);
                }
                Outcome::Closed => {
                    let Operation::Close { child, spawn_call } = &receipt.operation else {
                        return Err(Error::Conflict);
                    };
                    let origin = live.remove(child.as_str()).ok_or(Error::Conflict)?;
                    if origin.call != *spawn_call
                        || origin
                            .result
                            .as_ref()
                            .is_none_or(|spawn| spawn.observed_at_ms > receipt.reserved_at_ms)
                    {
                        return Err(Error::Conflict);
                    }
                }
                Outcome::Rejected => {}
            }
        }
        Ok(live)
    }

    /// Read one complete occupancy cut. A pending operation cannot establish emptiness.
    #[implements("FR-057-AC-30")]
    pub(super) fn occupancy(&self) -> Result<BTreeMap<&str, &Receipt>, Error> {
        if self.conflicting {
            return Err(Error::Conflict);
        }
        if self.calls.iter().any(|receipt| receipt.result.is_none()) {
            return Err(Error::Pending);
        }
        self.fold_occupancy()
    }

    /// Find an exact previously committed spawn only for a pending CLOSE denial.
    #[implements("FR-057-AC-33")]
    pub(super) fn pending_close_denial_anchor(&self, child: &str) -> Result<Option<Call>, Error> {
        if self.conflicting || !self.calls.iter().any(|receipt| receipt.result.is_none()) {
            return Err(Error::Conflict);
        }
        Ok(self
            .fold_occupancy()?
            .get(child)
            .map(|receipt| receipt.call.clone()))
    }

    pub(super) fn invalidate(&mut self) {
        if !self.conflicting {
            self.conflicting = true;
            self.revision += 1;
        }
    }

    pub(super) fn repair_for(&self, parent: &Parent, child: &str) -> Option<&DeclaredBinding> {
        self.repairs
            .iter()
            .find(|binding| &binding.parent == parent && binding.child_id == child)
    }

    #[implements("FR-057-AC-30", "FR-057-AC-31")]
    pub(super) fn repair(&mut self, binding: DeclaredBinding) -> Result<DeclaredBinding, Error> {
        let live = self.occupancy()?;
        let original = live.get(binding.child_id.as_str()).ok_or(Error::Conflict)?;
        if original.parent.assignment == binding.parent.assignment {
            return Err(Error::Conflict);
        }
        if let Some(previous) = self.repair_for(&binding.parent, &binding.child_id) {
            let mut retry = binding;
            retry.committed_at_ms = previous.committed_at_ms;
            return (retry == *previous)
                .then(|| previous.clone())
                .ok_or(Error::Conflict);
        }
        if self.repairs.len() == MAX_CALLS {
            return Err(Error::Capacity);
        }
        self.repairs.push(binding.clone());
        self.revision += 1;
        Ok(binding)
    }

    #[implements("FR-057-AC-30")]
    pub(super) fn reserve(
        &mut self,
        parent: Parent,
        call: Call,
        operation: Operation,
        now: i64,
    ) -> Result<(), Error> {
        self.check_parent(&parent, &call)?;
        if let Some(prior) = self.find(&call) {
            return if prior.parent == parent && prior.operation == operation {
                Err(Error::Replay)
            } else {
                Err(Error::Conflict)
            };
        }
        let live = self.occupancy()?;
        if let Operation::Close { child, spawn_call } = &operation
            && live
                .get(child.as_str())
                .is_none_or(|origin| origin.call != *spawn_call)
        {
            return Err(Error::Conflict);
        }
        if matches!(operation, Operation::Spawn { .. })
            && self
                .calls
                .iter()
                .filter(|r| {
                    !r.terminal_pre_refusal() && matches!(r.operation, Operation::Spawn { .. })
                })
                .count()
                >= MAX_BINDINGS
        {
            return Err(Error::Capacity);
        }
        if self.calls.len() >= MAX_CALLS {
            return Err(Error::Capacity);
        }
        self.calls.push(Receipt {
            parent,
            call,
            operation,
            reserved_at_ms: now,
            result: None,
            process_generation: None,
            provider_outcome: None,
            recovered: false,
        });
        self.revision += 1;
        Ok(())
    }

    /// Remember a current PRE denied by a different pending operation without admitting it.
    #[implements("FR-057-AC-33")]
    pub(super) fn retain_pending_refusal(
        &mut self,
        parent: Parent,
        call: Call,
        operation: Operation,
        generation: u64,
        now: i64,
    ) -> Result<(), Error> {
        self.check_parent(&parent, &call)?;
        if self.conflicting
            || generation == 0
            || self.find(&call).is_some()
            || !self.calls.iter().any(|receipt| receipt.result.is_none())
        {
            return Err(Error::Conflict);
        }
        if self.calls.len() >= MAX_CALLS {
            return Err(Error::Capacity);
        }
        self.calls.push(Receipt {
            parent,
            call,
            operation,
            reserved_at_ms: now,
            result: Some(Observation {
                outcome: Outcome::Rejected,
                observed_at_ms: now,
            }),
            process_generation: Some(generation),
            provider_outcome: None,
            recovered: false,
        });
        self.revision += 2;
        Ok(())
    }

    pub(super) fn find(&self, call: &Call) -> Option<&Receipt> {
        self.calls.iter().find(|receipt| receipt.call == *call)
    }

    #[implements("FR-057-AC-33", "FR-057-AC-36")]
    pub(super) fn verify_pending_replay(
        &self,
        parent: &Parent,
        call: &Call,
        operation: &Operation,
        generation: u64,
    ) -> Result<(), Error> {
        let original = self.find(call).ok_or(Error::Conflict)?;
        if self.conflicting
            || original.parent != *parent
            || original.operation != *operation
            || original.process_generation != Some(generation)
            || generation == 0
        {
            return Err(Error::Conflict);
        }
        if original.result.is_some() || original.original_outcome().is_some() {
            return Err(Error::Replay);
        }
        Ok(())
    }

    #[implements("FR-057-AC-33")]
    pub(super) fn verify_refused_replay(
        &self,
        parent: &Parent,
        call: &Call,
        operation: &Operation,
        generation: u64,
    ) -> Result<(), Error> {
        let original = self.find(call).ok_or(Error::Conflict)?;
        if self.conflicting
            || !original.terminal_pre_refusal()
            || original.parent != *parent
            || original.operation != *operation
            || original.process_generation != Some(generation)
            || generation == 0
        {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    pub(super) fn bind_original_generation(
        &mut self,
        call: &Call,
        generation: u64,
    ) -> Result<(), Error> {
        let admission = self.calls.last_mut().ok_or(Error::Conflict)?;
        if admission.call != *call || admission.process_generation.is_some() || generation == 0 {
            return Err(Error::Conflict);
        }
        admission.process_generation = Some(generation);
        Ok(())
    }

    #[implements("FR-057-AC-30", "FR-057-AC-31")]
    pub(super) fn record_provider_outcome(
        &mut self,
        original: &Parent,
        call: &Call,
        operation: &Operation,
        generation: u64,
        observation: Observation,
    ) -> Result<(), Error> {
        let admission = self
            .calls
            .iter_mut()
            .find(|receipt| receipt.call == *call)
            .ok_or(Error::Conflict)?;
        if admission.parent != *original
            || admission.operation != *operation
            || admission.process_generation != Some(generation)
            || observation.observed_at_ms < admission.reserved_at_ms
            || !matches_operation(operation, &observation.outcome)
        {
            return Err(Error::Conflict);
        }
        if let Some(existing) = &admission.provider_outcome {
            return (existing.outcome == observation.outcome)
                .then_some(())
                .ok_or(Error::Conflict);
        }
        if admission.result.is_some() {
            return Err(Error::Conflict);
        }
        admission.provider_outcome = Some(observation);
        self.revision += 1;
        Ok(())
    }

    #[implements("FR-057-AC-30", "FR-057-AC-31")]
    pub(super) fn settle_provider_outcome(
        &mut self,
        call: &Call,
        recovered: bool,
    ) -> Result<bool, Error> {
        let admission = self
            .calls
            .iter_mut()
            .find(|receipt| receipt.call == *call)
            .ok_or(Error::Conflict)?;
        if self.conflicting {
            return Err(Error::Conflict);
        }
        let observation = admission.provider_outcome.as_ref().ok_or(Error::Pending)?;
        if let Some(result) = &admission.result {
            return (result == observation)
                .then_some(false)
                .ok_or(Error::Conflict);
        }
        admission.result = Some(observation.clone());
        admission.recovered = recovered;
        self.revision += 1;
        Ok(true)
    }

    pub(super) fn unsettled_provider_calls(&self) -> impl Iterator<Item = &Call> {
        self.calls
            .iter()
            .filter(|receipt| receipt.result.is_none() && receipt.provider_outcome.is_some())
            .map(|receipt| &receipt.call)
    }

    /// A verified late observation carries the original parent separately from the
    /// current assignment fence used by the caller to commit the journal.
    #[implements("FR-057-AC-30")]
    #[cfg(test)]
    pub(super) fn complete(
        &mut self,
        original: &Parent,
        call: &Call,
        operation: &Operation,
        observation: Observation,
    ) -> Result<&Observation, Error> {
        let receipt = self
            .calls
            .iter_mut()
            .find(|receipt| receipt.call == *call)
            .ok_or(Error::Conflict)?;
        if receipt.parent != *original
            || receipt.operation != *operation
            || observation.observed_at_ms < receipt.reserved_at_ms
            || !matches_operation(operation, &observation.outcome)
        {
            return Err(Error::Conflict);
        }
        if let Some(prior) = &receipt.result
            && prior.outcome != observation.outcome
        {
            return Err(Error::Conflict);
        }
        let result = receipt.result.get_or_insert_with(|| {
            self.revision += 1;
            observation
        });
        Ok(result)
    }
}

pub(super) fn same_thread(original: &Binding, current: &Binding) -> bool {
    original.address == current.address
        && original.machine == current.machine
        && original.pane == current.pane
        && original.session == current.session
        && original.kind == current.kind
        && current.process_id != 0
}

fn matches_operation(operation: &Operation, outcome: &Outcome) -> bool {
    match (operation, outcome) {
        (Operation::Spawn { .. }, Outcome::Spawned { child }) => valid_child_id(child),
        (Operation::Close { .. }, Outcome::Closed) | (_, Outcome::Rejected) => true,
        _ => false,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::lead::{declared_child::Kind, epochs::AssignmentRevision};

    const CHILD: &str = "01a2b3c4-d5e6-47f8-9012-3456789abcd0";

    #[test]
    #[trace("FR-057-AC-33", "FR-057-AC-36")]
    fn pre_replay_requires_the_original_pending_reservation_without_outcome() {
        let (mut journal, parent, call, operation) = fixture();
        assert!(
            journal
                .verify_pending_replay(&parent, &call, &operation, 7)
                .is_err()
        );
        journal
            .reserve(parent.clone(), call.clone(), operation.clone(), 2)
            .unwrap();
        journal.bind_original_generation(&call, 7).unwrap();
        assert_eq!(
            journal.verify_pending_replay(&parent, &call, &operation, 7),
            Ok(())
        );
        assert!(
            journal
                .verify_pending_replay(&parent, &call, &operation, 8)
                .is_err()
        );
        journal
            .record_provider_outcome(
                &parent,
                &call,
                &operation,
                7,
                Observation {
                    outcome: Outcome::Spawned {
                        child: CHILD.into(),
                    },
                    observed_at_ms: 3,
                },
            )
            .unwrap();
        assert!(
            journal
                .verify_pending_replay(&parent, &call, &operation, 7)
                .is_err()
        );
        assert_eq!(journal.settle_provider_outcome(&call, false), Ok(true));
        assert!(
            journal
                .verify_pending_replay(&parent, &call, &operation, 7)
                .is_err()
        );
    }

    pub(in crate::lead::declared_child) fn fixture() -> (Journal, Parent, Call, Operation) {
        let parent = Parent {
            program: "FACTORY".into(),
            binding: Binding {
                machine: "titan".into(),
                pane: "w1:p1".into(),
                session: "01a2b3c4-d5e6-47f8-9012-3456789abcdf".into(),
                process_id: 7,
                kind: "codex".into(),
                address: "titan:dev:fixture".into(),
            },
            assignment: AssignmentRevision {
                revision: "1".into(),
                set_at_ms: 1,
                tickets: [("SWM-1389".into(), 1)].into(),
            },
        };
        let journal = Journal::new(Coverage {
            program: parent.program.clone(),
            binding: parent.binding.clone(),
            hook_digest: "a".repeat(64),
            established_at_ms: 1,
        });
        let call = Call {
            session_id: parent.binding.session.clone(),
            turn_id: "turn-1".into(),
            tool_use_id: "spawn-1".into(),
        };
        let operation = Operation::Spawn {
            dispatch: Dispatch {
                kind: Kind::Delivery,
                tickets: vec!["SWM-1389".into()],
            },
            envelope_digest: "b".repeat(64),
        };
        (journal, parent, call, operation)
    }

    #[test]
    #[trace("FR-057-AC-30", "FR-057-AC-31")]
    fn durable_original_receipt_settles_once_without_binding() {
        let (mut journal, parent, call, operation) = fixture();
        journal
            .reserve(parent.clone(), call.clone(), operation.clone(), 2)
            .unwrap();
        journal.bind_original_generation(&call, 7).unwrap();
        let observation = Observation {
            outcome: Outcome::Spawned {
                child: CHILD.into(),
            },
            observed_at_ms: 3,
        };
        assert_eq!(
            journal.record_provider_outcome(&parent, &call, &operation, 8, observation.clone()),
            Err(Error::Conflict)
        );
        assert_eq!(
            journal.settle_provider_outcome(&call, true),
            Err(Error::Pending)
        );
        journal
            .record_provider_outcome(&parent, &call, &operation, 7, observation)
            .unwrap();
        let mut recovered = Journal::decode(&journal.encode().unwrap()).unwrap();
        assert_eq!(recovered.occupancy(), Err(Error::Pending));
        assert_eq!(recovered.settle_provider_outcome(&call, true), Ok(true));
        assert_eq!(recovered.settle_provider_outcome(&call, false), Ok(false));
        let final_cut = Journal::decode(&recovered.encode().unwrap()).unwrap();
        assert!(final_cut.occupancy().unwrap()[CHILD].recovered);
    }

    #[test]
    #[trace("FR-057-AC-30", "FR-057-AC-31")]
    fn repair_preserves_original_spawn_and_conflict_blocks_the_cut() {
        let (mut journal, parent, call, operation) = fixture();
        journal
            .reserve(parent.clone(), call.clone(), operation.clone(), 2)
            .unwrap();
        journal
            .complete(
                &parent,
                &call,
                &operation,
                Observation {
                    outcome: Outcome::Spawned {
                        child: CHILD.into(),
                    },
                    observed_at_ms: 3,
                },
            )
            .unwrap();
        let mut replacement = parent.clone();
        replacement.assignment.revision = "new".into();
        let binding = DeclaredBinding {
            schema: 2,
            parent: replacement.clone(),
            child_id: CHILD.into(),
            kind: Kind::Delivery,
            tickets: vec!["SWM-1389".into()],
            source: super::super::Source::DeclaredRepair,
            call: None,
            envelope_sha256: "a".repeat(64),
            committed_at_ms: 4,
        };
        assert_eq!(journal.repair(binding.clone()), Ok(binding.clone()));
        let mut retry = binding.clone();
        retry.committed_at_ms = 5;
        assert_eq!(journal.repair(retry), Ok(binding.clone()));
        let mut journal = Journal::decode(&journal.encode().unwrap()).unwrap();
        assert_eq!(journal.repair_for(&replacement, CHILD), Some(&binding));
        assert_eq!(journal.occupancy().unwrap()[CHILD].call, call);
        journal.invalidate();
        let journal = Journal::decode(&journal.encode().unwrap()).unwrap();
        assert_eq!(journal.occupancy(), Err(Error::Conflict));
    }

    #[test]
    #[trace("FR-057-AC-30")]
    fn protected_journal_retains_pending_and_exact_close_receipts() {
        let (mut journal, parent, spawn, operation) = fixture();
        journal
            .reserve(parent.clone(), spawn.clone(), operation.clone(), 2)
            .unwrap();
        let mut journal = Journal::decode(&journal.encode().unwrap()).unwrap();
        assert_eq!(journal.occupancy(), Err(Error::Pending));
        assert_eq!(
            journal.reserve(parent.clone(), spawn.clone(), operation.clone(), 3),
            Err(Error::Replay)
        );

        let mut replacement = parent.clone();
        replacement.binding.process_id += 1;
        replacement.assignment.revision = "2".into();
        let observation = Observation {
            outcome: Outcome::Spawned {
                child: CHILD.into(),
            },
            observed_at_ms: 4,
        };
        assert_eq!(
            journal.complete(&replacement, &spawn, &operation, observation.clone()),
            Err(Error::Conflict),
        );
        assert_eq!(journal.occupancy(), Err(Error::Pending));
        journal
            .complete(&parent, &spawn, &operation, observation)
            .unwrap();
        assert_eq!(journal.occupancy().unwrap()[CHILD].parent, parent);
        let close = Call {
            tool_use_id: "close-1".into(),
            ..spawn.clone()
        };
        let close_operation = Operation::Close {
            child: CHILD.into(),
            spawn_call: spawn,
        };
        journal
            .reserve(
                replacement.clone(),
                close.clone(),
                close_operation.clone(),
                5,
            )
            .unwrap();
        assert_eq!(journal.occupancy(), Err(Error::Pending));
        let observed = Observation {
            outcome: Outcome::Closed,
            observed_at_ms: 6,
        };
        journal
            .complete(&replacement, &close, &close_operation, observed.clone())
            .unwrap();
        let mut journal = Journal::decode(&journal.encode().unwrap()).unwrap();
        assert!(journal.occupancy().unwrap().is_empty());
        assert_eq!(
            journal.complete(
                &replacement,
                &close,
                &close_operation,
                Observation {
                    observed_at_ms: 7,
                    ..observed.clone()
                },
            ),
            Ok(&observed),
        );
    }

    #[test]
    #[trace("FR-057-AC-30")]
    fn protected_journal_refuses_unknown_versions_and_missing_receipts() {
        let (journal, _, _, _) = fixture();
        let mut cut = serde_json::to_value(&journal).unwrap();
        cut["schema"] = 1.into();
        assert!(matches!(
            Journal::decode(&cut.to_string()),
            Err(Error::Unsupported(1))
        ));
        cut["schema"] = VERSION.into();
        cut["revision"] = 3.into();
        assert!(matches!(
            Journal::decode(&cut.to_string()),
            Err(Error::Conflict)
        ));
    }
}
