// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M55 isolated admission and recovery checks. No source handle, provider
//! dispatch, cursor writer or case controller is available in this module.

use super::{BTreeMap, Event, Failure};
use crate::factory::journal_readback::{Checkpoint, FactKey, Hold, StreamCut};
use ix_trace_rs::implements;

#[implements("FR-088-AC-12", "FR-088-AC-18")]
pub(in crate::factory) fn verify_identities(events: &[Event]) -> Result<(), Failure> {
    let mut prior = BTreeMap::new();
    for event in events {
        if let Some(old) = prior.insert(&event.id, &event.fact)
            && old != &event.fact
        {
            return Err(Failure::refused(format!(
                "conflicting original factory event {}",
                event.id.as_str()
            )));
        }
    }
    Ok(())
}

/// A raw append alone can ask to recover Stage B. It cannot mint another
/// append receipt, read a current case in place of the original or advance C.
#[derive(Debug, Eq, PartialEq)]
enum Phase {
    Append,
    ResumeDisposition,
    ReadOriginal,
}
fn classify(
    raw: Option<&FactKey>,
    input: &FactKey,
    checkpoint: Option<&FactKey>,
) -> Result<Phase, Hold> {
    match (raw, checkpoint) {
        (None, None) => Ok(Phase::Append),
        (Some(original), None) if original == input => Ok(Phase::ResumeDisposition),
        (Some(original), Some(done)) if original == input && done == input => {
            Ok(Phase::ReadOriginal)
        }
        _ => Err(Hold::Mismatch),
    }
}

/// The owning reader supplies only its sealed checkpoints. The projection has
/// no effect API. Scope and sequence are checked independently of physical log
/// offsets, which may include other sources.
#[allow(dead_code)] // #466 exposes checkpoints on the same publication fence after integration.
#[implements("FR-088-AC-18")]
fn replay<'a>(
    stream: &StreamCut,
    prior: u64,
    admitted: &[FactKey],
    checkpoints: &'a [Checkpoint],
) -> Result<Vec<&'a Checkpoint>, Hold> {
    if admitted.is_empty() || admitted.len() != checkpoints.len() {
        return Err(Hold::Prefix);
    }
    let mut previous = prior;
    let mut position = None;
    let mut seen = BTreeMap::new();
    let mut result = Vec::new();
    for (input, record) in admitted.iter().zip(checkpoints) {
        let original = record.disposition().original();
        if input.stream != *stream
            || previous.checked_add(1) != Some(input.sequence)
            || position.is_some_and(|p| p >= input.position)
        {
            return Err(Hold::Prefix);
        }
        if classify(Some(original), input, Some(original))? != Phase::ReadOriginal
            || seen.insert(&input.fact, record.reference()).is_some()
        {
            return Err(Hold::Mismatch);
        }
        previous = input.sequence;
        position = Some(input.position);
        result.push(record);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::{
        event::EventId,
        model::{ProgramId, Source},
    };
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-088-AC-18")]
    fn original_append_recovery_never_authorizes_a_second_append() {
        let stream = StreamCut {
            program: ProgramId::new("p").unwrap(),
            program_instance: "instance".into(),
            scope_revision: 1,
            stream: "linear".into(),
            generation: 3,
        };
        let fact = FactKey {
            stream: stream.clone(),
            sequence: 2,
            position: 9,
            fact: EventId::new(Source::Tracker, "source").unwrap(),
            source_issuer: "fixture".into(),
            line: vec![1],
            source_record: "record".into(),
            source_revision: "version".into(),
            model_revision: "model".into(),
            evidence_cut: "cut".into(),
            decision_inputs: vec!["pins".into()],
            owner_operation: "owner".into(),
            case: None,
        };
        assert_eq!(classify(None, &fact, None), Ok(Phase::Append));
        assert_eq!(
            classify(Some(&fact), &fact, None),
            Ok(Phase::ResumeDisposition)
        );
        assert_eq!(
            classify(Some(&fact), &fact, Some(&fact)),
            Ok(Phase::ReadOriginal)
        );
        let mut conflict = fact.clone();
        conflict.line.push(2);
        assert_eq!(classify(Some(&fact), &conflict, None), Err(Hold::Mismatch));
        conflict = fact.clone();
        conflict.decision_inputs.push("changed".into());
        assert_eq!(
            classify(Some(&fact), &fact, Some(&conflict)),
            Err(Hold::Mismatch)
        );
        assert!(matches!(
            replay(&stream, 1, &[fact], &[]),
            Err(Hold::Prefix)
        ));
    }
}
