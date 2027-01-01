// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use crate::plan::authority::delivery;
use delivery::effect::{self, NativeExecutor, PendingFence, PermissionOwner};
use ix_factory_contracts::Validate;

use super::*;

fn originals<'a>(
    journal: &'a Journal<'_>,
) -> impl DoubleEndedIterator<Item = (&'a Original, &'a delivery::Record)> {
    records(&journal.rows)
        .flat_map(|(id, record)| match &record.movement {
            Movement::Delivery {
                record, landing, ..
            } => [
                Some((id, record.as_ref())),
                landing.as_deref().map(|landing| (id, landing)),
            ],
            _ => [None, None],
        })
        .flatten()
}

fn pending_for<'a>(journal: &'a Journal<'_>, predecessor: &Original) -> Option<&'a PendingFence> {
    records(&journal.rows).find_map(|(_, record)| match &record.movement {
        Movement::DeliveryPend(pending) if &pending.predecessor == predecessor => {
            Some(pending.as_ref())
        }
        _ => None,
    })
}

#[implements("FR-1690-AC-4")]
pub(super) fn apply_delivery(
    journal: &mut Journal<'_>,
    operation: &Original,
    input: delivery::Input,
    ports: &mut impl PermissionOwner,
) -> Result<(), Hold> {
    let predecessor = originals(journal)
        .rev()
        .find(|(_, record)| record.same_subject(&input))
        .map(|(id, _)| id.clone());
    let retained_pend = predecessor
        .as_ref()
        .and_then(|id| pending_for(journal, id))
        .cloned();
    let proposal = digest(&input)?;
    if retained_pend
        .as_ref()
        .is_some_and(|pending| &pending.operation != operation || pending.proposal != proposal)
    {
        return Err(Hold::Unverified("original M47 invalidation pending"));
    }
    let prior: Vec<_> = originals(journal)
        .map(|(_, record)| record.clone())
        .collect();
    let Some(mut next) = delivery::prepare(journal, operation, &prior, input)? else {
        return Ok(());
    };
    if let Some((cut, tracker)) = delivery::release::adopt_member(next.input()) {
        assignment::qualify_release_profile(journal, cut, tracker)?;
    }
    let retained: Vec<_> = originals(journal).collect();
    delivery::verify_current_closure(next.input(), &retained)?;
    let landing = next.qualify_group(
        &retained
            .iter()
            .map(|(_, record)| *record)
            .collect::<Vec<_>>(),
    )?;
    let assignment = delivery::release::release_member(&next)
        .map(|member| assignment::prepare_release(journal, member))
        .transpose()?;
    if let Some(predecessor) = predecessor.as_ref()
        && let Some(previous) = prior
            .iter()
            .rev()
            .find(|record| record.same_subject(next.input()))
        && delivery::merge::invalidates(previous, &next)
    {
        let expected = match retained_pend {
            Some(pending) => pending.request,
            None => {
                let expected = effect::pending_with(ports, previous, &next, operation)
                    .map_err(delivery::Refusal::hold)?;
                let pending = journal::key("M47-pending", predecessor)?;
                commit(
                    journal,
                    &pending,
                    Movement::DeliveryPend(Box::new(PendingFence {
                        predecessor: predecessor.clone(),
                        operation: operation.clone(),
                        proposal,
                        request: expected.clone(),
                    })),
                )?;
                expected
            }
        };
        next.attach_pend(effect::pend_with(ports, &expected).map_err(delivery::Refusal::hold)?);
        // Pending insertion advanced the coordinating head. A fresh deployment source cut
        // must authorize this exact compare before the effective invalidity is published.
        journal.refresh_sources();
        let evidence = delivery::current_owners(journal, operation, next.input())?;
        next.replace_evidence(evidence);
    }
    let publications = next.publications_with_custody(operation, predecessor.as_ref())?;
    let movement = Movement::Delivery {
        record: Box::new(next),
        assignment: assignment.map(Box::new),
        landing: landing.map(Box::new),
    };
    let record = Record {
        activation: activation(&journal.program)?,
        command: journal.command.clone(),
        movement,
    };
    let name = journal.program.name().to_owned();
    journal.commit(
        operation,
        "coordination.v1",
        Fact::Coordination(Box::new(record)),
        |_, revision| {
            publications
                .into_iter()
                .map(|publication| publication.candidate(&name, revision))
                .collect()
        },
    )
}

