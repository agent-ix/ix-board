// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::{
    factory::model::dependency::{DependencyEdge, Subject},
    plan::delivery,
};
use crate::{program_registry::ProgramDefinition, program_store::ProgramStore};
use journal::{Fact, Journal};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record(Action);
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
enum Action {
    Started(StartCut, Started, StartProof),
    Frozen(ReviewCut, Freeze),
    Execution(Merged, Review),
    Merge(Review, Route),
    Delivery(Delivery),
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct ReviewCut {
    publication: Publication,
    policy: TestPolicy,
    author: Original,
    reviewer: Original,
    findings: Option<Vec<Finding>>,
    verification: Original,
    results: Vec<ResultRecord>,
    required: BTreeMap<String, Candidate>,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct Delivery {
    key: Original,
    case: Case,
    receipt: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
enum Publication {
    Draft,
    Ready(Original),
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct Approval {
    input: Original,
    decision: Original,
    revision: Original,
    case: Case,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Managed {
    pub(crate) case_id: String,
    pub(crate) lane: String,
    pub(crate) class: String,
    pub(crate) command: Vec<String>,
    pub(crate) assignment: String,
    pub(crate) epoch: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct StartProof {
    approval: Approval,
    managed: Managed,
    request: Original,
    dependencies: Dependencies,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct Observation {
    edge: DependencyEdge,
    original: Original,
    observed: Option<Subject>,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct Dependencies {
    case: Case,
    plan: Original,
    fence: Original,
    stream_len: usize,
    observations: BTreeMap<String, Observation>,
}
impl Dependencies {
    fn evaluate(&self, j: &Journal<'_>, wanted: &StartCut) -> Result<(), Hold> {
        let plan = &j.program.scope().plan;
        if self.case != wanted.case
            || self.plan != wanted.plan
            || self.fence.issuer != "M04"
            || !self.fence.valid()
            || self.stream_len != j.length
            || !delivery::edges::complete(plan)
            || !governing::covers_edges(&j.rows, &wanted.plan, plan)?
        {
            return Err(Hold::Stale);
        }
        let mut count = 0;
        for edge in plan
            .delivery
            .dependency_edges
            .iter()
            .filter(|edge| edge.waiting_task.id == self.case.ticket)
        {
            count += 1;
            let read = self
                .observations
                .get(&edge.id)
                .ok_or(Hold::Unverified("missing dependency observation"))?;
            if edge.waiting_task.revision != self.case.revision
                || read.edge != *edge
                || !read.original.valid()
                || read.observed.as_ref() != Some(&edge.why.subject)
            {
                return Err(Hold::Unverified("open or unknown dependency"));
            }
            if let Subject::Delivery(subject) = &edge.why.subject
                && !delivery::State::new(plan, None).satisfies(subject, &self.case.ticket)
            {
                return Err(Hold::Refused("delivery not met"));
            }
        }
        if self.observations.len() != count {
            return Err(Hold::Conflict);
        }
        Ok(())
    }
}

trait Sources {
    fn request_id(&self, program: &str, ticket: &str, managed: &Managed) -> Result<Original, Hold>;
    fn dependencies(&self, case: &Case) -> Result<Dependencies, Hold>;
    fn pending_review(&self, p: &ProgramDefinition) -> Result<Option<Original>, Hold>;
    fn approval(&self, decision: &Original) -> Result<Approval, Hold>;
    fn governing(&self, case: &Case) -> Result<Original, Hold>;
    fn acceptance(&self, operation: &Original) -> Result<StartCut, Hold>;
    fn current(&self, case: &Case) -> Result<StartCut, Hold>;
    fn review(&self, operation: &Original) -> Result<ReviewCut, Hold>;
    fn policy(&self, case: &Case) -> Result<TestPolicy, Hold>;
    fn execution(&self, case: &str, candidate: &Candidate) -> Result<Option<Merged>, Hold>;
    fn authority(&self, execution: &Merged) -> Result<Option<Judgment>, Hold>;
    fn request(&mut self, key: &Original, review: &Review) -> Result<(), Hold>;
    fn delivery(&self, key: &Original) -> Result<Option<Delivery>, Hold>;
}
impl Sources for journal::Unavailable {
    fn request_id(&self, _: &str, _: &str, _: &Managed) -> Result<Original, Hold> {
        Err(Hold::Unverified("M36 original managed request"))
    }
    fn dependencies(&self, _: &Case) -> Result<Dependencies, Hold> {
        Err(Hold::Unverified("current M04 dependency evidence"))
    }
    fn pending_review(&self, _: &ProgramDefinition) -> Result<Option<Original>, Hold> {
        Ok(None)
    }
    fn approval(&self, _: &Original) -> Result<Approval, Hold> {
        Err(Hold::Unverified("M02 original input and approval"))
    }
    fn governing(&self, _: &Case) -> Result<Original, Hold> {
        Err(Hold::Unverified("M02 governing revision"))
    }
    fn acceptance(&self, _: &Original) -> Result<StartCut, Hold> {
        Err(Hold::Unverified("M36 accepted request"))
    }
    fn current(&self, _: &Case) -> Result<StartCut, Hold> {
        Err(Hold::Unverified("M02/M12 start cut"))
    }
    fn review(&self, _: &Original) -> Result<ReviewCut, Hold> {
        Err(Hold::Unverified("M36 results, M46 review, M70 evidence"))
    }
    fn policy(&self, _: &Case) -> Result<TestPolicy, Hold> {
        Err(Hold::Unverified("test policy"))
    }
    fn execution(&self, _: &str, _: &Candidate) -> Result<Option<Merged>, Hold> {
        Err(Hold::Unverified("E201 original GitHub execution"))
    }
    fn authority(&self, _: &Merged) -> Result<Option<Judgment>, Hold> {
        Err(Hold::Unverified("M47 original permission"))
    }
    fn request(&mut self, _: &Original, _: &Review) -> Result<(), Hold> {
        Err(Hold::Unverified("M48 delivery request"))
    }
    fn delivery(&self, _: &Original) -> Result<Option<Delivery>, Hold> {
        Err(Hold::Unverified("M48 receipt"))
    }
}
pub(in crate::plan::authority) fn verify_lineage(
    rows: &[journal::Record],
    plan: &Original,
    member: &Case,
    lineage: Option<&satisfaction::Lineage>,
) -> Result<(), Hold> {
    let mut starts = rows.iter().filter_map(|row| match &row.fact {
        Fact::Change(Record(Action::Started(cut, receipt, _)))
            if row.stage == "E040" && cut.plan == *plan && cut.case == *member =>
        {
            Some(receipt)
        }
        _ => None,
    });
    match (starts.next(), starts.next(), lineage) {
        (None, None, None) => Ok(()),
        (Some(start), None, Some(link))
            if link.start == start.e040
                && link.terminal.program == member.program
                && link.terminal.ticket == member.ticket
                && link.terminal.epoch == member.epoch
                && link.terminal.revision >= start.revision
                && start.revision > member.revision =>
        {
            Ok(())
        }
        _ => Err(Hold::Stale),
    }
}
pub(in crate::plan::authority) fn allow_cancellation(
    rows: &[journal::Record],
    case: &Case,
) -> Result<(), Hold> {
    for row in rows {
        if let Fact::Change(Record(Action::Execution(_, review))) = &row.fact
            && review.case.ticket == case.ticket
            && review.case.program == case.program
            && review.case.epoch == case.epoch
        {
            review
                .cancellation()
                .map_err(|_| Hold::Refused("physical merge cannot be cancelled"))?;
        }
    }
    Ok(())
}
fn check(j: &Journal<'_>, case: &Case) -> Result<(), Hold> {
    if case.program != j.program.name()
        || !case.valid()
        || j.program
            .scope()
            .plan
            .change(&case.ticket)
            .is_none_or(|c| c.status.ended)
        || j.program
            .scope()
            .originals
            .as_ref()
            .is_none_or(|i| i.finished())
    {
        return Err(Hold::Stale);
    }
    Ok(())
}
#[implements("FR-057-AC-29")]
fn begin(
    j: &mut Journal<'_>,
    managed: &Managed,
    ticket: &str,
    source: &impl Sources,
) -> Result<Started, Hold> {
    let request = source.request_id(j.program.name(), ticket, managed)?;
    if request.issuer != "M36"
        || !request.valid()
        || managed.assignment.trim().is_empty()
        || managed.epoch == 0
    {
        return Err(Hold::Stale);
    }
    let operation = &journal::key("M06", &(j.program.name(), ticket, managed, &request))?;
    if let Some(Fact::Change(Record(Action::Started(cut, receipt, proof)))) =
        j.get(operation, "E040")
    {
        return if cut.case.ticket == ticket && proof.managed == *managed && proof.request == request
        {
            Ok(receipt.clone())
        } else {
            Err(Hold::Conflict)
        };
    }
    let wanted = source.acceptance(&request)?;
    let case = &wanted.case;
    check(j, case)?;
    if case.ticket != ticket
        || !governing::includes(&j.rows, &wanted.plan, case)
        || case.epoch!=managed.epoch || wanted.assignment.id!=managed.assignment
        || matches!(&wanted.provider, Binding::Accepted{request:actual,e163,..} if actual!=&request || e163.issuer!="M36")
        || wanted.approved_design.issuer != "M02"
        || wanted.adoption.issuer != "M21"
        || wanted.eligible.issuer != "M04"
        || wanted.program.issuer != "M03"
        || wanted.program.id != j.program.name()
        || j.program
            .scope()
            .originals
            .as_ref()
            .is_none_or(|i| i.governing_id() != wanted.plan.id)
        || !grant::spent(
            &j.rows,
            ticket,
            case.epoch,
            &wanted.assignment,
            &wanted.spent_grant,
            &wanted.plan,
            &wanted.eligible,
            &managed.lane,
        )
        || j.rows.iter().any(
            |r| matches!(&r.fact,Fact::Change(Record(Action::Started(old,_,proof))) if old.case==*case || proof.request==request),
        )
    {
        return Err(Hold::Unverified("exact M03/M04/M05/M12 binding"));
    }
    let approval = source.approval(&wanted.approved_design)?;
    if approval.case != *case
        || approval.decision != wanted.approved_design
        || !approval.input.valid()
        || approval.input.issuer != "M02"
        || approval.revision.issuer != "M02"
        || !approval.revision.valid()
        || source.governing(case)? != approval.revision
    {
        return Err(Hold::Stale);
    }
    let dependencies = source.dependencies(case)?;
    dependencies.evaluate(j, &wanted)?;
    let current = source.current(case)?;
    let Decision::Commit(receipt) = start(operation, &wanted, Some(&current), &BTreeMap::new())?
    else {
        return Err(Hold::Conflict);
    };
    let proof = StartProof {
        approval,
        managed: managed.clone(),
        request,
        dependencies,
    };
    j.commit(
        operation,
        "E040",
        Fact::Change(Record(Action::Started(
            wanted.clone(),
            receipt.clone(),
            proof.clone(),
        ))),
        |_, _| {
            if source.dependencies(case)? != proof.dependencies
                || source.request_id(&case.program, ticket, managed)? != proof.request
            {
                return Err(Hold::Stale);
            }
            Ok(vec![])
        },
    )?;
    Ok(receipt)
}

#[implements("FR-057-AC-29")]
fn freeze_review(
    j: &mut Journal<'_>,
    operation: &Original,
    source: &impl Sources,
) -> Result<Freeze, Hold> {
    if let Some(Fact::Change(Record(Action::Frozen(_, stage)))) = j.get(operation, "review") {
        return Ok(*stage);
    }
    let cut = source.review(operation)?;
    let case = &cut.policy.case;
    check(j, case)?;
    if j.rows.iter().any(
        |row| matches!(&row.fact,Fact::Change(Record(Action::Execution(m,_))) if m.case==*case),
    ) {
        return Err(Hold::Stale);
    }
    if !cut.author.valid()
        || !cut.reviewer.valid()
        || cut.author == cut.reviewer
        || !cut.verification.valid()
        || cut.verification.issuer != "M70"
        || cut.required.get(&cut.policy.candidate.repository) != Some(&cut.policy.candidate)
        || cut
            .required
            .iter()
            .any(|(repo, c)| repo != &c.repository || !c.valid())
    {
        return Err(Hold::Unverified("independent review and M70 evidence"));
    }
    let prior = j.rows.iter().rev().find_map(|r| match &r.fact {
        Fact::Change(Record(Action::Frozen(old, _))) if old.policy.case == *case => Some(old),
        _ => None,
    });
    if let Some(previous) = prior
        && (previous.required.len() != cut.required.len()
            || previous.required.iter().any(|(repo, old)| {
                cut.required.get(repo).is_none_or(|new| {
                    old.repository != new.repository
                        || old.pull != new.pull
                        || old.target != new.target
                        || (repo != &cut.policy.candidate.repository && old.head != new.head)
                })
            }))
    {
        return Err(Hold::Stale);
    }
    let stage=match prior{
 None if j.rows.iter().any(|r|matches!(&r.fact,Fact::Change(Record(Action::Started(started,receipt,_))) if started.case.ticket==case.ticket&&started.case.epoch==case.epoch&&receipt.revision==case.revision))=>Freeze::Initial,
 None=>return Err(Hold::Unverified("original E040")),
 Some(previous) if previous.policy.candidate.head==cut.policy.candidate.head=>{
 if previous.policy!=cut.policy||previous.required!=cut.required||!cut.results.is_empty(){return Err(Hold::Conflict)}
 Freeze::Unchanged
 }
 Some(previous)=>{
 if previous.policy.candidate.repository!=cut.policy.candidate.repository || previous.policy.candidate.pull!=cut.policy.candidate.pull ||previous.policy.candidate.target!=cut.policy.candidate.target{return Err(Hold::Stale)}
 Freeze::NewHead
 }
 };
    if cut
        .results
        .iter()
        .any(|r| r.run.issuer != "M36" || r.outputs.values().any(|id| id.issuer != "M36"))
    {
        return Err(Hold::Unverified("M36 original results"));
    }
    let live = source.policy(case)?;
    freeze(
        &cut.policy,
        &live,
        stage,
        !matches!(&cut.publication,Publication::Ready(original) if original.valid()&&original.issuer=="GitHub"),
        &cut.results,
        cut.findings.as_deref(),
    )?;
    j.append(
        operation,
        "review",
        Fact::Change(Record(Action::Frozen(cut, stage))),
    )?;
    Ok(stage)
}

#[implements("FR-075-AC-21")]
fn merge_execution(
    j: &mut Journal<'_>,
    operation: &Original,
    fact: &Merged,
    source: &mut impl Sources,
) -> Result<Route, Hold> {
    let (review, route) = if let Some(Fact::Change(Record(Action::Merge(old, route)))) =
        j.get(operation, "adjudicated")
    {
        if old.case != fact.case || old.received.get(&fact.candidate.repository) != Some(fact) {
            return Err(Hold::Conflict);
        }
        (old.clone(), *route)
    } else {
        check(j, &fact.case)?;
        if fact.github.issuer != "GitHub" || fact.attempt.issuer != "M31" {
            return Err(Hold::Stale);
        }
        let prior = j
            .rows
            .iter()
            .rev()
            .find_map(|r| match &r.fact {
                Fact::Change(Record(Action::Merge(review, _) | Action::Execution(_, review)))
                    if review.case == fact.case =>
                {
                    Some(review.clone())
                }
                Fact::Change(Record(Action::Frozen(cut, _))) if cut.policy.case == fact.case => {
                    Some(Review {
                        case: fact.case.clone(),
                        required: cut.required.clone(),
                        received: BTreeMap::new(),
                        decisions: BTreeMap::new(),
                        complete: false,
                    })
                }
                _ => None,
            })
            .ok_or(Hold::Unverified("frozen candidate set"))?;
        if j.get(operation, "E201").is_none() {
            let Decision::Commit((physical, _)) = prior.merge(fact, None)? else {
                return Err(Hold::Conflict);
            };
            j.append(
                operation,
                "E201",
                Fact::Change(Record(Action::Execution(fact.clone(), physical))),
            )?;
        }
        let Some(permission) = source.authority(fact)? else {
            return Ok(Route::AwaitM47);
        };
        if permission.original.issuer != "M47" {
            return Err(Hold::Conflict);
        }
        let (review, route) = match prior.merge(fact, Some(&permission))? {
            Decision::Commit(next) | Decision::Replay(next) => next,
        };
        j.append(
            operation,
            "adjudicated",
            Fact::Change(Record(Action::Merge(review.clone(), route))),
        )?;
        (review, route)
    };
    if route != Route::RequestDelivery {
        return Ok(route);
    }
    let key = journal::key("M48", &review)?;
    if j.get(&key, "delivered").is_some() {
        return Ok(route);
    }
    if j.get(&key, "delivery-intent").is_none() {
        j.append(
            &key,
            "delivery-intent",
            Fact::Change(Record(Action::Merge(review.clone(), route))),
        )?;
        let _reply = source.request(&key, &review);
    }
    let original = source
        .delivery(&key)?
        .ok_or(Hold::Unverified("M48 delivery original pending"))?;
    if original.key != key
        || original.case != review.case
        || original.receipt.issuer != "M48"
        || !original.receipt.valid()
    {
        return Err(Hold::Conflict);
    }
    j.append(
        &key,
        "delivered",
        Fact::Change(Record(Action::Delivery(original))),
    )?;
    Ok(route)
}
pub(crate) fn build(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    ticket: &str,
    subject: &Managed,
) -> Result<serde_json::Value, Hold> {
    let started = begin(
        &mut Journal::open(store, p)?,
        subject,
        ticket,
        &journal::Unavailable,
    )?;
    serde_json::to_value(started).map_err(|_| Hold::Conflict)
}
pub(crate) fn merge(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    ticket: &str,
    case: &str,
    revision: u64,
) -> Result<(), Hold> {
    recover(
        &mut Journal::open(store, p)?,
        ticket,
        case,
        revision,
        &mut journal::Unavailable,
    )
    .map(|_| ())
}

fn recover(
    j: &mut Journal<'_>,
    ticket: &str,
    case_id: &str,
    revision: u64,
    source: &mut impl Sources,
) -> Result<Vec<Route>, Hold> {
    if case_id.trim().is_empty() {
        return Err(Hold::Stale);
    }
    let cut = j
        .rows
        .iter()
        .rev()
        .find_map(|row| match &row.fact {
            Fact::Change(Record(Action::Frozen(cut, _)))
                if cut.policy.case.ticket == ticket && cut.policy.case.revision == revision =>
            {
                Some(cut.clone())
            }
            _ => None,
        })
        .ok_or(Hold::Unverified("frozen case revision"))?;
    let mut routes = vec![];
    for candidate in cut.required.values() {
        let op = journal::key("M06", &(&cut.policy.case, case_id, candidate))?;
        let fact = match j.get(&op, "E201") {
            Some(Fact::Change(Record(Action::Execution(fact, _)))) => fact.clone(),
            None => {
                let Some(fact) = source.execution(case_id, candidate)? else {
                    continue;
                };
                fact
            }
            _ => return Err(Hold::Conflict),
        };
        if fact.case != cut.policy.case || fact.candidate != *candidate {
            return Err(Hold::Stale);
        }
        routes.push(merge_execution(j, &op, &fact, source)?);
    }
    if routes.is_empty() {
        return Err(Hold::Unverified("original GitHub execution"));
    }
    Ok(routes)
}
fn scheduled(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    source: &impl Sources,
) -> Result<Option<ProgramDefinition>, Hold> {
    let Some(op) = source.pending_review(p)? else {
        return Ok(None);
    };
    let mut j = Journal::open(store, p)?;
    freeze_review(&mut j, &op, source)?;
    Ok(Some(j.program))
}
pub(crate) fn review(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
) -> Result<Option<ProgramDefinition>, Hold> {
    scheduled(store, p, &journal::Unavailable)
}
#[cfg(test)]
mod tests;
