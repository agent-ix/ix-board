// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use ix_trace_rs::implements;

use super::{
    Handoffs, Hold, Missing, Observation, Operation, OperationEdge, OperationRow, OperationSubject,
    Output, OutputId, OutputProjection, Projection, Scope,
    bindings::{Bindings, Effect},
};
#[cfg(target_os = "linux")]
use crate::plan::document::Status;
use crate::plan::{
    delivery::First,
    document::{Batch, Plan},
    lifecycle::Lifecycle,
    rules::KindRules,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Node<'a> {
    Operation(&'a Operation),
    Output(&'a OutputId),
    ChangeStart(&'a str),
    ChangeEnd(&'a str),
    BatchStart(&'a str),
    BatchEnd(&'a str),
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Operation(op) => write!(f, "{op}"),
            Self::Output(id) => write!(f, "{id}"),
            Self::ChangeStart(id) => write!(f, "{id} start"),
            Self::ChangeEnd(id) => write!(f, "{id} end"),
            Self::BatchStart(id) => write!(f, "batch {id} start"),
            Self::BatchEnd(id) => write!(f, "batch {id} end"),
        }
    }
}

pub(crate) struct Graph<'a> {
    plan: &'a Plan,
    handoffs: &'a Handoffs,
    lifecycle: Option<&'a Lifecycle>,
    admissions: Option<Bindings>,
    change_bindings: Option<Bindings>,
    build_operations: BTreeSet<String>,
    at: i64,
    needs: BTreeMap<Node<'a>, BTreeSet<Node<'a>>>,
}

impl<'a> Graph<'a> {
    pub(crate) fn new(
        plan: &'a Plan,
        handoffs: &'a Handoffs,
        lifecycle: Option<&'a Lifecycle>,
        at: i64,
    ) -> Self {
        let mut graph = Self {
            plan,
            handoffs,
            lifecycle,
            admissions: None,
            change_bindings: None,
            build_operations: BTreeSet::new(),
            at,
            needs: BTreeMap::new(),
        };
        if !handoffs.is_empty() {
            graph.add_changes();
            graph.add_batches();
            for declaration in &handoffs.outputs {
                let node = Node::Output(&declaration.output.id);
                graph.needs.entry(node).or_default();
                if let Some(op) = &declaration.output.produced_at {
                    graph.edge(Node::Operation(op), node);
                }
            }
            for usage in &handoffs.uses {
                graph.edge(
                    Node::Output(&usage.input),
                    Node::Operation(&usage.operation),
                );
            }
        }
        graph
    }

    pub(crate) fn with_admissions(
        mut self,
        batch: Option<&KindRules>,
        change: Option<&KindRules>,
    ) -> Self {
        if self
            .handoffs
            .paths
            .iter()
            .any(|path| path.change_binding_revision.is_some() || !path.admissions.is_empty())
        {
            self.change_bindings = change.and_then(|rules| Bindings::load(rules).ok());
        }
        if !self
            .handoffs
            .paths
            .iter()
            .any(|path| !path.admissions.is_empty())
        {
            return self;
        }
        self.admissions = batch.and_then(|rules| Bindings::load(rules).ok());
        if let Some(change) = change {
            let stage = serde_json::json!({"stage": "code"});
            self.build_operations.extend(
                change
                    .pack
                    .operations
                    .iter()
                    .filter(|(_, op)| {
                        op.on
                            .iter()
                            .any(|trigger| trigger.matches("plan.dispatch_recorded", &stage))
                    })
                    .map(|(name, _)| name.clone()),
            );
        }
        if let (Some(batch), Some(change)) = (&self.admissions, &self.change_bindings) {
            let mut edges = Vec::new();
            for path in &self.handoffs.paths {
                let stage = serde_json::json!({"stage": "code"});
                let start = change
                    .for_effect(Effect::StartBuild, OperationSubject::Change)
                    .map(|binding| binding.operation(&path.change))
                    .find_map(|op| path.operations.iter().find(|step| **step == op));
                if let Some(start) = start {
                    let code = |op: &&Operation| {
                        batch.matching(op).is_some_and(|binding| {
                            binding.triggered("plan.dispatch_recorded", &stage)
                        })
                    };
                    let actual: Vec<_> = path
                        .admissions
                        .iter()
                        .filter(code)
                        .filter(|op| self.handoffs.admitted.contains(op))
                        .collect();
                    if actual.is_empty() {
                        if let Some(next) = self.member_route(path).into_iter().find(code) {
                            edges.push((next, start));
                        } else {
                            // An older plan may not identify the route already taken.
                            edges.extend(path.admissions.iter().filter(code).map(|op| (op, start)));
                        }
                    } else {
                        edges.extend(actual.into_iter().map(|op| (op, start)));
                    }
                }
            }
            for (first, after) in edges {
                self.edge(Node::Operation(first), Node::Operation(after));
            }
        }
        self
    }

    fn edge(&mut self, first: Node<'a>, after: Node<'a>) {
        self.needs.entry(first).or_default();
        self.needs.entry(after).or_default().insert(first);
    }

    fn add_changes(&mut self) {
        for change in &self.plan.changes {
            let id = change.ticket.as_str();
            let first = Node::ChangeStart(id);
            let mut previous = first;
            if let Some(path) = self.handoffs.path(id) {
                for admission in &path.admissions {
                    self.edge(first, Node::Operation(admission));
                    for earlier in path.admissions.iter().filter(|op| op.to == admission.from) {
                        self.edge(Node::Operation(earlier), Node::Operation(admission));
                    }
                }
                for operation in &path.operations {
                    let next = Node::Operation(operation);
                    self.edge(previous, next);
                    previous = next;
                }
            }
            self.edge(previous, Node::ChangeEnd(id));
            if let Some(radius) = &change.radius {
                for dep in &radius.depends_on {
                    self.edge(Node::ChangeEnd(dep), first);
                }
            }
        }
    }

    fn add_batches(&mut self) {
        for batch in &self.plan.batches {
            // Ended batches retain history but have no open scheduling constraints.
            if batch.status.ended {
                continue;
            }
            let name = batch.name.as_str();
            let start = Node::BatchStart(name);
            let end = Node::BatchEnd(name);
            self.edge(start, end);
            for member in &batch.members {
                self.edge(start, Node::ChangeStart(member));
                self.edge(Node::ChangeEnd(member), end);
            }
            for dep in &batch.waits_on {
                self.edge(Node::BatchEnd(dep), start);
            }
        }
    }

    /// Removes nodes in prerequisite order, then follows the stuck nodes to an actual cycle.
    #[implements("FR-075-AC-30", "FR-081-AC-9")]
    pub(crate) fn cycle(&self) -> Option<String> {
        let (_, left) = self.levels(|_| Some(0), |_| false);
        let mut node = *left.first()?;
        let mut path = Vec::new();
        while !path.contains(&node) {
            path.push(node);
            node = *self
                .needs
                .get(&node)?
                .iter()
                .find(|need| left.contains(need))?;
        }
        path.push(node);
        let first = path.iter().position(|item| *item == node)?;
        Some(
            path[first..]
                .iter()
                .rev()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" → "),
        )
    }

    fn ancestors<'b>(
        &self,
        node: Node<'b>,
        traverse: impl Fn(Node<'b>) -> bool,
    ) -> BTreeSet<Node<'b>>
    where
        'a: 'b,
    {
        let mut seen = BTreeSet::new();
        let mut visit = vec![node];
        while let Some(current) = visit.pop() {
            if seen.insert(current)
                && traverse(current)
                && let Some(needs) = self.needs.get(&current)
            {
                visit.extend(needs.iter().copied());
            }
        }
        seen.remove(&node);
        seen
    }

    pub(super) fn may_attest(&self, output: &Output, issuer: &str) -> bool {
        if !output.issuer.eq_ignore_ascii_case(issuer) {
            return false;
        }
        let Scope::WitnessedProof { executor, .. } = &output.scope else {
            return true;
        };
        let responsible = |change: &str| {
            self.plan
                .change(change)
                .and_then(|c| c.status.lane.as_deref())
                .is_some_and(|lane| lane.eq_ignore_ascii_case(issuer))
        };
        !executor.eq_ignore_ascii_case(issuer)
            && !output.owner.eq_ignore_ascii_case(issuer)
            && !responsible(&output.id.provider)
            && !self
                .handoffs
                .uses
                .iter()
                .any(|usage| usage.input == output.id && responsible(&usage.operation.change))
    }

    fn missing(&self, id: &OutputId) -> Option<Missing> {
        self.accepted(id).err()
    }

    /// When the observation that meets the output now was recorded.
    pub(crate) fn observed_at(&self, id: &OutputId) -> Option<i64> {
        self.accepted(id).ok().map(|observation| observation.at_ms)
    }

    /// Whether the waits of the open work lead back to themselves once each ticket also waits for
    /// `before`, the tickets and outputs that its delivery records put ahead of it.
    #[implements("FR-097-AC-7")]
    pub(crate) fn cycle_with(
        plan: &'a Plan,
        before: impl IntoIterator<Item = (First, &'a str)>,
    ) -> Option<String> {
        let mut graph = Self::new(plan, &plan.handoffs, None, 0);
        if plan.handoffs.is_empty() {
            graph.add_changes();
            graph.add_batches();
        }
        for (first, after) in before {
            let first = match &first {
                First::Ticket(id) => plan.change(id).map(|c| Node::ChangeEnd(&c.ticket)),
                First::Output(id) => plan
                    .handoffs
                    .output(id)
                    .map(|declared| Node::Output(&declared.output.id)),
            };
            if let Some(first) = first {
                graph.edge(first, Node::ChangeStart(after));
            }
        }
        // What is over keeps its records and holds nothing.
        let over = |node: &Node<'_>| {
            matches!(node, Node::ChangeStart(id) | Node::ChangeEnd(id)
                if plan.change(id).is_some_and(|change| change.status.ended))
        };
        graph.needs.retain(|node, needs| {
            needs.retain(|need| !over(need));
            !over(node)
        });
        graph.cycle()
    }

    /// The observation that meets the declared output now, or why none does.
    fn accepted(&self, id: &OutputId) -> Result<&'a Observation, Missing> {
        let Some(declared) = self.handoffs.output(id) else {
            return Err(Missing::Unverified);
        };
        if !super::write::scope_is_valid(&declared.output.scope) {
            return Err(Missing::Unverified);
        }
        let mut reason = Missing::Unobserved;
        let mut current: Option<&Observation> = None;
        for observation in self
            .handoffs
            .observations
            .iter()
            .filter(|o| o.claim.output == *id && o.at_ms <= self.at)
        {
            if observation.claim.revision != declared.revision
                || observation.claim.scope != declared.output.scope
                || !super::write::source_matches(&observation.claim)
                || self.handoffs.requires_provenance(id)
                    && (observation.claim.source.is_none()
                        || observation.claim.occurred_at.is_none())
                || observation
                    .claim
                    .occurred_at
                    .is_some_and(|at| at.millis() > observation.at_ms)
                || !self.may_attest(&declared.output, &observation.issuer)
            {
                reason = Missing::Unverified;
            } else if observation.withdrawn {
                reason = Missing::Withdrawn;
            } else if observation
                .claim
                .expires_at_ms
                .is_some_and(|time| time <= self.at)
            {
                reason = Missing::Expired;
            } else if current.is_some_and(|earlier| earlier.claim != observation.claim) {
                return Err(Missing::Conflicting);
            } else {
                current = Some(observation);
            }
        }
        current.ok_or(reason)
    }

    /// Every named output an operation of a declared path needs, directly or through its earlier
    /// operations, with the observation that meets it or why none does.
    #[cfg(target_os = "linux")]
    #[implements("FR-094-AC-3", "FR-094-AC-4")]
    pub(super) fn required<'b>(
        &self,
        op: &'b Operation,
    ) -> Vec<(&'b OutputId, Result<&'a Observation, Missing>)>
    where
        'a: 'b,
    {
        self.ancestors(Node::Operation(op), |node| !self.finished_boundary(node))
            .into_iter()
            .filter_map(|need| match need {
                Node::Output(id) => Some((id, self.accepted(id))),
                _ => None,
            })
            .collect()
    }

    /// Whether the item that moves is in the source state of `op`, or in its target state, however
    /// it got there. A member is in the target state only when the plan recorded its admission.
    /// An ended or waiting change, and a member of an ended or waiting batch, is in neither.
    #[cfg(target_os = "linux")]
    #[implements("FR-094-AC-5")]
    pub(super) fn current(&self, op: &Operation) -> bool {
        let open = |status: &&Status| !status.ended && status.wait.is_none();
        let Some(change) = self.plan.status(&op.change).filter(open) else {
            return false;
        };
        if op.subject.is_change() {
            return change.state == op.from || change.state == op.to;
        }
        self.live_batch(&op.change)
            .map(|batch| &batch.status)
            .filter(open)
            .is_some_and(|batch| {
                batch.state == op.from
                    || batch.state == op.to && self.handoffs.admitted.contains(op)
            })
    }

    /// The open batch that holds `ticket`.
    pub(super) fn live_batch(&self, ticket: &str) -> Option<&'a Batch> {
        self.plan.batches.iter().find(|batch| {
            !batch.status.ended && batch.members.iter().any(|member| member == ticket)
        })
    }

    fn bound(&self, op: &Operation) -> bool {
        self.handoffs.path(&op.change).is_some_and(|path| {
            if op.subject == OperationSubject::BatchMember {
                return self.admissions.as_ref().is_some_and(|bindings| {
                    path.admission_revision.as_ref() == Some(&bindings.revision)
                        && bindings.matching(op).is_some()
                });
            }
            self.lifecycle
                .is_some_and(|life| life.fingerprint() == path.lifecycle)
                && path
                    .change_binding_revision
                    .as_ref()
                    .is_none_or(|revision| {
                        self.change_bindings
                            .as_ref()
                            .is_some_and(|bindings| &bindings.revision == revision)
                    })
        })
    }

    /// Whether the member admissions that `op` follows are in the graph. Without their export the
    /// build start has no edge to them, and their inputs would drop out of its prerequisites.
    fn admission_bound(&self, op: &Operation) -> bool {
        self.handoffs.path(&op.change).is_none_or(|path| {
            path.admissions.is_empty()
                || !(self.build_operations.contains(&op.operation)
                    || self.change_bindings.as_ref().is_some_and(|bindings| {
                        bindings
                            .matching(op)
                            .is_some_and(|binding| binding.is_before(Effect::StartBuild))
                    }))
                || self
                    .admissions
                    .as_ref()
                    .is_some_and(|model| Some(&model.revision) == path.admission_revision.as_ref())
        })
    }

    fn binding_hold(op: &Operation) -> Hold {
        Hold {
            operation: op.clone(),
            input: None,
            owner: None,
            expected: None,
            declared_at: None,
            reason: Missing::LifecycleUnavailable,
        }
    }

    #[implements("FR-075-AC-32", "FR-081-AC-9")]
    pub(crate) fn holds(&self, op: &Operation) -> Vec<Hold> {
        let Some(path) = self.handoffs.path(&op.change) else {
            return Vec::new();
        };
        // Late discoveries can jump from before a named stage to its destination. Use the
        // named destination's full prerequisites for that jump. An ordinary recovery back to
        // an earlier state does not advance along the selected path.
        let from = path.operations.iter().position(|step| step.from == op.from);
        let direct = path.all_operations().find(|step| *step == op);
        let Some(selected) = direct.or_else(|| {
            if !op.subject.is_change() {
                return None;
            }
            path.operations
                .iter()
                .skip(from.unwrap_or(0))
                .find(|step| step.to == op.to)
        }) else {
            let backwards = from.is_some_and(|from| {
                path.operations
                    .iter()
                    .take(from)
                    .any(|step| step.from == op.to)
            });
            let waiting = self
                .lifecycle
                .is_some_and(|lifecycle| lifecycle.return_operation(&op.to).is_some());
            if backwards || waiting {
                return Vec::new();
            }
            let mut hold = Self::binding_hold(op);
            if self.bound(op) {
                hold.reason = Missing::OffPath;
            }
            return vec![hold];
        };
        let mut holds = Vec::new();
        if !self.bound(selected) || !self.admission_bound(selected) {
            holds.push(Self::binding_hold(op));
        }
        for need in self.ancestors(Node::Operation(selected), |node| {
            !self.finished_boundary(node)
        }) {
            match need {
                Node::Operation(upstream)
                    if !self.bound(upstream) || !self.admission_bound(upstream) =>
                {
                    let hold = Self::binding_hold(upstream);
                    if !holds.contains(&hold) {
                        holds.push(hold);
                    }
                }
                Node::Output(id) => {
                    if let Some(reason) = self.missing(id) {
                        let declaration = self.handoffs.output(id);
                        holds.push(Hold {
                            operation: op.clone(),
                            input: Some(id.clone()),
                            owner: declaration.map(|declared| declared.output.owner.clone()),
                            expected: declaration.map(|declared| declared.output.scope.clone()),
                            declared_at: declaration.map(|declared| declared.revision),
                            reason,
                        });
                    }
                }
                _ => {}
            }
        }
        holds
    }

    pub(crate) fn next_holds(&self, ticket: &str) -> Vec<Hold> {
        self.next_operation(ticket)
            .map_or_else(Vec::new, |op| self.holds(op))
    }

    pub(crate) fn member_hold(
        &self,
        members: &[String],
        applies: impl Fn(&Operation) -> bool,
    ) -> Option<Hold> {
        members
            .iter()
            .filter_map(|member| self.handoffs.path(member))
            .flat_map(|path| &path.admissions)
            .filter(|op| applies(op))
            .find_map(|op| self.holds(op).into_iter().next())
    }

    fn next_operation(&self, ticket: &str) -> Option<&Operation> {
        let status = self.plan.status(ticket).filter(|status| !status.ended)?;
        self.handoffs.path(ticket).and_then(|path| {
            path.operations
                .iter()
                .find(|op| op.from == status.state)
                .or_else(|| path.operations.first().filter(|op| !self.bound(op)))
        })
    }

    fn completed(&self, op: &Operation) -> bool {
        if op.subject == OperationSubject::BatchMember {
            return self.handoffs.admitted.contains(op)
                || self
                    .member_state(&op.change)
                    .is_some_and(|state| state == op.to);
        }
        self.plan.status(&op.change).is_some_and(|status| {
            let state = status
                .wait
                .as_ref()
                .map_or(&status.state, |wait| &wait.resumes_to);
            self.handoffs.path(&op.change).is_some_and(|path| {
                path.operations
                    .iter()
                    .skip_while(|step| *step != op)
                    .any(|step| &step.to == state)
            })
        })
    }

    fn member_state(&self, ticket: &str) -> Option<&str> {
        self.live_batch(ticket).map(|batch| {
            batch
                .status
                .wait
                .as_ref()
                .map_or(batch.status.state.as_str(), |wait| &wait.resumes_to)
        })
    }

    fn member_route(&self, path: &'a super::ForwardPath) -> Vec<&'a Operation> {
        let Some(first) = path.admissions.first() else {
            return Vec::new();
        };
        let mut state = self.member_state(&path.change).unwrap_or(&first.from);
        let mut seen = BTreeSet::new();
        let mut route = Vec::new();
        while seen.insert(state)
            && let Some(step) = path.admissions.iter().find(|step| step.from == state)
        {
            route.push(step);
            state = &step.to;
        }
        route
    }

    fn delay(&self, node: Node<'a>) -> Option<usize> {
        match node {
            Node::Operation(op) if self.bound(op) => Some(usize::from(!self.completed(op))),
            Node::Operation(_) => None,
            Node::Output(id) => {
                let known = self.handoffs.output(id)?;
                if self.missing(id).is_none() {
                    Some(0)
                } else {
                    known
                        .output
                        .produced_at
                        .as_ref()
                        .map(|op| usize::from(self.completed(op)))
                }
            }
            Node::ChangeEnd(id) => self
                .plan
                .change(id)
                .map(|c| usize::from(!c.status.ended && self.handoffs.path(id).is_none())),
            Node::BatchEnd(id) => self
                .plan
                .batch(id)
                .map(|batch| usize::from(!batch.status.ended && batch.members.is_empty())),
            Node::BatchStart(_) | Node::ChangeStart(_) => Some(0),
        }
    }

    fn levels(
        &self,
        delay: impl Fn(Node<'a>) -> Option<usize>,
        already_finished: impl Fn(Node<'a>) -> bool,
    ) -> (BTreeMap<Node<'a>, usize>, BTreeSet<Node<'a>>) {
        let mut available = BTreeMap::new();
        let mut left: BTreeSet<_> = self.needs.keys().copied().collect();
        loop {
            let before = left.len();
            left.retain(|node| {
                let Some(extra) = delay(*node) else {
                    return true;
                };
                if already_finished(*node) {
                    available.insert(*node, 0);
                    return false;
                }
                let satisfied_output =
                    matches!(node, Node::Output(id) if self.missing(id).is_none());
                let Some(prior) = self.needs[node]
                    .iter()
                    .map(|need| available.get(need).copied())
                    .collect::<Option<Vec<_>>>()
                else {
                    return true;
                };
                // A valid observation can release an output early even if its producer's plan
                // state is behind. A missing ancestor must still be evaluated.
                let level = if satisfied_output
                    && self
                        .ancestors(*node, |n| !already_finished(n))
                        .iter()
                        .all(|need| !matches!(need, Node::Output(id) if self.missing(id).is_some()))
                {
                    0
                } else {
                    prior.into_iter().max().unwrap_or(0)
                };
                available.insert(*node, level + extra);
                false
            });
            if before == left.len() {
                return (available, left);
            }
        }
    }

    #[implements("FR-090-AC-15")]
    pub(crate) fn projection(&self) -> Projection {
        let (levels, _) = self.levels(|node| self.delay(node), |node| self.finished_boundary(node));
        let mut seen = BTreeSet::new();
        let mut edges = Vec::new();
        for (node, prerequisites) in &self.needs {
            let Node::Operation(to) = node else { continue };
            for prior in prerequisites {
                let (from, input, missing) = match prior {
                    Node::Operation(op) => (Some((*op).clone()), None, None),
                    Node::Output(id) => (
                        self.handoffs
                            .output(id)
                            .and_then(|entry| entry.output.produced_at.clone()),
                        Some((*id).clone()),
                        self.missing(id),
                    ),
                    _ => continue,
                };
                edges.push(OperationEdge {
                    from,
                    to: (*to).clone(),
                    input,
                    missing,
                });
            }
        }
        let operations = self
            .plan
            .batches
            .iter()
            .filter(|batch| !batch.status.ended)
            .flat_map(|batch| &batch.members)
            .chain(self.plan.changes.iter().map(|change| &change.ticket))
            .filter(|change| seen.insert(*change))
            .flat_map(|change| {
                self.handoffs
                    .path(change)
                    .into_iter()
                    .flat_map(super::ForwardPath::all_operations)
            })
            .map(|op| {
                let completed = self.completed(op);
                let node = Node::Operation(op);
                let member_route = self
                    .handoffs
                    .path(&op.change)
                    .map(|path| self.member_route(path))
                    .unwrap_or_default();
                let alternative = op.subject == OperationSubject::BatchMember
                    && !completed
                    && !member_route.contains(&op);
                OperationRow {
                    operation: op.clone(),
                    next: if op.subject == OperationSubject::BatchMember {
                        member_route.first() == Some(&op)
                    } else {
                        self.next_operation(&op.change) == Some(op)
                    },
                    batch: self
                        .plan
                        .batches
                        .iter()
                        .find(|batch| !batch.status.ended && batch.members.contains(&op.change))
                        .map(|b| b.name.clone()),
                    ancestors: self
                        .ancestors(node, |_| true)
                        .into_iter()
                        .filter_map(|n| match n {
                            Node::Operation(earlier) => Some(earlier.clone()),
                            _ => None,
                        })
                        .collect(),
                    wave: (!completed).then(|| levels.get(&node).copied()).flatten(),
                    completed,
                    alternative,
                    holds: self.holds(op),
                    predecessors: edges
                        .iter()
                        .filter(|edge| edge.to == *op)
                        .filter_map(|edge| edge.from.clone())
                        .collect(),
                    inputs: edges
                        .iter()
                        .filter(|edge| edge.to == *op)
                        .filter_map(|edge| edge.input.clone())
                        .collect(),
                    successors: edges
                        .iter()
                        .filter(|edge| edge.from.as_ref() == Some(op))
                        .map(|edge| edge.to.clone())
                        .collect(),
                    planned_state: if op.subject.is_change() {
                        self.plan
                            .status(&op.change)
                            .map(|status| status.state.clone())
                    } else {
                        self.member_state(&op.change).map(str::to_owned)
                    },
                    observed_state: None,
                    resources: self
                        .handoffs
                        .resource_needs
                        .iter()
                        .filter(|need| need.operation == *op)
                        .cloned()
                        .collect(),
                    forecasts: Vec::new(),
                    forecast_status: None,
                    dispatch_stage: self
                        .admissions
                        .as_ref()
                        .and_then(|rules| rules.matching(op))
                        .and_then(|entry| entry.dispatch_stage()),
                }
            })
            .collect();
        Projection {
            at_ms: self.at,
            operations,
            identity: None,
            delivery_waves: self.handoffs.waves.clone(),
            reservations: self
                .handoffs
                .reservations
                .iter()
                .filter(|reservation| {
                    reservation.recorded_at.millis() <= self.at
                        && reservation
                            .withdrawn_at
                            .is_none_or(|at| self.at < at.millis())
                        && reservation.window.observed_at <= reservation.recorded_at
                        && reservation.window.from < reservation.window.until
                        && self
                            .handoffs
                            .resource_needs
                            .contains(&reservation.window.need)
                        && self.handoffs.environments.iter().any(|environment| {
                            environment.id == reservation.window.need.resource
                                && environment.owner.eq_ignore_ascii_case(&reservation.owner)
                                && environment.source == reservation.window.source
                        })
                })
                .cloned()
                .collect(),
            edges,
            outputs: self
                .handoffs
                .outputs
                .iter()
                .map(|declaration| {
                    let id = &declaration.output.id;
                    OutputProjection {
                        declaration: declaration.clone(),
                        missing: self.missing(id),
                        legacy_observations: self
                            .handoffs
                            .observations
                            .iter()
                            .filter(|observation| {
                                observation.claim.output == *id
                                    && observation.at_ms <= self.at
                                    && (observation.claim.source.is_none()
                                        || observation.claim.occurred_at.is_none())
                            })
                            .count(),
                        observations: self
                            .handoffs
                            .observations
                            .iter()
                            .filter(|observation| {
                                observation.claim.output == *id && observation.at_ms <= self.at
                            })
                            .cloned()
                            .collect(),
                        paths: self.downstream(id),
                    }
                })
                .collect(),
        }
    }

    pub(crate) fn identity(
        &self,
        program: crate::factory::model::ProgramId,
        revision: Option<u64>,
        at: crate::factory::model::Timestamp,
        known_at: Option<crate::factory::model::Timestamp>,
    ) -> super::ProjectionIdentity {
        super::ProjectionIdentity {
            format: "factory-operation-projection/1".into(),
            program,
            revision,
            at,
            known_at,
            lifecycle: self
                .lifecycle
                .map(|lifecycle| lifecycle.fingerprint().to_owned()),
            admissions: self.admissions.as_ref().map(|model| model.revision.clone()),
        }
    }

    fn finished_boundary(&self, node: Node<'_>) -> bool {
        match node {
            Node::ChangeEnd(id) => self
                .plan
                .change(id)
                .is_some_and(|change| change.status.ended),
            Node::BatchEnd(id) => self.plan.batch(id).is_some_and(|batch| batch.status.ended),
            _ => false,
        }
    }

    #[implements("FR-075-AC-31")]
    pub(crate) fn downstream(&self, input: &OutputId) -> Vec<Vec<Operation>> {
        let mut dependants: BTreeMap<Node<'_>, Vec<Node<'_>>> = BTreeMap::new();
        for (dependent, prerequisites) in &self.needs {
            for prerequisite in prerequisites {
                dependants
                    .entry(*prerequisite)
                    .or_default()
                    .push(*dependent);
            }
        }
        let mut seen = BTreeSet::new();
        let mut open = VecDeque::from([(Node::Output(input), Vec::new())]);
        let mut paths = Vec::new();
        while let Some((node, mut path)) = open.pop_front() {
            if !seen.insert(node) {
                continue;
            }
            if let Node::Operation(op) = node {
                path.push(op.clone());
                paths.push(path.clone());
            }
            if let Some(next) = dependants.get(&node) {
                open.extend(next.iter().map(|dependent| (*dependent, path.clone())));
            }
        }
        paths
    }
}
