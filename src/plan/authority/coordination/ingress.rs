// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A command is only a lookup. Each applicable custodian must independently
//! retain the exact immutable input under its own deployment ACL. The same
//! values remain watched until the document, index and original commit.
use super::*;
use crate::program_registry;
use ix_trace_rs::implements;

use crate::plan::authority::delivery::effect::{NativeExecutor, PermissionOwner, Unavailable};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reservation {
    operation: Original,
    activation: String,
    revision: u64,
    valid_from: i64,
    valid_until: i64,
    subject: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    payload: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    publisher: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Command {
    Program(ProgramControl),
    Case(Box<crate::fleet::ledger::declared_cases::original::boundary::Operation>),
    Pass(Box<pass::Request>),
    Control(control::Request),
    Approve(Vec<super::super::grant::Grant>),
    Assess(capacity::Assessment),
    Assignment(Box<assignment::Request>),
    Intervention(Box<intervention::Request>),
    Handoff(Box<handoff::Request>),
    ChangeRevision(Box<super::super::change::assignment::PrematureClosure>),
    Delivery(Box<super::super::delivery::Input>),
    Outcome(Box<super::super::outcomes::Command>),
    DeliveryDispatch(Box<super::super::delivery::effect::Dispatch>),
    DeliveryOwnerRequest {
        decision: Original,
        request: Original,
    },
    Divergence(Box<divergence::Request>),
    Investigation(Box<intervention::InvestigationDisposition>),
    PublishDivergence(Original),
    InvestigationDeadline(Original),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    original: Original,
    command: Command,
}

/// A source can authorize only its own port. A decoded proposal, the
/// controller's identity and an enrollment are never owner receipts.
#[implements("FR-1593-AC-3")]
pub(super) fn selected<T: serde::de::DeserializeOwned + Serialize>(
    j: &mut Journal<'_>,
    owner: &'static str,
) -> Result<T, Hold> {
    let raw = j.pin()?.sources.get(owner).ok_or(Hold::Unverified(owner))?;
    let reservation: Reservation =
        serde_json::from_str(raw).map_err(|_| Hold::Unverified(owner))?;
    let value: T = serde_json::from_value(reservation.payload.ok_or(Hold::Unverified(owner))?)
        .map_err(|_| Hold::Unverified(owner))?;
    require(j, owner, &value)?;
    Ok(value)
}

pub(in crate::plan::authority) fn selected_delegated<T: serde::de::DeserializeOwned + Serialize>(
    journal: &mut Journal<'_>,
    owner: &'static str,
) -> Result<T, Hold> {
    let value: T = selected(journal, owner)?;
    require_delivery(journal, owner, &value)?;
    Ok(value)
}

#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(in crate::plan::authority) fn require(
    j: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<Original, Hold> {
    Ok(compared_reservation(j, owner, subject)?.operation)
}

fn compared_reservation(
    j: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<Reservation, Hold> {
    let active = activation(&j.program)?;
    let revision = j.program.revision();
    let snapshot = j.pin()?;
    let source = snapshot.sources.get(owner).ok_or(Hold::Unverified(owner))?;
    let record: Reservation = serde_json::from_str(source).map_err(|_| Hold::Unverified(owner))?;
    let now = crate::work_scope::now_ms();
    if !record.operation.valid()
        || record.operation.issuer != owner
        || record.activation != active
        || record.revision != revision
        || record.valid_from <= 0
        || record.valid_from > now
        || record.valid_until <= now
        || record.subject != canonical(subject)?
    {
        return Err(Hold::Unverified(owner));
    }
    j.valid_until = Some(
        j.valid_until
            .map_or(record.valid_until, |d| d.min(record.valid_until)),
    );
    Ok(record)
}

pub(in crate::plan::authority) fn require_delivery(
    journal: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<Original, Hold> {
    Ok(delivery_reservation(journal, owner, subject)?.operation)
}

/// Decode an independently issued answer for the request under the same compared owner key.
pub(in crate::plan::authority) fn attestation<T: serde::de::DeserializeOwned>(
    journal: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<T, Hold> {
    let reservation = delivery_reservation(journal, owner, subject)?;
    serde_json::from_value(reservation.payload.ok_or(Hold::Unverified(owner))?)
        .map_err(|_| Hold::Unverified(owner))
}

fn delivery_reservation(
    journal: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<Reservation, Hold> {
    let reservation = compared_reservation(journal, owner, subject)?;
    let principal = journal.pin()?.sources.get(&format!("principal:{owner}"));
    if reservation.publisher.is_none() || reservation.publisher.as_ref() != principal {
        return Err(Hold::Unverified(owner));
    }
    Ok(reservation)
}

#[cfg(test)]
pub(in crate::plan::authority) fn attest_fixture(
    db: &mut crate::program_store::MemoryStore,
    owner: &str,
    answer: &impl Serialize,
) {
    let raw = db.owner_sources.get_mut(owner).unwrap();
    let mut record: Reservation = serde_json::from_str(raw).unwrap();
    record.payload = Some(serde_json::to_value(answer).unwrap());
    let publisher = format!("fixture:{owner}");
    record.publisher = Some(publisher.clone());
    *raw = serde_json::to_string(&record).unwrap();
    db.owner_sources
        .insert(format!("principal:{owner}"), publisher);
}

#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(crate) fn advance(name: &str, id: &str) -> Result<(), Hold> {
    let mut db = program_registry::connect().map_err(|_| Hold::Unverified("program store"))?;
    let p = program_registry::fetch(&mut db, name).map_err(|_| Hold::Unverified("M03 program"))?;
    let outcome = apply_selector(&mut Journal::recover(&mut db, &p)?, id);
    if outcome != Err(Hold::Stale) {
        return outcome;
    }
    let current =
        program_registry::fetch(&mut db, name).map_err(|_| Hold::Unverified("M03 program"))?;
    if p.revision() == current.revision() {
        return outcome;
    }
    apply_selector(&mut Journal::recover(&mut db, &current)?, id)
}

pub(super) fn apply_selector(journal: &mut Journal<'_>, id: &str) -> Result<(), Hold> {
    if let Some((issuer, issued_id)) = id.split_once(':') {
        let original = Original {
            issuer: issuer.to_owned(),
            id: issued_id.to_owned(),
        };
        if original.valid() {
            return apply_qualified(journal, &original, id);
        }
    }
    apply(journal, id)
}

#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(super) fn apply(j: &mut Journal<'_>, id: &str) -> Result<(), Hold> {
    apply_with(j, id, crate::coordinator::cli::published)
}
pub(super) fn apply_with(
    j: &mut Journal<'_>,
    id: &str,
    published: impl FnOnce(&str) -> Option<crate::coordinator::Report>,
) -> Result<(), Hold> {
    apply_selected(j, id, None, published)
}

#[implements("FR-1584-AC-4", "FR-1584-AC-6")]
pub(super) fn apply_qualified(
    j: &mut Journal<'_>,
    original: &Original,
    literal: &str,
) -> Result<(), Hold> {
    if let Some(result) = handoff::advance_retained(j, original) {
        if let Some(envelope) = controller(j).ok()
            && envelope.original == *original
            && let Command::Handoff(request) = envelope.command
            && handoff::has_external_input(&j.rows, original)
        {
            return handoff::accept(j, original, *request);
        }
        return result;
    }
    apply_selected(
        j,
        literal,
        Some(original),
        crate::coordinator::cli::published,
    )
}

fn controller(j: &mut Journal<'_>) -> Result<Envelope, Hold> {
    let raw = j
        .pin()?
        .sources
        .get("Controller")
        .ok_or(Hold::Unverified("controller original"))?;
    serde_json::from_str(raw).map_err(|_| Hold::Unverified("controller original"))
}

pub(in crate::plan::authority) fn outcome_command(
    journal: &mut Journal<'_>,
    machine: super::super::outcomes::Machine,
    selector: &str,
) -> Result<(Original, super::super::outcomes::Command), Hold> {
    let envelope = controller(journal)?;
    match envelope.command {
        Command::Outcome(command)
            if envelope.original.valid() && command.selects(machine, selector) =>
        {
            Ok((envelope.original, *command))
        }
        _ => Err(Hold::Refused("scoped Board outcome command")),
    }
}

pub(in crate::plan::authority) fn outcome_subject(
    journal: &mut Journal<'_>,
    machine: super::super::outcomes::Machine,
) -> Result<String, Hold> {
    match controller(journal)?.command {
        Command::Outcome(command) => command.subject_for(machine),
        _ => Err(Hold::Refused("scoped Board outcome command")),
    }
}

fn apply_selected(
    j: &mut Journal<'_>,
    id: &str,
    qualified: Option<&Original>,
    published: impl FnOnce(&str) -> Option<crate::coordinator::Report>,
) -> Result<(), Hold> {
    apply_with_ports(j, id, qualified, published, &mut Unavailable)
}

#[implements("FR-1690-AC-2", "FR-1690-AC-4", "FR-1691-AC-2")]
fn apply_with_ports(
    j: &mut Journal<'_>,
    id: &str,
    qualified: Option<&Original>,
    published: impl FnOnce(&str) -> Option<crate::coordinator::Report>,
    ports: &mut (impl PermissionOwner + NativeExecutor),
) -> Result<(), Hold> {
    let envelope = controller(j)?;
    let op = &envelope.original;
    if !op.valid() || (op.id != id && qualified != Some(op)) {
        return Err(Hold::Conflict);
    }
    let fingerprint = digest(&envelope)?;
    let prior = records(&j.rows).rev().find_map(|(_, record)| {
        let (id, previous) = record.command.as_ref()?;
        (id == op).then_some((previous, &record.movement))
    });
    if let Some((previous, movement)) = prior {
        if previous != &fingerprint {
            return Err(Hold::Conflict);
        }
        match (&envelope.command, movement) {
            (Command::Delivery(_), Movement::DeliveryPend(_))
            | (Command::DeliveryDispatch(_), Movement::DeliveryHandoff(_)) => {}
            (Command::Assignment(request), _) => {
                return assignment::recover_delivery(j, op, request);
            }
            (Command::Handoff(request), _) => return handoff::accept(j, op, *request.clone()),
            _ => return Ok(()),
        }
    }
    j.command = Some((op.clone(), fingerprint));
    let disposition = matches!(j.phase, "Paused" | "Completing")
        && match &envelope.command {
            Command::Assignment(request) => assignment::settlement(request),
            Command::Intervention(request) => intervention::settlement(request),
            Command::Delivery(request) => request.settlement(),
            Command::DeliveryDispatch(_) => true,
            Command::DeliveryOwnerRequest { .. } => true,
            Command::Divergence(_)
            | Command::Investigation(_)
            | Command::InvestigationDeadline(_)
            | Command::PublishDivergence(_) => true,
            _ => false,
        };
    if j.phase != "Active"
        && !disposition
        && !matches!(
            &envelope.command,
            Command::Program(_) | Command::Pass(_) | Command::Case(_)
        )
    {
        return Err(Hold::Refused("M03 intake closed"));
    }
    match envelope.command {
        Command::Program(request) => control_program(j, op, request),
        Command::Case(request) => request
            .execute(j.program.name())
            .map_err(|_| Hold::Unverified("M29/M31 protected original")),
        Command::Pass(request) => pass::accept(j, op, &request, published),
        Command::Approve(grants) => assignment::approve(j, op, grants),
        Command::Assess(a) => capacity::assess(j, op, a),
        Command::Control(request) => control::accept(j, op, request),
        Command::Assignment(request) => assignment::accept(j, op, *request),
        Command::Intervention(request) => intervention::accept(j, op, *request),
        Command::Handoff(request) => handoff::accept(j, op, *request),
        Command::Delivery(request) => delivery_route::apply_delivery(j, op, *request, ports),
        Command::Outcome(_) => Err(Hold::Refused("use the declared outcome owner command")),
        Command::DeliveryDispatch(request) => delivery_route::dispatch_delivery(j, &request, ports),
        Command::DeliveryOwnerRequest { decision, request } => {
            delivery_route::owner_request(j, op, &decision, &request, ports)
        }
        Command::Divergence(request) => divergence::accept(j, op, *request),
        Command::Investigation(request) => {
            intervention::apply_investigation_disposition(j, op, *request)
        }
        Command::PublishDivergence(route) => divergence::publish(j, op, &route),
        Command::InvestigationDeadline(id) => {
            intervention::record_investigation_deadline(j, op, &id)
        }
        Command::ChangeRevision(request) => {
            super::super::change::assignment::retain_closure(j, op, *request)
        }
    }
}

#[cfg(test)]
pub(super) fn fingerprint(original: &Original, command: Command) -> String {
    digest(&Envelope {
        original: original.clone(),
        command,
    })
    .unwrap()
}

#[cfg(test)]
pub(super) fn stage(
    db: &mut crate::program_store::MemoryStore,
    original: &Original,
    command: Command,
) {
    db.owner_sources.insert(
        "Controller".into(),
        serde_json::to_string(&Envelope {
            original: original.clone(),
            command,
        })
        .unwrap(),
    );
}

#[cfg(test)]
pub(crate) fn witness(
    db: &mut crate::program_store::MemoryStore,
    name: &str,
    owners: &[&str],
    subject: &impl Serialize,
) {
    let p = crate::program_registry::fetch(db, name).unwrap();
    let value = serde_json::to_value(subject).unwrap();
    let delivery = delivery_subject(&value);
    for owner in owners {
        let publisher = delivery.then(|| format!("fixture:{owner}"));
        if let Some(publisher) = &publisher {
            assert!(crate::program_store::COORDINATION_OWNERS.contains(owner));
            db.owner_sources
                .insert(format!("principal:{owner}"), publisher.clone());
        }
        let seal = Reservation {
            activation: activation(&p).unwrap(),
            revision: p.revision(),
            operation: journal::key(owner, subject).unwrap(),
            valid_from: 1,
            valid_until: i64::MAX,
            subject: canonical(subject).unwrap(),
            payload: retained_payload(owner, &value),
            publisher,
        };
        db.owner_sources
            .insert(owner.to_string(), serde_json::to_string(&seal).unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-055-AC-19", "FR-054-AC-28", "FR-041-AC-28")]
    fn retirement_confirms_every_open_change_before_consuming_the_original() {
        let (mut db, p) = crate::plan::authority::governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let name = p.name();
        let mut request = ProgramControl {
            revision: p.revision(),
            owner: "operator".into(),
            reason: "retire".into(),
            source: "Active".into(),
            action: "retire".into(),
            dispositions: BTreeMap::new(),
            custody: Some(journal::key("M49", &name).unwrap()),
        };
        let missing = request.event().unwrap();
        stage(&mut db, &missing, Command::Program(request.clone()));
        witness(&mut db, name, &["Operator"], &(&missing, &request));
        assert_eq!(
            apply(&mut Journal::recover(&mut db, &p).unwrap(), &missing.id),
            Err(Hold::Refused("missing M06 disposition"))
        );
        request.dispositions = p
            .scope()
            .plan
            .changes
            .iter()
            .filter(|c| !c.status.ended)
            .map(|c| (c.ticket.clone(), journal::key("E048", &c.ticket).unwrap()))
            .collect();
        assert!(!request.dispositions.is_empty());
        let op = request.event().unwrap();
        stage(&mut db, &op, Command::Program(request.clone()));
        witness(&mut db, name, &["Operator", "Case"], &(&op, &request));
        assert_eq!(
            apply(&mut Journal::recover(&mut db, &p).unwrap(), &op.id),
            Err(Hold::Unverified("Custody"))
        );
        assert_eq!(
            program_registry::fetch(&mut db, name).unwrap().revision(),
            p.revision()
        );
        witness(&mut db, name, &["Custody"], &(&op, &request));
        apply(&mut Journal::recover(&mut db, &p).unwrap(), &op.id).unwrap();
        let retired = program_registry::fetch(&mut db, name).unwrap();
        let mut j = Journal::recover(&mut db, &retired).unwrap();
        assert_eq!(j.phase, "Retired");
        apply(&mut j, &op.id).unwrap();
        assert_eq!(records(&j.rows).filter(|(id, _)| *id == &op).count(), 1);
    }

    #[test]
    #[trace("FR-055-AC-19", "FR-054-AC-28", "FR-041-AC-28", "FR-055-AC-29")]
    fn operating_program_commands_compare_authority_and_replay_terminal_originals() {
        let (mut db, mut p) = enrolled();
        let name = p.name().to_owned();
        for (source, action, target) in [
            ("Active", "pause", "Paused"),
            ("Paused", "resume", "Active"),
            ("Active", "complete", "Completing"),
            ("Completing", "resume", "Active"),
            ("Active", "pause", "Paused"),
            ("Paused", "retire", "Retired"),
        ] {
            let request = ProgramControl {
                revision: p.revision(),
                owner: "operator".into(),
                reason: "controlled".into(),
                source: source.into(),
                action: action.into(),
                dispositions: BTreeMap::new(),
                custody: (action == "retire").then(|| journal::key("M49", &name).unwrap()),
            };
            let original = request.event().unwrap();
            let envelope = Envelope {
                original: original.clone(),
                command: Command::Program(request.clone()),
            };
            db.owner_sources.insert(
                "Controller".into(),
                serde_json::to_string(&envelope).unwrap(),
            );
            assert!(apply(&mut Journal::recover(&mut db, &p).unwrap(), &original.id).is_err());
            witness(
                &mut db,
                &name,
                &["Operator", "Custody"],
                &(&original, &request),
            );
            apply(&mut Journal::recover(&mut db, &p).unwrap(), &original.id).unwrap();
            let next = program_registry::fetch(&mut db, &name).unwrap();
            assert_eq!(next.revision(), p.revision() + 1);
            assert_eq!(
                program_registry::lifecycle::project(&mut db, &next).unwrap(),
                target
            );
            assert_eq!(Journal::open(&mut db, &next).is_ok(), target == "Active");
            apply(&mut Journal::recover(&mut db, &next).unwrap(), &original.id).unwrap();
            assert_eq!(
                program_registry::fetch(&mut db, &name).unwrap().revision(),
                next.revision()
            );
            p = next;
        }
    }
}

fn canonical(subject: &impl Serialize) -> Result<String, Hold> {
    digest(&serde_json::to_value(subject).map_err(|_| Hold::Conflict)?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Publication {
    owner: String,
    revision: u64,
    previous: Option<String>,
    valid_until: i64,
    subject: serde_json::Value,
    #[serde(default)]
    payload: Option<serde_json::Value>,
}

/// Retain only the declared Case Stop-selection profile. Digest-only inputs keep their wire shape.
#[implements("FR-1593-AC-3")]
fn retained_payload(owner: &str, value: &serde_json::Value) -> Option<serde_json::Value> {
    if owner != "Case" {
        return None;
    }
    let cut: divergence::StopCut = serde_json::from_value(value.clone()).ok()?;
    serde_json::to_value(cut).ok()
}

fn delivery_subject(value: &serde_json::Value) -> bool {
    use crate::plan::authority::delivery::{Input, OwnerRequest, effect::Dispatch};

    serde_json::from_value::<(Original, Input)>(value.clone()).is_ok()
        || serde_json::from_value::<Dispatch>(value.clone()).is_ok()
        || serde_json::from_value::<OwnerRequest>(value.clone()).is_ok()
}

/// Operator-managed principal keys authorize only their own named source.
/// External delivery answers require the typed delivery request and that port's principal.
#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(crate) fn publish(name: &str, input: &str) -> Result<(), Hold> {
    let publication: Publication = serde_json::from_str(input).map_err(|_| Hold::Conflict)?;
    let owner = publication.owner.as_str();
    let scoped_delivery = publication.payload.is_some()
        && crate::program_store::COORDINATION_OWNERS.contains(&owner)
        && owner != "Controller"
        && (delivery_subject(&publication.subject)
            || serde_json::from_value::<super::super::outcomes::Command>(
                publication.subject.clone(),
            )
            .is_ok_and(|command| super::super::outcomes::publication(owner, &command))
            || owner == "Relay"
                && serde_json::from_value::<super::super::outcomes::ReadScope>(
                    publication.subject.clone(),
                )
                .is_ok_and(|scope| scope.program == name)
            || matches!(owner, "Planner" | "Case" | "Custody")
                && super::super::governing::is_admission_order(&publication.subject)
            || super::super::intake::publication(owner, name, &publication.subject));
    if publication.payload.is_some() && !scoped_delivery {
        return Err(Hold::Refused("delivery evidence subject"));
    }
    if !scoped_delivery
        && !matches!(
            owner,
            "Controller" | "Operator" | "Planner" | "Case" | "Resource" | "Declaration"
        )
    {
        return Err(Hold::Refused("external port"));
    }
    let caller =
        program_registry::caller_address().map_err(|_| Hold::Unverified("relay caller"))?;
    let mut db = program_registry::connect().map_err(|_| Hold::Stale)?;
    let p = program_registry::fetch(&mut db, name).map_err(|_| Hold::Stale)?;
    let now = crate::work_scope::now_ms();
    if p.revision() != publication.revision
        || publication.valid_until <= now
        || caller.trim().is_empty()
        || owner == "Planner" && p.scope().planner.as_ref() != Some(&caller)
    {
        return Err(Hold::Stale);
    }
    if owner == "Operator"
        && publication
            .subject
            .get(1)
            .and_then(|value| value.get("owner"))
            .and_then(|value| value.as_str())
            .is_some_and(|v| v != caller)
    {
        return Err(Hold::Refused("named program owner"));
    }
    let raw = if owner == "Controller" {
        let envelope: Envelope =
            serde_json::from_value(publication.subject).map_err(|_| Hold::Conflict)?;
        if !envelope.original.valid() {
            return Err(Hold::Conflict);
        }
        serde_json::to_string(&envelope)
    } else {
        let (subject, payload, publisher) = if scoped_delivery {
            let payload = publication.payload.ok_or(Hold::Conflict)?;
            if serde_json::to_vec(&payload)
                .map_err(|_| Hold::Conflict)?
                .len()
                > 64 * 1024
            {
                return Err(Hold::Refused("delivery evidence payload bound"));
            }
            (
                canonical(&publication.subject)?,
                Some(payload),
                Some(caller.clone()),
            )
        } else {
            let payload = retained_payload(owner, &publication.subject);
            (
                canonical(payload.as_ref().unwrap_or(&publication.subject))?,
                payload,
                None,
            )
        };
        let reservation = Reservation {
            operation: if scoped_delivery {
                journal::key(
                    owner,
                    &(&caller, name, publication.revision, &subject, &payload),
                )?
            } else {
                journal::key(owner, &(&caller, name, publication.revision, &subject))?
            },
            activation: activation(&p)?,
            revision: publication.revision,
            valid_from: now,
            valid_until: publication.valid_until,
            subject,
            payload,
            publisher,
        };
        serde_json::to_string(&reservation)
    }
    .map_err(|_| Hold::Conflict)?;
    db.publish_coordination_source(
        name,
        p.revision(),
        owner,
        &caller,
        &raw,
        publication.previous.as_deref(),
    )
    .map_err(|_| Hold::Unverified("current delegated owner and original"))
}

/// Use the installed ingress on the given set of authenticated owner ports.
pub(in crate::plan::authority) fn delivery_with(
    journal: &mut Journal<'_>,
    id: &str,
    machines: &[super::super::delivery::Machine],
    tracker_case: Option<(&str, &str)>,
    ports: &mut (impl PermissionOwner + NativeExecutor),
) -> Result<(), Hold> {
    let envelope = controller(journal)?;
    if envelope.original.id != id
        && format!("{}:{}", envelope.original.issuer, envelope.original.id) != id
    {
        return Err(Hold::Conflict);
    }
    if !delivery_route::matches(journal, &envelope.command, machines, tracker_case) {
        return Err(Hold::Refused(
            "delivery original is outside the requested route",
        ));
    }
    apply_with_ports(journal, id, Some(&envelope.original), |_| None, ports)
}

#[cfg(test)]
pub(in crate::plan::authority) fn stage_delivery(
    db: &mut crate::program_store::MemoryStore,
    operation: &Original,
    input: super::super::delivery::Input,
) {
    stage(db, operation, Command::Delivery(Box::new(input)));
}

#[cfg(test)]
pub(in crate::plan::authority) fn stage_delivery_dispatch(
    db: &mut crate::program_store::MemoryStore,
    operation: &Original,
    input: super::super::delivery::effect::Dispatch,
) {
    stage(db, operation, Command::DeliveryDispatch(Box::new(input)));
}

#[cfg(test)]
pub(in crate::plan::authority) fn stage_owner_request(
    db: &mut crate::program_store::MemoryStore,
    operation: &Original,
    decision: Original,
    request: Original,
) {
    stage(
        db,
        operation,
        Command::DeliveryOwnerRequest { decision, request },
    );
}
