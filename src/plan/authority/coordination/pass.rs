// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M07. Replay validates each predecessor and recomputes the result.
use super::*;
use crate::program_store::ProgramStore;
use ix_trace_rs::implements;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Holder {
    coordinator: String,
    session: String,
    generation: u64,
    authority: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wait {
    registration: Original,
    case: Original,
    epoch: u64,
    generation: u64,
    resume: Original,
    coverage: BTreeSet<String>,
    clock: String,
    deadline: i64,
    custody: Option<(Original, Original, Original)>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Phase {
    Opened,
    Working,
    Waiting(Box<Wait>),
    Settled,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pass {
    id: Original,
    revision: u64,
    holder: Holder,
    phase: Phase,
    obligations: BTreeSet<String>,
    retired: Option<Original>,
    paused: Option<Original>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum End {
    Resume {
        observation: Original,
        custody: Option<(Original, Original, Original)>,
    },
    Withdrawal,
    Lost,
    Expired,
    Failed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Action {
    Create,
    Begin {
        observation: Original,
        obligations: BTreeSet<String>,
        plan: Original,
    },
    Progress {
        receipts: BTreeMap<String, Original>,
    },
    Wait {
        registration: Wait,
        clock: String,
        now: i64,
    },
    End {
        wait: Original,
        generation: u64,
        receipt: Original,
        reason: End,
        current_cut: Option<Original>,
    },
    Rebind {
        original: Box<Wait>,
        next: Wait,
        receipt: Original,
        now: i64,
    },
    Settle {
        obligations_cut: Original,
        dispositions: BTreeMap<String, Original>,
        staffing: Original,
        no_resume: Original,
        retirement: Option<Original>,
    },
    Pause(Original),
    Retire(Original),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pass: Original,
    expected: u64,
    holder: Holder,
    action: Action,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Move {
    request: Request,
    next: Pass,
    event: Option<String>,
}

fn valid_coverage(wait: &Wait, p: &Pass, now: i64) -> bool {
    wait.case == p.id
        && wait.epoch > 0
        && wait.registration.valid()
        && wait.registration.issuer == "E122"
        && wait.resume.valid()
        && !wait.clock.is_empty()
        && wait.deadline > now
        && wait.coverage == p.obligations
        && wait.custody.as_ref().is_none_or(|(claim, key, accepted)| {
            claim.valid() && key.valid() && accepted.valid() && accepted.issuer == "E376"
        })
}

fn end(wait: &Wait, receipt: &Original, reason: &End) -> bool {
    receipt.valid()
        && match reason {
            End::Resume {
                observation,
                custody,
            } => {
                receipt.issuer == "E126" && observation == &wait.resume && custody == &wait.custody
            }
            End::Withdrawal | End::Lost | End::Expired | End::Failed => receipt.issuer == "E127",
        }
}

#[implements("FR-054-AC-28")]
fn advance(p: &mut Pass, request: &Request) -> Result<Option<&'static str>, Hold> {
    if p.id != request.pass || p.revision != request.expected || p.phase == Phase::Settled {
        return Err(Hold::Stale);
    }
    if !matches!(request.action, Action::Rebind { .. }) && p.holder != request.holder {
        return Err(Hold::Unverified("M07 current coordinator generation"));
    }
    let event = match (&p.phase, &request.action) {
        (
            Phase::Opened,
            Action::Begin {
                observation,
                obligations,
                plan,
            },
        ) if p.retired.is_none()
            && p.paused.is_none()
            && observation.valid()
            && observation.issuer == "E059"
            && plan.valid()
            && plan.issuer == "M04"
            && obligations.iter().all(|id| !id.trim().is_empty()) =>
        {
            p.obligations.clone_from(obligations);
            p.phase = Phase::Working;
            Some("E051")
        }
        (Phase::Working, Action::Progress { receipts })
            if !receipts.is_empty()
                && receipts
                    .iter()
                    .all(|(k, v)| p.obligations.contains(k) && v.valid()) =>
        {
            p.obligations.retain(|k| !receipts.contains_key(k));
            Some("E052")
        }
        (
            Phase::Working,
            Action::Wait {
                registration,
                clock,
                now,
            },
        ) if registration.generation == p.holder.generation
            && registration.clock == *clock
            && valid_coverage(registration, p, *now) =>
        {
            p.phase = Phase::Waiting(Box::new(registration.clone()));
            Some("E053")
        }
        (
            Phase::Waiting(wait),
            Action::End {
                wait: id,
                generation,
                receipt,
                reason,
                current_cut,
            },
        ) if wait.registration == *id
            && wait.generation == *generation
            && end(wait, receipt, reason) =>
        {
            p.phase = Phase::Working;
            current_cut
                .as_ref()
                .filter(|cut| cut.valid() && cut.issuer == "E059")
                .map(|_| "E054")
        }
        (
            Phase::Waiting(wait),
            Action::Rebind {
                original,
                next,
                receipt,
                now,
            },
        ) if original == wait
            && request.holder.coordinator == p.holder.coordinator
            && request.holder.generation > wait.generation
            && receipt.valid()
            && receipt.issuer == "E377"
            && valid_coverage(next, p, *now) =>
        {
            let mut expected = wait.as_ref().clone();
            expected.generation = request.holder.generation;
            if *next != expected {
                return Err(Hold::Conflict);
            }
            p.holder.clone_from(&request.holder);
            p.phase = Phase::Waiting(Box::new(next.clone()));
            None
        }
        (
            Phase::Working,
            Action::Settle {
                obligations_cut,
                dispositions,
                staffing,
                no_resume,
                retirement,
            },
        ) if obligations_cut.valid()
            && obligations_cut.issuer == "M08"
            && dispositions.keys().eq(p.obligations.iter())
            && dispositions.values().all(Original::valid)
            && staffing.valid()
            && staffing.issuer == "M12"
            && no_resume.valid()
            && no_resume.issuer == "M24"
            && p.retired == *retirement =>
        {
            p.obligations.clear();
            p.phase = Phase::Settled;
            Some("E055")
        }
        (_, Action::Pause(original)) if original.valid() && original.issuer == "E024" => {
            p.paused = Some(original.clone());
            None
        }
        (_, Action::Retire(original)) if original.valid() && original.issuer == "E025" => {
            p.retired = Some(original.clone());
            if p.phase == Phase::Opened {
                p.phase = Phase::Working;
            }
            None
        }
        _ => return Err(Hold::Unverified("M07 guard or evidence coverage")),
    };
    p.revision = p.revision.checked_add(1).ok_or(Hold::Stale)?;
    Ok(event)
}

#[implements("FR-054-AC-28")]
fn reduce(prior: Option<Pass>, request: &Request, coordinator: &str) -> Result<Move, Hold> {
    let holder = &request.holder;
    if holder.coordinator != coordinator
        || holder.generation == 0
        || holder.session.trim().is_empty()
        || !holder.authority.valid()
        || !request.pass.valid()
        || request.pass.issuer != "E050"
    {
        return Err(Hold::Unverified("coordinator binding"));
    }
    let (next, event) = if request.action == Action::Create {
        if request.expected != 0
            || prior.is_some_and(|p| p.phase != Phase::Settled || p.id == request.pass)
        {
            return Err(Hold::Conflict);
        }
        (
            Pass {
                id: request.pass.clone(),
                revision: 1,
                holder: holder.clone(),
                phase: Phase::Opened,
                obligations: BTreeSet::new(),
                retired: None,
                paused: None,
            },
            None,
        )
    } else {
        let mut p = prior.ok_or(Hold::Stale)?;
        let event = advance(&mut p, request)?;
        (p, event.map(String::from))
    };
    Ok(Move {
        request: request.clone(),
        next,
        event,
    })
}

#[implements("FR-054-AC-28")]
fn recover(j: &Journal<'_>) -> Result<Option<Pass>, Hold> {
    let id = activation(&j.program)?;
    let coordinator = j
        .program
        .scope()
        .coordinator
        .as_deref()
        .ok_or(Hold::Unverified("coordinator"))?;
    let mut current = None;
    let mut seen = BTreeSet::new();
    for (_, record) in records(&j.rows) {
        if record.activation != id {
            return Err(Hold::Conflict);
        }
        if let Movement::Program(control) = &record.movement
            && let Some(p) = &mut current
        {
            let p: &mut Pass = p;
            if p.phase != Phase::Settled {
                match control.action.as_str() {
                    "retire" => {
                        p.retired = Some(control.event()?);
                        if p.phase == Phase::Opened {
                            p.phase = Phase::Working
                        }
                    }
                    "pause" | "complete" => p.paused = Some(control.event()?),
                    "resume" => p.paused = None,
                    _ => return Err(Hold::Conflict),
                }
                p.revision = p.revision.checked_add(1).ok_or(Hold::Stale)?;
            }
        }
        let Movement::Pass(movement) = &record.movement else {
            continue;
        };
        if movement.request.action == Action::Create && !seen.insert(&movement.request.pass) {
            return Err(Hold::Conflict);
        }
        if reduce(current, &movement.request, coordinator)? != **movement {
            return Err(Hold::Conflict);
        }
        current = Some(movement.next.clone());
    }
    Ok(current)
}

#[implements("FR-054-AC-28")]
pub(super) fn accept(
    j: &mut Journal<'_>,
    op: &Original,
    request: &Request,
    published: impl FnOnce(&str) -> Option<crate::coordinator::Report>,
) -> Result<(), Hold> {
    if j.get(op, "coordination.v1").is_some() {
        return apply(j, op, request).map(drop);
    }
    if matches!(request.action, Action::Pause(_) | Action::Retire(_))
        || (j.phase != "Active"
            && !matches!(
                request.action,
                Action::Settle { .. } | Action::End { .. } | Action::Progress { .. }
            ))
    {
        return Err(Hold::Refused("M03 intake closed"));
    }
    let subject = (op, request);
    ingress::require(j, "Seat", &subject)?;
    match &request.action {
        Action::Begin {
            plan,
            obligations,
            observation,
        } => {
            let report =
                published(j.program.name()).ok_or(Hold::Unverified("sealed M08 observation"))?;
            let originals = j
                .program
                .scope()
                .originals
                .as_ref()
                .ok_or(Hold::Unverified("M04 governing publication"))?;
            if originals.finished()
                || originals.governing_id() != plan.id
                || report.coordinator != request.holder.coordinator
                || report
                    .binding
                    .as_ref()
                    .is_none_or(|b| b.session_id != request.holder.session)
                || journal::key("E059", &report)? != *observation
                || report
                    .findings
                    .iter()
                    .map(|f| f.id.clone())
                    .collect::<BTreeSet<_>>()
                    != *obligations
            {
                return Err(Hold::Stale);
            }
        }
        Action::Settle {
            obligations_cut, ..
        } => {
            ingress::require(j, "Runtime", &subject)?;
            ingress::require(j, "Custody", &subject)?;
            assignment::settled(&j.rows)?;
            let report =
                published(j.program.name()).ok_or(Hold::Unverified("M08 settlement coverage"))?;
            if *obligations_cut != obligation_cut(&report)?
                || report
                    .binding
                    .as_ref()
                    .is_none_or(|b| b.session_id != request.holder.session)
                || !report.evidence_complete
                || !report.inventory.evidence_complete
                || !report.findings.is_empty()
                || !matches!(
                    report.result,
                    crate::coordinator::ResultKind::Clear
                        | crate::coordinator::ResultKind::NoReadyWork
                )
            {
                return Err(Hold::Unverified("M07 open obligations"));
            }
        }
        Action::Wait { registration, .. }
        | Action::Rebind {
            next: registration, ..
        } => {
            ingress::require(j, "Runtime", &subject)?;
            if registration.custody.is_some() {
                ingress::require(j, "Relay", &subject)?;
            }
        }
        Action::End { .. } => {
            ingress::require(j, "Runtime", &subject)?;
            if recover(j)?
                .is_some_and(|p| matches!(p.phase,Phase::Waiting(w) if w.custody.is_some()))
            {
                ingress::require(j, "Relay", &subject)?;
            }
        }
        Action::Progress { .. } => {
            ingress::require(j, "Case", &subject)?;
        }
        Action::Pause(_) | Action::Retire(_) => {
            ingress::require(j, "Operator", &subject)?;
        }
        Action::Create => {}
    }
    apply(j, op, request).map(drop)
}

#[implements("FR-054-AC-28")]
fn apply(j: &mut Journal<'_>, op: &Original, request: &Request) -> Result<Pass, Hold> {
    if let Some((_, record)) = records(&j.rows).find(|(id, _)| *id == op) {
        let Movement::Pass(movement) = &record.movement else {
            return Err(Hold::Conflict);
        };
        return if movement.request == *request {
            Ok(movement.next.clone())
        } else {
            Err(Hold::Conflict)
        };
    }
    let prior = recover(j)?;
    let coordinator = j
        .program
        .scope()
        .coordinator
        .as_deref()
        .ok_or(Hold::Stale)?;
    if let Some(current) = &prior
        && request.action == Action::Create
        && current.phase != Phase::Settled
    {
        return if request.holder == current.holder
            && request.expected == 0
            && request.pass.valid()
            && request.pass.issuer == "E050"
        {
            Ok(current.clone())
        } else {
            Err(Hold::Conflict)
        };
    }
    let movement = reduce(prior, request, coordinator)?;
    let next = movement.next.clone();
    commit(j, op, Movement::Pass(Box::new(movement)))?;
    Ok(next)
}

#[implements("FR-054-AC-28")]
pub(super) fn working(j: &Journal<'_>, actor: &str) -> Result<(Original, u64, Original), Hold> {
    let p = recover(j)?.ok_or(Hold::Unverified("M07 original pass"))?;
    if p.phase != Phase::Working
        || p.retired.is_some()
        || p.paused.is_some()
        || p.holder.coordinator != actor
        || j.program.scope().coordinator.as_deref() != Some(actor)
    {
        return Err(Hold::Refused("M07 working coordinator"));
    }
    Ok((p.id, p.revision, p.holder.authority))
}

// The cache generation and collection timestamp change on every refresh.
// Compare the exact obligations, membership, assignments and native binding
// on that new cut, then independently requalify the current holder generation.
fn obligation_cut(report: &crate::coordinator::Report) -> Result<Original, Hold> {
    let bindings = report
        .lanes
        .iter()
        .map(|lane| (&lane.lane, &lane.scope, &lane.pause, lane.class))
        .collect::<Vec<_>>();
    journal::key(
        "M08",
        &(
            &report.program,
            &report.coordinator,
            &report.scope_revision,
            &report.binding.as_ref().map(|b| (&b.session_id, &b.pane)),
            bindings,
            &report.inventory.ready,
            &report.inventory.member_tickets,
            &report.inventory.actionable_tickets,
            &report.inventory.open_tickets,
            &report.findings,
        ),
    )
}
#[implements("FR-054-AC-28")]
pub(crate) fn stop_permitted(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    session: &str,
    report: &crate::coordinator::Report,
) -> Result<bool, Hold> {
    let mut j = Journal::recover(store, p)?;
    let pass = recover(&j)?.ok_or(Hold::Stale)?;
    let fresh = obligation_cut(report)?;
    let same_cut=records(&j.rows).rev().find_map(|(_,r)|match &r.movement{
        Movement::Pass(m)=>Some(matches!(&m.request.action,Action::Settle{obligations_cut,..} if *obligations_cut==fresh)),_=>None
    })==Some(true);
    if !same_cut
        || pass.phase != Phase::Settled
        || pass.holder.session != session
        || pass.holder.coordinator != report.coordinator
        || report
            .binding
            .as_ref()
            .is_none_or(|b| b.session_id != session)
        || report.generation.is_none()
        || !report.evidence_complete
        || !report.inventory.evidence_complete
        || !report.findings.is_empty()
        || !matches!(
            report.result,
            crate::coordinator::ResultKind::Clear | crate::coordinator::ResultKind::NoReadyWork
        )
    {
        return Ok(false);
    }
    assignment::settled(&j.rows)?;
    ingress::require(&mut j, "Seat", &pass.holder)?;
    Ok(true)
}

#[cfg(test)]
pub(crate) fn settled(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    session: &str,
) -> Result<bool, Hold> {
    let j = Journal::open(store, p)?;
    Ok(recover(&j)?
        .is_some_and(|pass| pass.phase == Phase::Settled && pass.holder.session == session))
}

#[cfg(test)]
pub(super) fn start_fixture(j: &mut Journal<'_>) -> Result<(), Hold> {
    let pass = journal::key("E050", &j.program.name())?;
    let holder = Holder {
        coordinator: j.program.scope().coordinator.clone().unwrap(),
        session: "coordinator".into(),
        generation: 1,
        authority: journal::key("M27", &pass)?,
    };
    apply(
        j,
        &pass,
        &Request {
            pass: pass.clone(),
            expected: 0,
            holder: holder.clone(),
            action: Action::Create,
        },
    )?;
    let plan = Original {
        issuer: "M04".into(),
        id: j
            .program
            .scope()
            .originals
            .as_ref()
            .unwrap()
            .governing_id()
            .into(),
    };
    apply(
        j,
        &journal::key("Begin", &pass)?,
        &Request {
            pass: pass.clone(),
            expected: 1,
            holder,
            action: Action::Begin {
                observation: journal::key("E059", &pass)?,
                obligations: ["assignment".into()].into(),
                plan,
            },
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_registry::fetch;
    use ix_trace_rs::trace;

    fn key(issuer: &str) -> Original {
        journal::key(issuer, &issuer).unwrap()
    }

    fn drive(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        request: &Request,
        report: &crate::coordinator::Report,
    ) -> Pass {
        let op = journal::key("M07", request).unwrap();
        ingress::stage(db, &op, ingress::Command::Pass(Box::new(request.clone())));
        ingress::witness(
            db,
            name,
            &["Seat", "Runtime", "Relay", "Custody"],
            &(&op, request),
        );
        let p = fetch(db, name).unwrap();
        let mut j = Journal::recover(db, &p).unwrap();
        ingress::apply_with(&mut j, &op.id, |program| {
            (program == name).then(|| report.clone())
        })
        .unwrap();
        recover(&j).unwrap().unwrap()
    }

    #[test]
    #[trace("FR-054-AC-28", "FR-055-AC-29", "FR-055-AC-19")]
    fn published_pass_rebind_loss_retirement_and_current_stop_cut() {
        let (mut db, p) = crate::plan::authority::governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let name = p.name();
        let mut report = crate::coordinator::tests::published_pass_fixture(p.scope());
        let mut req = create(&p);
        assert_eq!(drive(&mut db, name, &req, &report).phase, Phase::Opened);
        req.expected = 1;
        req.action = Action::Begin {
            observation: journal::key("E059", &report).unwrap(),
            plan: Original {
                issuer: "M04".into(),
                id: p.scope().originals.as_ref().unwrap().governing_id().into(),
            },
            obligations: BTreeSet::new(),
        };
        assert_eq!(drive(&mut db, name, &req, &report).phase, Phase::Working);
        let wait = Wait {
            registration: key("E122"),
            case: req.pass.clone(),
            epoch: 1,
            generation: 1,
            resume: key("wake"),
            coverage: BTreeSet::new(),
            clock: "runtime".into(),
            deadline: 100,
            custody: Some((key("claim"), key("delivery"), key("E376"))),
        };
        req.expected = 2;
        req.action = Action::Wait {
            registration: wait.clone(),
            clock: "runtime".into(),
            now: 90,
        };
        assert_eq!(
            drive(&mut db, name, &req, &report).phase,
            Phase::Waiting(Box::new(wait.clone()))
        );
        req.expected = 3;
        req.holder.generation = 2;
        let next = Wait {
            generation: 2,
            ..wait.clone()
        };
        req.action = Action::Rebind {
            original: Box::new(wait),
            next: next.clone(),
            receipt: key("E377"),
            now: 91,
        };
        assert_eq!(
            drive(&mut db, name, &req, &report).phase,
            Phase::Waiting(Box::new(next.clone()))
        );
        req.expected = 4;
        req.action = Action::End {
            wait: next.registration,
            generation: 2,
            receipt: key("E127"),
            reason: End::Lost,
            current_cut: None,
        };
        assert_eq!(drive(&mut db, name, &req, &report).phase, Phase::Working);
        let current = fetch(&mut db, name).unwrap();
        let control = ProgramControl {
            revision: current.revision(),
            owner: "operator".into(),
            source: "Active".into(),
            action: "retire".into(),
            reason: "finish".into(),
            custody: Some(key("M49")),
            dispositions: current
                .scope()
                .plan
                .changes
                .iter()
                .filter(|c| !c.status.ended)
                .map(|c| (c.ticket.clone(), journal::key("E048", &c.ticket).unwrap()))
                .collect(),
        };
        let op = control.event().unwrap();
        ingress::stage(&mut db, &op, ingress::Command::Program(control.clone()));
        ingress::witness(
            &mut db,
            name,
            &["Case", "Custody", "Operator"],
            &(&op, &control),
        );
        ingress::apply(&mut Journal::recover(&mut db, &current).unwrap(), &op.id).unwrap();
        let retired = fetch(&mut db, name).unwrap();
        let pass = recover(&Journal::recover(&mut db, &retired).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(pass.retired.as_ref(), Some(&op));
        assert_eq!(pass.revision, 6);
        req.expected = 6;
        req.action = Action::Settle {
            obligations_cut: obligation_cut(&report).unwrap(),
            dispositions: BTreeMap::new(),
            staffing: key("M12"),
            no_resume: key("M24"),
            retirement: Some(op),
        };
        assert_eq!(drive(&mut db, name, &req, &report).phase, Phase::Settled);
        let settled = fetch(&mut db, name).unwrap();
        ingress::witness(&mut db, name, &["Seat"], &req.holder);
        assert_eq!(
            stop_permitted(&mut db, &settled, "native", &report),
            Ok(true)
        );
        report.inventory.ready.push("new-duty".into());
        assert_eq!(
            stop_permitted(&mut db, &settled, "native", &report),
            Ok(false)
        );
    }
    fn create(p: &ProgramDefinition) -> Request {
        Request {
            pass: key("E050"),
            expected: 0,
            holder: Holder {
                coordinator: p.scope().coordinator.clone().unwrap(),
                session: "native".into(),
                generation: 1,
                authority: key("M27"),
            },
            action: Action::Create,
        }
    }

    fn begin(request: &Request) -> Request {
        Request {
            expected: 1,
            action: Action::Begin {
                observation: key("E059"),
                plan: key("M04"),
                obligations: ["assignment".into()].into(),
            },
            ..request.clone()
        }
    }

    #[test]
    #[trace("FR-054-AC-28", "FR-055-AC-29")]
    fn create_through_current_seat_original_and_refuse_a_foreign_generation() {
        let (mut db, p) = enrolled();
        let mut request = create(&p);
        let op = key("E050");
        ingress::stage(
            &mut db,
            &op,
            ingress::Command::Pass(Box::new(request.clone())),
        );
        assert!(ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).is_err());
        ingress::witness(&mut db, p.name(), &["Seat"], &(&op, &request));
        db.lose_owner_reply = true;
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        let read = fetch(&mut db, p.name()).unwrap();
        assert_eq!(read.revision(), p.revision() + 1);
        ingress::apply(&mut Journal::open(&mut db, &read).unwrap(), &op.id).unwrap();
        request.holder.generation += 1;
        ingress::stage(&mut db, &op, ingress::Command::Pass(Box::new(request)));
        assert_eq!(
            ingress::apply(&mut Journal::open(&mut db, &read).unwrap(), &op.id),
            Err(Hold::Conflict)
        );
    }
    #[test]
    #[trace("FR-054-AC-28", "FR-055-AC-29")]
    fn original_pass_survives_reply_loss_and_cannot_be_created_twice() {
        let (mut db, p) = enrolled();
        let request = create(&p);
        db.lose_owner_reply = true;
        let opened = apply(
            &mut Journal::open(&mut db, &p).unwrap(),
            &key("open"),
            &request,
        )
        .unwrap();
        assert_eq!(opened.phase, Phase::Opened);
        let p = fetch(&mut db, p.name()).unwrap();
        db.lose_owner_reply = true;
        let mut j = Journal::open(&mut db, &p).unwrap();
        assert_eq!(apply(&mut j, &key("open"), &request), Ok(opened.clone()));
        let other = Request {
            pass: journal::key("E050", &"other").unwrap(),
            ..request.clone()
        };
        assert_eq!(apply(&mut j, &key("competing"), &other), Ok(opened));
        assert_eq!(apply(&mut j, &key("open"), &other), Err(Hold::Conflict));
        let working = apply(&mut j, &key("begin"), &begin(&request)).unwrap();
        assert_eq!(working.phase, Phase::Working);
        let p = fetch(&mut db, p.name()).unwrap();
        let mut j = Journal::open(&mut db, &p).unwrap();
        assert_eq!(recover(&j), Ok(Some(working.clone())));
        assert_eq!(apply(&mut j, &key("begin"), &begin(&request)), Ok(working));
        assert_eq!(records(&j.rows).count(), 2);
        assert!(!settled(&mut db, &p, "native").unwrap());
    }

    #[test]
    #[trace("FR-055-AC-28")]
    fn first_and_later_writes_require_the_complete_current_reader_set() {
        let (mut db, p) = enrolled();
        let request = create(&p);
        let raw = db.enrollments.remove(p.name()).unwrap();
        assert!(matches!(
            apply(
                &mut Journal::open(&mut db, &p).unwrap(),
                &key("open"),
                &request
            ),
            Err(Hold::Unverified(_))
        ));
        db.enrollments.insert(p.name().into(), raw.clone());
        apply(
            &mut Journal::open(&mut db, &p).unwrap(),
            &key("open"),
            &request,
        )
        .unwrap();
        let p = fetch(&mut db, p.name()).unwrap();
        for i in 0..5 {
            let mut config: Deployment = serde_json::from_str(&raw).unwrap();
            match i {
                0 => config.revoked = true,
                1 => config.confirmed.clear(),
                2 => config.confirmed.get_mut("board").unwrap().codecs.clear(),
                3 => config.activation.clear(),
                _ => config.confirmed.get_mut("board").unwrap().release = "r0".into(),
            }
            db.enrollments
                .insert(p.name().into(), serde_json::to_string(&config).unwrap());
            assert_eq!(
                apply(
                    &mut Journal::open(&mut db, &p).unwrap(),
                    &key("begin"),
                    &begin(&request)
                ),
                Err(Hold::Unverified("installed coordination readers"))
            );
            assert_eq!(fetch(&mut db, p.name()).unwrap().revision(), p.revision());
        }
    }

    #[test]
    #[trace("FR-054-AC-28")]
    fn wait_requires_complete_coverage_and_relay_resume_joins_original_custody() {
        let (mut db, p) = enrolled();
        let req = create(&p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        apply(&mut j, &key("open"), &req).unwrap();
        apply(&mut j, &key("begin"), &begin(&req)).unwrap();
        let mut wait = Wait {
            registration: key("E122"),
            case: req.pass.clone(),
            epoch: 3,
            generation: 1,
            resume: key("wake"),
            coverage: BTreeSet::new(),
            clock: "runtime".into(),
            deadline: 100,
            custody: Some((key("claim"), key("delivery"), key("E376"))),
        };
        let register = |w: Wait| Request {
            expected: 2,
            action: Action::Wait {
                registration: w,
                clock: "runtime".into(),
                now: 90,
            },
            ..req.clone()
        };
        assert!(matches!(
            apply(&mut j, &key("register"), &register(wait.clone())),
            Err(Hold::Unverified(_))
        ));
        wait.coverage.insert("assignment".into());
        assert_eq!(
            apply(&mut j, &key("register"), &register(wait.clone()))
                .unwrap()
                .phase,
            Phase::Waiting(Box::new(wait.clone()))
        );
        let resume = |custody| Request {
            expected: 3,
            action: Action::End {
                wait: wait.registration.clone(),
                generation: 1,
                receipt: key("E126"),
                reason: End::Resume {
                    observation: wait.resume.clone(),
                    custody,
                },
                current_cut: None,
            },
            ..req.clone()
        };
        assert!(matches!(
            apply(&mut j, &key("resume"), &resume(None)),
            Err(Hold::Unverified(_))
        ));
        assert_eq!(
            apply(&mut j, &key("resume"), &resume(wait.custody.clone()))
                .unwrap()
                .phase,
            Phase::Working
        );
        let settle = |dispositions| Request {
            expected: 4,
            action: Action::Settle {
                dispositions,
                staffing: key("M12"),
                no_resume: key("M24"),
                retirement: None,
                obligations_cut: key("M08"),
            },
            ..req.clone()
        };
        assert!(matches!(
            apply(&mut j, &key("settle"), &settle(BTreeMap::new())),
            Err(Hold::Unverified(_))
        ));
        assert_eq!(
            apply(
                &mut j,
                &key("settle"),
                &settle([("assignment".into(), key("disposition"))].into())
            )
            .unwrap()
            .phase,
            Phase::Settled
        );
        let p = fetch(&mut db, p.name()).unwrap();
        assert_eq!(settled(&mut db, &p, "native"), Ok(true));
    }

    #[test]
    #[ignore = "run only in the disposable private Redis network"]
    #[trace("FR-054-AC-28", "FR-055-AC-28", "FR-055-AC-29")]
    fn redis_original_contention_and_revocation() {
        use crate::{
            factory::{event::Event, log::candidate},
            program_store::RelayStore,
        };
        use redis::Commands;
        use std::time::Duration;
        assert_eq!(std::env::var("SWM1644_DISPOSABLE").as_deref(), Ok("yes"));
        const URL: &str = "redis://swm1644-redis:6379/";
        const PREFIX: &str = "swm1644:";
        let open = || RelayStore::open(URL, PREFIX, Duration::from_secs(3)).unwrap();
        let (mut seed, p) = enrolled();
        let mut primary = open();
        let mut competitor = open();
        let name = p.name();
        let mut connection = redis::Client::open(URL).unwrap().get_connection().unwrap();
        let readers = format!("{PREFIX}board:readers:{name}");
        let enrollment = seed.enrollments.remove(name).unwrap();
        let proposed = format!("{PREFIX}board:deployment:{name}");
        let _: () = connection.set(&proposed, &enrollment).unwrap();

        let body = p.scope().to_body().unwrap();
        for revision in 0..p.revision() {
            primary
                .put(name, (revision != 0).then_some(revision), &body, "Board")
                .unwrap();
        }
        let active = activation(&p).unwrap();
        let proposal: Deployment = serde_json::from_str(&enrollment).unwrap();
        let _: () = connection
            .set(
                format!("{PREFIX}board:installed:{name}"),
                serde_json::to_string(&proposal.installed).unwrap(),
            )
            .unwrap();
        assert!(
            primary
                .install_readers(name, p.revision(), |prior, raw| verify_enrollment(
                    name,
                    &active,
                    &proposal.operator.id,
                    prior,
                    raw
                ))
                .is_err()
        );
        let _: () = connection
            .set(format!("{PREFIX}board:bootstrap:v1"), &proposal.operator.id)
            .unwrap();
        primary
            .install_readers(name, p.revision(), |prior, raw| {
                verify_enrollment(name, &active, &proposal.operator.id, prior, raw)
            })
            .unwrap();
        let events = seed
            .event_lines(name)
            .unwrap()
            .iter()
            .map(|line| {
                let event = Event::parse(line).unwrap();
                candidate(&event.fact, event.observed_time).unwrap()
            })
            .collect::<Vec<_>>();
        primary.append_events(name, &events, Some(0)).unwrap();
        let request = create(&p);
        primary.lose_coordination_reply = true;
        let mut a = Journal::open(&mut primary, &p).unwrap();
        let mut b = Journal::open(&mut competitor, &p).unwrap();
        a.pin().unwrap();
        b.pin().unwrap();
        let opened = apply(&mut a, &key("create"), &request).unwrap();
        assert_eq!(opened.phase, Phase::Opened);
        assert!(
            apply(
                &mut b,
                &key("race"),
                &Request {
                    pass: journal::key("E050", &"other").unwrap(),
                    ..request.clone()
                }
            )
            .is_err()
        );
        let p = a.program.clone();
        drop(a);
        drop(b);
        let mut j = Journal::open(&mut competitor, &p).unwrap();
        assert_eq!(recover(&j), Ok(Some(opened)));
        j.pin().unwrap();
        let mut changed: Deployment = serde_json::from_str(&enrollment).unwrap();
        changed.revoked = true;
        changed.revision = 2;
        let _: () = connection
            .set(&readers, serde_json::to_string(&changed).unwrap())
            .unwrap();
        assert!(apply(&mut j, &key("begin"), &begin(&request)).is_err());
        assert_eq!(fetch(&mut primary, name).unwrap().revision(), p.revision());
        changed.revoked = false;
        changed.revision = 3;
        let _: () = connection
            .set(&proposed, serde_json::to_string(&changed).unwrap())
            .unwrap();
        let _: () = connection
            .set(&readers, serde_json::to_string(&changed).unwrap())
            .unwrap();
        primary.lose_coordination_reply = true;
        let mut j = Journal::open(&mut primary, &p).unwrap();
        let pass = apply(&mut j, &key("begin"), &begin(&request)).unwrap();
        let p = j.program.clone();
        let mut restarted = open();
        let mut j = Journal::open(&mut restarted, &p).unwrap();
        assert_eq!(apply(&mut j, &key("begin"), &begin(&request)), Ok(pass));
        assert_eq!(records(&j.rows).count(), 2);
        let _: () = connection.del(format!("{PREFIX}board:custody:v1")).unwrap();
        assert!(
            restarted
                .install_readers(name, p.revision(), |prior, raw| verify_enrollment(
                    name,
                    &active,
                    &proposal.operator.id,
                    prior,
                    raw
                ))
                .is_err()
        );
    }
}