/// Recover or submit the exact Board handoff through its owner. A lost reply leaves the
/// original request addressable and cannot be interpreted as the business result.
pub(super) fn owner_request(
    journal: &mut Journal<'_>,
    operation: &Original,
    decision: &Original,
    id: &Original,
    port: &mut impl PermissionOwner,
) -> Result<(), Hold> {
    let request = retained_request(journal, decision, id)?
        .ok_or(Hold::Unverified("original delivery owner request"))?;
    let already_replied = records(&journal.rows).any(|(_, record)| {
        matches!(&record.movement, Movement::DeliveryOwnerReceipt(receipt) if receipt.request == request)
    });
    if already_replied {
        return Ok(());
    }
    if journal.phase != "Active" && !request.kind.settlement() {
        return Err(Hold::Refused("M03 delivery request intake closed"));
    }
    let owner = request.kind.owner();
    ingress::require_delivery(journal, owner, &request)?;
    let receipt = match port
        .read_handoff(&request)
        .map_err(delivery::Refusal::hold)?
    {
        Some(receipt) => receipt,
        None => {
            port.accept_handoff(&request)
                .map_err(delivery::Refusal::hold)?;
            port.read_handoff(&request)
                .map_err(delivery::Refusal::hold)?
                .ok_or(Hold::Unverified(
                    "original delivery handoff acknowledgement",
                ))?
        }
    };
    if receipt.request != request
        || receipt.original.validate().is_err()
        || receipt.original.source.subject.issuer != owner
    {
        return Err(Hold::Conflict);
    }
    commit(
        journal,
        operation,
        Movement::DeliveryOwnerReceipt(Box::new(receipt)),
    )
}

fn retained_request(
    journal: &Journal<'_>,
    decision: &Original,
    id: &Original,
) -> Result<Option<delivery::OwnerRequest>, Hold> {
    let mut retained: Vec<(&Original, &delivery::Record)> = Vec::new();
    for (original, record) in originals(journal) {
        let predecessor = retained
            .iter()
            .rev()
            .find(|(_, before)| before.same_record_subject(record))
            .map(|(operation, _)| *operation);
        if original == decision
            && let Some(request) = record.owner_request(original, predecessor, id)?
        {
            return Ok(Some(request));
        }
        retained.push((original, record));
    }
    Ok(None)
}

#[implements("FR-1690-AC-2", "FR-1691-AC-2")]
pub(super) fn dispatch_delivery(
    journal: &mut Journal<'_>,
    request: &delivery::effect::Dispatch,
    ports: &impl NativeExecutor,
) -> Result<(), Hold> {
    let (decision_id, decision) = originals(journal)
        .find(|(id, _)| *id == delivery::effect::decision(request))
        .map(|(id, record)| (id.clone(), record.clone()))
        .ok_or(Hold::Unverified("original Board delivery admission"))?;
    if let Some(original) = handoff(journal, request)? {
        return effect::reconcile(journal, request, ports, &original);
    }
    if journal.phase != "Active" {
        return Err(Hold::Refused("M03 protected effect intake closed"));
    }
    assignment::qualify(&journal.rows, effect::scope(request), true)?;
    let latest: Vec<_> = originals(journal).map(|(_, record)| record).collect();
    if latest
        .iter()
        .rev()
        .find(|record| record.same_record_subject(&decision))
        .copied()
        != Some(&decision)
    {
        return Err(Hold::Unverified("reconcile original delivery attempt"));
    }
    if pending_for(journal, &decision_id).is_some() {
        return Err(Hold::Unverified("original M47 invalidation pending"));
    }
    decision.verify_effect_owner(&latest)?;
    for owner in decision.input().owners() {
        ingress::require_delivery(journal, owner, request)?;
    }
    decision.qualify_dispatch_cut(journal, request)?;
    delivery::effect::dispatch(journal, request, &decision, ports)
}

