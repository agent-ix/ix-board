// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use ix_trace_rs::implements;

use super::{
    Handoffs, Hold, Missing, Operation, OperationRow, Output, OutputId, Projection, Scope,
};
use crate::plan::document::Plan;
use crate::plan::lifecycle::Lifecycle;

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
        let Some(declared) = self.handoffs.output(id) else {
            return Some(Missing::Unverified);
        };
        if !super::write::scope_is_valid(&declared.output.scope) {
            return Some(Missing::Unverified);
        }
        let mut reason = Missing::Unobserved;
        let mut current = None;
        for observation in self
            .handoffs
            .observations
            .iter()
            .filter(|o| o.claim.output == *id && o.at_ms <= self.at)
        {
            if observation.claim.revision != declared.revision
                || observation.claim.scope != declared.output.scope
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
            } else if current.is_some_and(|claim| claim != &observation.claim) {
                return Some(Missing::Conflicting);
            } else {
                current = Some(&observation.claim);
            }
        }
        current.is_none().then_some(reason)
    }

    fn bound(&self, op: &Operation) -> bool {
        self.handoffs.path(&op.change).is_some_and(|path| {
            self.lifecycle
                .is_some_and(|life| life.fingerprint() == path.lifecycle)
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
        let direct = path.operations.iter().find(|step| *step == op);
        let Some(selected) = direct.or_else(|| {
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
        if !self.bound(selected) {
            holds.push(Self::binding_hold(op));
        }
        for need in self.ancestors(Node::Operation(selected), |node| {
            !self.finished_boundary(node)
        }) {
            match need {
                Node::Operation(upstream) if !self.bound(upstream) => {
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
                    .flat_map(|path| &path.operations)
            })
            .map(|op| {
                let completed = self.completed(op);
                let node = Node::Operation(op);
                OperationRow {
                    operation: op.clone(),
                    next: self.next_operation(&op.change) == Some(op),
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
                    holds: self.holds(op),
                }
            })
            .collect();
        Projection {
            at_ms: self.at,
            operations,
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
