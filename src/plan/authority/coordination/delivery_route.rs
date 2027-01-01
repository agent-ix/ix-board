// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use crate::plan::authority::delivery;

use super::*;

fn originals(journal: &Journal<'_>) -> impl DoubleEndedIterator<Item = (&Original, &delivery::Record)> {
    records(&journal.rows).filter_map(|(id, record)| match &record.movement {
        Movement::Delivery { record, .. } => Some((id, record.as_ref())),
        _ => None,
    })
}

pub(super) fn apply_delivery(
    journal: &mut Journal<'_>,
    operation: &Original,
    input: delivery::Input,
) -> Result<(), Hold> {
    if let Some(cut) = delivery::release::adopt_member(&input) {
        assignment::qualify(&journal.rows, cut, true)?;
    }
    let prior: Vec<_> = originals(journal).map(|(_, record)| record.clone()).collect();
    let Some(mut next) = delivery::prepare(journal, operation, &prior, input)? else {
        return Ok(());
    };
    let assignment = delivery::release::release_member(&next)
        .map(|member| assignment::prepare_release(journal, member))
        .transpose()?;
    if delivery::merge::invalidates(&next)
        && let Some(previous) = prior.iter().rev().find(|record| record.same_subject(next.input()))
    {
        let key = digest(&(operation, next.input()))?;
        let pending = Original { issuer: "M47-pending".into(), id: key };
        let expected = match journal.get(&pending, "coordination.v1") {
            Some(Fact::Coordination(record)) => match &record.movement {
                Movement::DeliveryPend(pending) => pending.as_ref().clone(),
                _ => return Err(Hold::Conflict),
            },
            Some(_) => return Err(Hold::Conflict),
            None => {
                let expected = delivery::effect::pending(previous, &next, operation)?;
                let command = journal.command.take();
                let result = commit(journal, &pending, Movement::DeliveryPend(Box::new(expected.clone())));
                journal.command = command;
                result?;
                expected
            }
        };
        next.attach_pend(delivery::effect::pend(&expected)?);
        // Pending insertion advanced the coordinating head. A fresh deployment source cut
        // must authorize this exact compare before the effective invalidity is published.
        for owner in next.input().owners() {
            ingress::require(journal, owner, &(operation, next.input()))?;
        }
    }
    let publications = next.publications(operation)?;
    let movement = Movement::Delivery { record: Box::new(next), assignment: assignment.map(Box::new) };
    let record = Record {
        activation: activation(&journal.program)?,
        command: journal.command.clone(),
        movement,
    };
    let name = journal.program.name().to_owned();
    journal.commit(operation, "coordination.v1", Fact::Coordination(Box::new(record)), |_, revision| {
        publications.into_iter().map(|publication| publication.candidate(&name, revision)).collect()
    })
}

pub(super) fn dispatch_delivery(journal: &mut Journal<'_>, request: &delivery::effect::Dispatch) -> Result<(), Hold> {
    let decision = originals(journal)
        .find(|(id, _)| *id == delivery::effect::decision(request))
        .map(|(_, record)| record.clone())
        .ok_or(Hold::Unverified("original Board delivery admission"))?;
    delivery::effect::dispatch(journal, request, &decision)
}