fn handoff(
    journal: &Journal<'_>,
    request: &effect::Dispatch,
) -> Result<Option<effect::Handoff>, Hold> {
    let key = effect::handoff_key(request)?;
    records(&journal.rows)
        .rev()
        .find_map(|(_, record)| match &record.movement {
            Movement::DeliveryHandoff(handoff) if handoff.key == key => Some(handoff.as_ref()),
            _ => None,
        })
        .map(|retained| {
            if &retained.request != request {
                return Err(Hold::Conflict);
            }
            Ok(retained.clone())
        })
        .transpose()
}

/// Retain custody of the exact native claim request before entering the native port.
#[implements("FR-1690-AC-2", "FR-1691-AC-2")]
pub(in crate::plan::authority) fn record_handoff(
    journal: &mut Journal<'_>,
    handoff: effect::Handoff,
) -> Result<(), Hold> {
    if handoff.claim.is_none() {
        let (operation, _) = journal.command.clone().ok_or(Hold::Conflict)?;
        return commit(
            journal,
            &operation,
            Movement::DeliveryHandoff(Box::new(handoff)),
        );
    }
    let operation = journal::key("M31-delivery-claim", &handoff.key)?;
    let command = journal.command.take();
    let result = commit(
        journal,
        &operation,
        Movement::DeliveryHandoff(Box::new(handoff)),
    );
    journal.command = command;
    result
}

#[implements("FR-1690-AC-3", "FR-1692-AC-2", "FR-1572-AC-3")]
pub(super) fn unsettled(
    rows: &[journal::Record],
    cut: &ix_factory_contracts::scope::CaseAuthorityCut,
) -> bool {
    let mut seen = BTreeSet::new();
    records(rows).rev().any(|(_, record)| {
        let Movement::DeliveryHandoff(handoff) = &record.movement else {
            return false;
        };
        let scope = effect::scope(&handoff.request);
        if scope.case != cut.case
            || scope.assignment.subject != cut.assignment.subject
            || scope.assignment_epoch != cut.assignment_epoch
            || !seen.insert(&handoff.key)
        {
            return false;
        }
        let mut decisions = records(rows).filter_map(|(id, movement)| match &movement.movement {
            Movement::Delivery { record, .. } => Some((id, record.as_ref())),
            _ => None,
        });
        let Some((_, admission)) =
            decisions.find(|(id, _)| *id == effect::decision(&handoff.request))
        else {
            return true;
        };
        !decisions.any(|(_, record)| record.settled_attempt(admission, handoff.claim.is_none()))
    })
}

/// Compare a capacity projection with the original lane and every surviving assignment member.
pub(in crate::plan::authority) fn compare_release_capacity(
    journal: &Journal<'_>,
    scope: &ix_factory_contracts::scope::CaseAuthorityCut,
    siblings: &BTreeMap<ix_factory_contracts::identity::QualifiedRef, String>,
    lane_enabled: bool,
) -> Result<(), Hold> {
    let (lane, expected) = assignment::release_peers(&journal.rows, scope)?;
    let (_, disposition) = control::capacity_state(journal, lane)?;
    if siblings != &expected || lane_enabled != disposition.is_none() {
        return Err(Hold::Unverified(
            "current M12 lane member epochs or control",
        ));
    }
    Ok(())
}

pub(super) fn matches(
    journal: &Journal<'_>,
    command: &ingress::Command,
    machines: &[delivery::Machine],
    tracker_case: Option<(&str, &str)>,
) -> bool {
    match command {
        ingress::Command::Delivery(input) => {
            machines.contains(&input.scope_machine())
                && tracker_case.is_none_or(|(case, ticket)| {
                    input.case_matches(case, ticket)
                        || originals(journal).any(|(_, record)| {
                            record.same_subject(input) && record.matches_tracker_case(case, ticket)
                        })
                })
        }
        ingress::Command::DeliveryDispatch(request) => {
            originals(journal).any(|(operation, record)| {
                operation == delivery::effect::decision(request)
                    && machines.contains(&record.input().scope_machine())
                    && tracker_case
                        .is_none_or(|(case, ticket)| record.matches_tracker_case(case, ticket))
            })
        }
        ingress::Command::DeliveryOwnerRequest { decision, .. } => {
            originals(journal).any(|(id, record)| {
                id == decision
                    && machines.contains(&record.input().scope_machine())
                    && tracker_case
                        .is_none_or(|(case, ticket)| record.matches_tracker_case(case, ticket))
            })
        }
        _ => false,
    }
}
