// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Production M04 controller. External owners supply member and blocker cuts,
//! never the Board verdict or the governing commit.
use super::*;
use crate::{program_registry::ProgramDefinition, program_store::ProgramStore};
use ix_trace_rs::implements;
use journal::{Fact, Journal};
use satisfaction::store::{self, TerminalRead};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    operation: Original,
    controller: Original,
    program: String,
    revision: u64,
    members: BTreeMap<String, Member>,
    layers: BTreeMap<u64, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    admissions: BTreeMap<String, ItemAdmission>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    successor: Option<Box<Successor>>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Successor {
    predecessor: Original,
    predecessor_revision: u64,
    candidate: Plan,
    holds: Vec<(Original, Original)>,
    consumed: Vec<(Original, Original)>,
    outcomes: Vec<(Case, Original)>,
}

pub(in crate::plan::authority) fn is_admission_order(value: &serde_json::Value) -> bool {
    serde_json::from_value::<Order>(value.clone()).is_ok_and(|order| !order.admissions.is_empty())
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemAdmission {
    binding: ix_factory_contracts::machine::feature::RequestBinding,
    original: ix_factory_contracts::identity::SubjectRevision,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record {
    order: Order,
    plan_digest: String,
    edges_digest: String,
    validation: Original,
    committed: Option<Original>,
}

impl Record {
    #[implements("FR-1572-AC-5")]
    pub(in crate::plan::authority) fn member(
        &self,
        plan: &Original,
        ticket: &str,
    ) -> Option<(&Case, &Original)> {
        let m = self.order.members.get(ticket)?;
        (self.committed.as_ref() == Some(plan)
            && m.blockers.is_empty()
            && m.verification.valid()
            && m.tracker.issuer == "E001"
            && m.tracker.valid())
        .then_some((&m.case, &m.verification))
    }
}

trait Sources {
    fn order(&mut self, p: &ProgramDefinition) -> Result<Order, Hold>;
    fn outcomes(&mut self, governing: &Original) -> Result<Vec<TerminalRead>, Hold>;
}
impl Sources for journal::Unavailable {
    fn order(&mut self, _: &ProgramDefinition) -> Result<Order, Hold> {
        Err(Hold::Unverified(
            "M04 controller, M06 members, attributed E001 and verification layers",
        ))
    }
    fn outcomes(&mut self, _: &Original) -> Result<Vec<TerminalRead>, Hold> {
        Err(Hold::Unverified("original M06 outcomes"))
    }
}

struct Board<'a, 'b> {
    journal: &'a mut Journal<'b>,
    validated: Record,
    request: Request,
}
impl Owner for Board<'_, '_> {
    fn request(&self, _: &Plan) -> Result<Request, Hold> {
        Ok(self.request.clone())
    }
    fn original(&self, operation: &Original) -> Result<Option<Receipt>, Hold> {
        match self.journal.get(operation, "E029") {
            None => Ok(None),
            Some(Fact::Plan(record))
                if record.order == self.validated.order
                    && record.plan_digest == self.validated.plan_digest
                    && record.validation == self.validated.validation =>
            {
                Ok(Some(Receipt {
                    request: self.request.clone(),
                    e029: record.committed.clone().ok_or(Hold::Conflict)?,
                    superseded: record
                        .order
                        .successor
                        .as_ref()
                        .map(|source| source.predecessor.clone()),
                }))
            }
            _ => Err(Hold::Conflict),
        }
    }
    fn passing_validation(&self, id: &Original) -> Result<Candidate, Hold> {
        if id != &self.validated.validation
            || self.journal.get(&self.request.operation, "E325")
                != Some(&Fact::Plan(self.validated.clone()))
        {
            return Err(Hold::Stale);
        }
        Ok(self.request.candidate.clone())
    }
    fn compare_publish(&mut self, r: &Request) -> Result<Receipt, Hold> {
        let current_governing = self
            .journal
            .program
            .scope()
            .originals
            .as_ref()
            .map(|index| index.governing_id());
        if r.expected.as_ref().map(|prior| prior.e029.id.as_str()) != current_governing
            || r != &self.request
            || r.candidate.revision.checked_add(1) != Some(self.journal.program.revision())
        {
            return Err(Hold::Stale);
        }
        let e029 = Original {
            issuer: "M04".into(),
            id: format!("plan:M04:E029:{}", journal::digest(&self.validated)?),
        };
        let mut retained = self.validated.clone();
        retained.committed = Some(e029.clone());
        let members = r
            .candidate
            .members
            .iter()
            .map(|(ticket, m)| (ticket.clone(), m.case.clone()))
            .collect();
        self.journal.commit(
            &r.operation,
            "E029",
            Fact::Plan(retained),
            |scope, revision| {
                if r.expected.is_some() {
                    scope.plan = r.candidate.plan.clone();
                }
                Ok(vec![store::install(
                    scope,
                    revision,
                    r.candidate.revision,
                    &e029,
                    members,
                )?])
            },
        )?;
        self.original(&r.operation)?.ok_or(Hold::Conflict)
    }
}

fn govern(j: &mut Journal<'_>, source: &mut impl Sources) -> Result<Original, Hold> {
    let order = source.order(&j.program)?;
    let p = &j.program;
    let plan = p.scope().plan.clone();
    if order.program != p.name()
        || !order.operation.valid()
        || order.controller.issuer != "Board"
        || !order.controller.valid()
        || order
            .members
            .values()
            .any(|m| m.tracker.issuer != "E001" || m.verification.issuer != "M04" || m.layer == 0)
    {
        return Err(Hold::Unverified("qualified M04 candidate inputs"));
    }
    let candidate = Candidate {
        program: p.name().into(),
        revision: order.revision,
        plan: plan.clone(),
        members: order.members.clone(),
        layers: order.layers.clone(),
    };
    if order.admissions.iter().any(|(ticket, entry)| {
        order.members.get(ticket).is_none_or(|member| {
            entry.binding.ticket.issued_id != *ticket
                || entry.binding.case.subject.issued_id != member.case.ticket
                || entry.binding.case.revision != member.case.revision.to_string()
                || entry.original.subject.kind != "E026"
                || !plan
                    .delivery
                    .ticket_delivery
                    .iter()
                    .any(|delivery| &delivery.ticket == ticket)
        })
    }) {
        return Err(Hold::Unverified(
            "original E026 governed item and delivery declarations",
        ));
    }
    let validation = journal::key("E325", &(&order, &plan))?;
    let validated = Record {
        order: order.clone(),
        plan_digest: journal::digest(&plan)?,
        edges_digest: journal::digest(&plan.delivery.dependency_edges)?,
        validation: validation.clone(),
        committed: None,
    };
    if j.get(&order.operation, "E325").is_none() {
        if p.revision() != order.revision || p.scope().originals.is_some() || !candidate.valid() {
            return Err(Hold::Stale);
        }
        j.append(&order.operation, "E325", Fact::Plan(validated.clone()))?;
    } else if j.get(&order.operation, "E325") != Some(&Fact::Plan(validated.clone())) {
        return Err(Hold::Conflict);
    }
    // Recheck all foreign records after E325, without rebasing the request.
    if j.get(&order.operation, "E029").is_none() && source.order(&j.program)? != order {
        return Err(Hold::Stale);
    }
    let request = Request {
        operation: order.operation,
        controller: order.controller,
        candidate,
        e325: validation,
        expected: None,
    };
    let mut owner = Board {
        journal: j,
        validated,
        request,
    };
    match publish(&plan, &mut owner)? {
        Decision::Commit(r) | Decision::Replay(r) => Ok(r.e029),
    }
}

pub(in crate::plan::authority) fn covers_edges(
    rows: &[journal::Record],
    commit: &Original,
    plan: &Plan,
) -> Result<bool, Hold> {
    let digest = journal::digest(&plan.delivery.dependency_edges)?;
    Ok(rows.iter().any(|row|matches!(&row.fact,Fact::Plan(record) if row.stage=="E029"&&record.committed.as_ref()==Some(commit)&&record.edges_digest==digest)))
}
pub(in crate::plan::authority) fn includes(
    rows: &[journal::Record],
    commit: &Original,
    case: &Case,
) -> bool {
    rows.iter().any(|row| match &row.fact {
        Fact::Plan(record) if row.stage == "E029" && record.committed.as_ref() == Some(commit) => {
            record
                .order
                .members
                .get(&case.ticket)
                .is_some_and(|member| member.case == *case)
        }
        _ => false,
    })
}

fn advance(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    sources: &mut impl Sources,
) -> Result<ProgramDefinition, Hold> {
    let mut j = Journal::open(store, p)?;
    let Some(index) = &p.scope().originals else {
        govern(&mut j, sources)?;
        return Ok(j.program);
    };
    let Some(record) = j.rows.iter().find_map(|r| match &r.fact {
        Fact::Plan(record)
            if record
                .committed
                .as_ref()
                .is_some_and(|id| id.id == index.governing_id()) =>
        {
            Some(record.clone())
        }
        _ => None,
    }) else {
        return Err(Hold::Unverified("original governing publication"));
    };
    let commit = record.committed.ok_or(Hold::Conflict)?;
    let reads = sources.outcomes(&commit)?;
    if reads.is_empty() {
        return Err(Hold::Unverified("member terminal cut"));
    }
    let mut new = vec![];
    for read in reads.iter().cloned() {
        if read.commit != commit
            || read.plan_revision != record.order.revision
            || record.order.members.get(&read.case.ticket).map(|m| &m.case) != Some(&read.case)
        {
            return Err(Hold::Stale);
        }
        change::verify_lineage(&j.rows, &commit, &read.case, read.lineage.as_ref())?;
        if read.disposition == Terminal::Cancelled {
            change::allow_cancellation(&j.rows, &read.case)?;
        }
        if index.has_outcome(&read.case.ticket, &read.receipt.id)? {
            j.verify_terminal(&read)?;
        } else {
            new.push(read)
        }
    }
    if !new.is_empty() {
        if sources.outcomes(&commit)? != reads {
            return Err(Hold::Stale);
        }
        let op = journal::key("M04", &new.iter().map(|r| &r.receipt).collect::<Vec<_>>())?;
        j.commit(
            &op,
            "terminal",
            Fact::Plan(Record {
                committed: Some(commit),
                ..record
            }),
            |scope, revision| {
                new.iter()
                    .map(|r| store::observe(scope, revision, r))
                    .collect()
            },
        )?;
    }
    Ok(j.program)
}

pub(in crate::plan::authority) fn planned_member(
    journal: &Journal<'_>,
    wanted: &super::super::outcomes::Planned,
    prior_governing: Option<&ix_factory_contracts::identity::SubjectRevision>,
) -> Result<(), Hold> {
    let scope = journal.program.scope();
    let governing = scope
        .originals
        .as_ref()
        .ok_or(Hold::Unverified("current M04 governing commit"))?;
    if governing.governing_id() != wanted.governing.subject.issued_id
        || wanted.governing.subject.issuer != "M04"
        || !crate::plan::delivery::anchored(&scope.plan)
    {
        return Err(Hold::Unverified(
            "current M04 plan and explicit delivery declarations",
        ));
    }
    for row in journal.rows.iter().rev() {
        let Fact::Plan(record) = &row.fact else {
            continue;
        };
        if row.stage != "E029"
            || record
                .committed
                .as_ref()
                .is_none_or(|id| id.id != governing.governing_id())
        {
            continue;
        }
        let retained = record
            .order
            .admissions
            .get(&wanted.binding.ticket.issued_id)
            .ok_or(Hold::Unverified("original M04 E026 association"))?;
        if retained.binding != wanted.binding
            || retained.original != wanted.e026
            || record.order.revision.to_string() != wanted.governing.revision
            || journal::digest(&scope.plan.delivery.dependency_edges)? != record.edges_digest
        {
            return Err(Hold::Conflict);
        }
        if let Some(prior) = prior_governing
            && record.order.successor.as_ref().is_none_or(|successor| {
                successor.predecessor.id != prior.subject.issued_id
                    || successor.predecessor.issuer != prior.subject.issuer
                    || successor.predecessor_revision.to_string() != prior.revision
            })
        {
            return Err(Hold::Unverified("original M04 governing successor"));
        }
        return Ok(());
    }
    Err(Hold::Unverified("original M04 governing publication"))
}

pub(crate) fn controller(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
) -> Result<ProgramDefinition, Hold> {
    {
        let mut j = Journal::open(store, p)?;
        if let Ok(order) =
            super::super::coordination::ingress::selected_delegated::<Order>(&mut j, "Planner")
            && !order.admissions.is_empty()
        {
            publish_admission_order(&mut j, order)?;
            return Ok(j.program);
        }
    }
    advance(store, p, &mut journal::Unavailable)
}

/// Preserve the original E026 admission and the predecessor cut in the M04 owner.
#[implements("FR-1701-AC-1")]
fn publish_admission_order(journal: &mut Journal<'_>, order: Order) -> Result<(), Hold> {
    use super::super::coordination::ingress;
    use ix_factory_contracts::Validate;
    if order.program != journal.program.name()
        || !order.operation.valid()
        || order.controller.issuer != "Board"
        || !order.controller.valid()
    {
        return Err(Hold::Unverified("scoped M04 planning authority"));
    }
    ingress::require_delivery(journal, "Case", &order)?;
    if let Some(original) = journal.get(&order.operation, "E029") {
        return match original {
            Fact::Plan(record) if record.order == order && record.committed.is_some() => Ok(()),
            _ => Err(Hold::Conflict),
        };
    }
    let current = journal.program.scope().clone();
    let (plan, expected) = match (&order.successor, &current.originals) {
        (None, None) => (current.plan.clone(), None),
        (Some(successor), Some(index)) if successor.predecessor.id == index.governing_id() => {
            ingress::require_delivery(journal, "Custody", &order)?;
            let predecessor = journal
                .rows
                .iter()
                .find_map(|row| match &row.fact {
                    Fact::Plan(record)
                        if row.stage == "E029"
                            && record.committed.as_ref() == Some(&successor.predecessor) =>
                    {
                        Some(record)
                    }
                    _ => None,
                })
                .ok_or(Hold::Unverified("retained M04 predecessor E029"))?;
            if predecessor.order.revision != successor.predecessor_revision || index.finished() {
                return Err(Hold::Stale);
            }
            if successor.outcomes.len() != index.terminal_count()
                || successor.outcomes.iter().any(|(case, receipt)| {
                    index.has_outcome(&case.ticket, &receipt.id) != Ok(true)
                        || predecessor
                            .order
                            .members
                            .get(&case.ticket)
                            .is_none_or(|member| &member.case != case)
                })
            {
                return Err(Hold::Unverified("exact predecessor terminal outcomes"));
            }
            let prior = Predecessor {
                program: order.program.clone(),
                revision: successor.predecessor_revision,
                e029: successor.predecessor.clone(),
                holds: successor.holds.iter().cloned().collect(),
                outcomes: successor.outcomes.iter().cloned().collect(),
                consumed: successor.consumed.iter().cloned().collect(),
            };
            if prior.holds.len() != successor.holds.len()
                || prior.outcomes.len() != successor.outcomes.len()
                || prior.consumed.len() != successor.consumed.len()
            {
                return Err(Hold::Conflict);
            }
            (successor.candidate.clone(), Some(prior))
        }
        _ => return Err(Hold::Stale),
    };
    let candidate = Candidate {
        program: order.program.clone(),
        revision: order.revision,
        plan: plan.clone(),
        members: order.members.clone(),
        layers: order.layers.clone(),
    };
    if !candidate.valid()
        || !crate::plan::delivery::anchored(&plan)
        || order.admissions.iter().any(|(id, entry)| {
            order.members.get(id).is_none_or(|member| {
                entry.original.subject.kind != "E026"
                    || entry.original.subject.issuer != "M04"
                    || entry.original.validate().is_err()
                    || entry.binding.ticket.issued_id != *id
                    || entry.binding.item.subject.issuer != "M04"
                    || entry.binding.item.subject.issued_id != *id
                    || entry.binding.item.validate().is_err()
                    || entry.binding.case.subject.issued_id != member.case.ticket
                    || entry.binding.case.revision != member.case.revision.to_string()
            })
        })
    {
        return Err(Hold::Unverified(
            "exact E026 admission and complete validated plan candidate",
        ));
    }
    let validation = journal::key("E325", &(&order, &plan))?;
    let validated = Record {
        order: order.clone(),
        committed: None,
        validation: validation.clone(),
        plan_digest: journal::digest(&plan)?,
        edges_digest: journal::digest(&plan.delivery.dependency_edges)?,
    };
    if journal.get(&order.operation, "E325").is_none() {
        if journal.program.revision() != order.revision {
            return Err(Hold::Stale);
        }
        return journal.append(&order.operation, "E325", Fact::Plan(validated));
    }
    let request = Request {
        operation: order.operation,
        controller: order.controller,
        candidate,
        e325: validation,
        expected,
    };
    let mut owner = Board {
        journal,
        validated,
        request,
    };
    publish(&plan, &mut owner).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_store::MemoryStore;
    use ix_trace_rs::trace;
    struct Later {
        order: Order,
        terminal: Vec<TerminalRead>,
    }
    impl Sources for Later {
        fn order(&mut self, _: &ProgramDefinition) -> Result<Order, Hold> {
            Ok(self.order.clone())
        }
        fn outcomes(&mut self, _: &Original) -> Result<Vec<TerminalRead>, Hold> {
            Ok(self.terminal.clone())
        }
    }
    fn candidate() -> (MemoryStore, ProgramDefinition, Later) {
        let (mut db, p) = journal::active();
        let p = crate::program_registry::edit(&mut db, p.name(), "host:work:planner", |s| {
            s.plan = crate::factory::tests::plan();
            use crate::factory::model::dependency::{EdgeReason, EdgeSource, Subject, TaskRef};
            s.plan
                .delivery
                .dependency_edges
                .push(delivery::DependencyEdge {
                    id: "approve".into(),
                    waiting_task: TaskRef {
                        kind: "change".into(),
                        id: "T-1".into(),
                        revision: 5,
                    },
                    producing_task: None,
                    source: EdgeSource::Plan,
                    why: EdgeReason {
                        kind: "decision".into(),
                        kind_revision: 1,
                        subject: Subject::Decision {
                            decision: "release".into(),
                            disposition: "approved".into(),
                        },
                        note: None,
                    },
                });
            for c in &s.plan.changes {
                s.plan
                    .delivery
                    .ticket_delivery
                    .push(delivery::TicketDelivery {
                        ticket: c.ticket.clone(),
                        delivers: vec![],
                        needs: vec![],
                    });
            }
            Ok(())
        })
        .unwrap();
        let members = p
            .scope()
            .plan
            .changes
            .iter()
            .map(|c| {
                let ticket = c.ticket.clone();
                let case = Case {
                    program: p.name().into(),
                    ticket: ticket.clone(),
                    revision: 5,
                    epoch: 2,
                };
                let verification = journal::key("M04", &case).unwrap();
                let tracker = journal::key("E001", &case).unwrap();
                (
                    ticket,
                    Member {
                        case,
                        layer: 1,
                        verification,
                        tracker,
                        blockers: BTreeMap::new(),
                    },
                )
            })
            .collect();
        let order = Order {
            operation: journal::key("controller", &p.revision()).unwrap(),
            controller: journal::key("Board", &p.name()).unwrap(),
            program: p.name().into(),
            revision: p.revision(),
            members,
            layers: [(1, "team".into())].into(),
            admissions: BTreeMap::new(),
            successor: None,
        };
        (
            db,
            p,
            Later {
                order,
                terminal: vec![],
            },
        )
    }
    impl Record {
        pub(in crate::plan::authority) fn ready_fixture() -> (MemoryStore, ProgramDefinition) {
            let (mut db, p, mut source) = candidate();
            let p = crate::program_registry::edit(&mut db, p.name(), "host:work:planner", |s| {
                for change in &mut s.plan.changes {
                    change.status.state = "Ready".into();
                }
                Ok(())
            })
            .unwrap();
            source.order.revision = p.revision();
            let p = advance(&mut db, &p, &mut source).unwrap();
            (db, p)
        }
    }
    pub(crate) fn installed() -> (MemoryStore, ProgramDefinition) {
        let (mut db, p, mut source) = candidate();
        let p = advance(&mut db, &p, &mut source).unwrap();
        (db, p)
    }
    pub(in crate::plan::authority) fn finish(
        db: &mut MemoryStore,
        p: &ProgramDefinition,
        link: satisfaction::Lineage,
    ) {
        let j = Journal::open(db, p).unwrap();
        let record = j
            .rows
            .iter()
            .find_map(|row| match &row.fact {
                Fact::Plan(r) if row.stage == "E029" => Some(r.clone()),
                _ => None,
            })
            .unwrap();
        let mut source = Later {
            order: record.order,
            terminal: vec![],
        };
        for member in source.order.members.values() {
            let mut status = p
                .scope()
                .plan
                .change(&member.case.ticket)
                .unwrap()
                .status
                .clone();
            status.ended = true;
            status.state = "Done".into();
            source.terminal.push(TerminalRead {
                lineage: (member.case.ticket == link.terminal.ticket).then(|| link.clone()),
                case: member.case.clone(),
                commit: record.committed.clone().unwrap(),
                plan_revision: source.order.revision,
                status,
                receipt: Original {
                    issuer: "M06".into(),
                    id: format!("plan:M06:{}", member.case.ticket),
                },
                disposition: Terminal::Closed,
            });
        }
        let mut stale = link.clone();
        stale.terminal.revision -= 1;
        let mut foreign = link.clone();
        foreign.terminal.epoch += 1;
        let mut other = link.clone();
        other.start.id = "other".into();
        for bad in [None, Some(stale), Some(foreign), Some(other)] {
            source.terminal[0].lineage = bad;
            assert!(advance(db, p, &mut source).is_err());
        }
        source.terminal[0].lineage = Some(link);
        let terminal = advance(db, p, &mut source).unwrap();
        let original = satisfaction::controller(db, &terminal, Some(terminal.revision()))
            .unwrap()
            .unwrap();
        let read = crate::program_registry::fetch(db, p.name()).unwrap();
        assert_eq!(
            satisfaction::controller(db, &read, None).unwrap().unwrap(),
            original
        );
    }
    #[test]
    #[trace("FR-097-AC-8")]
    fn legacy_activation_does_not_confirm_new_readers() {
        let (mut db, p, mut source) = candidate();
        let prior = db.event_lines(p.name()).unwrap();
        for capabilities in [
            vec!["program.lifecycle"],
            vec!["program.owner-tip"],
            vec!["plan.owner-recorded.board"],
        ] {
            db.readers = capabilities;
            assert!(advance(&mut db, &p, &mut source).is_err());
            assert_eq!(db.event_lines(p.name()).unwrap(), prior);
            let current = crate::program_registry::fetch(&mut db, p.name()).unwrap();
            assert!(program::same(&current, &p));
        }
    }
    #[test]
    #[trace("FR-097-AC-8", "FR-097-AC-11")]
    fn board_validates_and_commits_then_joins_the_terminal_originals() {
        let (mut db, p, mut source) = candidate();
        let first = source.order.members.get_mut("T-1").unwrap();
        first.blockers.insert("relation".into(), "T-2".into());
        assert!(advance(&mut db, &p, &mut source).is_err());
        source
            .order
            .members
            .get_mut("T-1")
            .unwrap()
            .blockers
            .clear();
        db.conflicts = 1;
        assert!(advance(&mut db, &p, &mut source).is_err());
        let (mut db, p, mut source) = candidate();
        db.lose_owner_reply = true;
        let committed = advance(&mut db, &p, &mut source).unwrap();
        assert_eq!(committed.revision(), p.revision() + 2);
        let mut j = Journal::open(&mut db, &committed).unwrap();
        let id = govern(&mut j, &mut source).unwrap();
        assert_eq!(j.rows.len(), 2);
        assert_eq!(
            id.id,
            committed.scope().originals.as_ref().unwrap().governing_id()
        );
        assert!(advance(&mut db, &committed, &mut source).is_err());
        for member in source.order.members.values() {
            let mut status = committed
                .scope()
                .plan
                .change(&member.case.ticket)
                .unwrap()
                .status
                .clone();
            status.ended = true;
            status.state = "Done".into();
            source.terminal.push(TerminalRead {
                lineage: None,
                case: member.case.clone(),
                commit: id.clone(),
                plan_revision: source.order.revision,
                status,
                receipt: Original {
                    issuer: "M06".into(),
                    id: format!("plan:M06:{}", member.case.ticket),
                },
                disposition: Terminal::Closed,
            });
        }
        source.terminal[0].case.epoch += 1;
        assert!(advance(&mut db, &committed, &mut source).is_err());
        source.terminal[0].case.epoch -= 1;
        let terminal = advance(&mut db, &committed, &mut source).unwrap();
        source.terminal[0].disposition = Terminal::Cancelled;
        assert!(advance(&mut db, &terminal, &mut source).is_err());
        source.terminal[0].disposition = Terminal::Closed;
        assert_eq!(
            advance(&mut db, &terminal, &mut source).unwrap().revision(),
            terminal.revision()
        );
        let result = satisfaction::controller(&mut db, &terminal, Some(terminal.revision()))
            .unwrap()
            .unwrap();
        let read = crate::program_registry::fetch(&mut db, p.name()).unwrap();
        assert_eq!(
            satisfaction::controller(&mut db, &read, None)
                .unwrap()
                .unwrap(),
            result
        );
        assert_eq!(result.0, terminal.revision() + 1);
    }
}
#[cfg(test)]
pub(in crate::plan::authority) use tests::finish;
#[cfg(test)]
pub(crate) use tests::installed;
