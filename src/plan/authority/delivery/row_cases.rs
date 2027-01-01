// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Independently decoded expectations for typed delivery transition fixtures.
use super::*;

#[derive(Deserialize)]
pub(super) struct Binding {
    pub(super) id: String,
    pub(super) operation: String,
    pub(super) event: String,
    pub(super) actor: String,
    permitted_effects: Vec<String>,
    emitted_events: Vec<String>,
}

#[derive(Deserialize)]
struct Header {
    operating_contract: Contract,
}

#[derive(Deserialize)]
struct Contract {
    transitions: Vec<Binding>,
}

pub(super) struct RowCase {
    pub(super) binding: Binding,
    pub(super) from: String,
    to: String,
}

pub(super) fn run(machine: Machine, fixture: impl Fn(&RowCase) -> (Record, Data)) {
    let (source, count) = match machine {
        Machine::Batch => (include_str!("../../../../spec/machines/M43.md"), 86),
        Machine::Landing => (include_str!("../../../../spec/machines/M44.md"), 47),
        Machine::Merge => (
            include_str!("../../../../spec/machines/merge/machine.md"),
            89,
        ),
        Machine::MergeClock => (
            include_str!("../../../../spec/machines/merge/clock-projection.md"),
            6,
        ),
        Machine::Closure => (
            include_str!("../../../../spec/machines/closure/machine.md"),
            39,
        ),
        Machine::Release => (
            include_str!("../../../../spec/machines/assignment-release/machine.md"),
            37,
        ),
    };
    let (header, body) = source[4..].split_once("\n---\n").unwrap();
    let declared: Header = serde_yaml::from_str(header).unwrap();
    let rows = body
        .lines()
        .filter_map(|line| {
            let [from, to, operation, _, _] = line
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
                .try_into()
                .ok()?;
            Some((operation, (from, to)))
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(declared.operating_contract.transitions.len(), count);
    for binding in declared.operating_contract.transitions {
        let (from, to) = rows[binding.operation.as_str()];
        let row = RowCase {
            binding,
            from: from.into(),
            to: to.into(),
        };
        let (before, data) = fixture(&row);
        exercise(&row, before, data);
    }
}

pub(super) fn occurrence(row: &RowCase) -> OriginalEvidence {
    let event = row.binding.event.rsplit('/').next().unwrap();
    super::tests::original(event, &row.binding.id)
}

fn exercise(row: &RowCase, mut before: Record, data: Data) {
    before.phase = row.from.clone();
    let accepted = Original {
        issuer: "fixture-owner".into(),
        id: row.binding.id.clone(),
    };
    let input = Input {
        scope: Scope {
            revision: before.revision().unwrap(),
            ..before.input.scope.clone()
        },
        event: row.binding.event.clone(),
        actor: row.binding.actor.clone(),
        occurrence: occurrence(row),
        data,
    };
    let mut stale = input.clone();
    stale.scope.revision = before.input.scope.revision;
    assert_eq!(
        transition(Some(&before), &stale, vec![accepted.clone()]),
        Err(Refusal::Stale),
        "{}",
        row.binding.id
    );
    let mut unauthorized = input.clone();
    unauthorized.actor = "unqualified".into();
    assert!(
        transition(Some(&before), &unauthorized, vec![]).is_err(),
        "{}",
        row.binding.id
    );
    let effect = transition(Some(&before), &input, vec![accepted.clone()])
        .unwrap_or_else(|err| panic!("{} should apply: {err:?}", row.binding.id));
    assert_eq!(effect.row, row.binding.id);
    assert_eq!(effect.phase, row.to);
    assert_eq!(effect.evidence, [accepted]);
    assert_eq!(effect.input, input);
    let retained = std::slice::from_ref(&effect);
    assert_eq!(
        replay(retained, &input),
        Ok(Some(&effect)),
        "{} original replay",
        row.binding.id
    );
    let mut substituted = input.clone();
    substituted.occurrence.bytes.push(0);
    assert_eq!(
        replay(retained, &substituted),
        Err(Hold::Conflict),
        "{} rejects changed bytes for an existing occurrence",
        row.binding.id
    );
    let actual = effect
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Publish { event, .. } => Some(event.as_str()),
            Effect::Request { .. } | Effect::Invoke { .. } => None,
        })
        .collect::<Vec<_>>();
    let expected = row
        .binding
        .emitted_events
        .iter()
        .map(|event| event.rsplit('/').next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "{} output", row.binding.id);
    assert_eq!(
        effect
            .effects
            .iter()
            .filter(|effect| matches!(effect, Effect::Invoke { .. }))
            .count(),
        row.binding.permitted_effects.len(),
        "{} invocation",
        row.binding.id
    );
    assert_eq!(
        transition(Some(&effect), &input, vec![]),
        Err(Refusal::Stale),
        "{} cannot repeat a write",
        row.binding.id
    );
}
