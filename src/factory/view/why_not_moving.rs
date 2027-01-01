// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The common dispatch decision and its supporting observations (FR-090).
use super::builds::{Builds, Capacity, Phase};
use super::coverage::{CoverageReport, Freshness, SourceHealth};
use crate::factory::event::{Event, Payload, ReviewVerdict};
use crate::factory::model::{BuildRef, CommitId, PullRequestRef, Repository, Source, Subject};
use crate::plan::delivery::{Held, State};
use crate::plan::document::{Change, Kind, Plan, Wait};
use crate::plan::queue::Footprint;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A dispatch hold, in decision order.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "hold", rename_all = "snake_case", deny_unknown_fields)]
pub enum Hold {
    /// The exact operation's named input is still unmet.
    NamedHandoff {
        handoff: Box<crate::plan::handoff::Hold>,
    },
    /// A deliverable the ticket needs is not at the level it needs.
    DeliverableOpen {
        need: Box<crate::plan::delivery::OpenNeed>,
    },
    /// A milestone that opens the work is not reached.
    MilestoneOpen {
        milestone: Box<crate::plan::delivery::OpenMilestone>,
    },
    /// A prerequisite and the source declaring it.
    DependencyOpen {
        ticket: String,
        state: String,
        source: Source,
    },
    /// The explicit batch order.
    WaitsOnBatch { batch: String },
    /// The specific conflicting paths.
    FileConflict { with: String, files: Vec<String> },
    /// Another item occupies the assigned lane.
    LaneBusy { lane: String, with: String },
    /// A build is waiting for admission.
    HostCapacity {
        request: BuildRef,
        cause: Option<String>,
        units: Option<u32>,
        memory_bytes: Option<u64>,
        hosts: BTreeMap<String, Capacity>,
    },
    /// The current head has an outstanding request.
    ReviewPending {
        pull_request: PullRequestRef,
        head: CommitId,
    },
    /// Review findings await disposition.
    FindingsOpen {
        pull_request: PullRequestRef,
        head: CommitId,
    },
    /// A reserved merge slot.
    MergePosition {
        group: String,
        ahead: Vec<String>,
        base: Option<String>,
    },
    /// A recorded wait.
    ManualHold { wait: Wait },
    /// A missing adapter leaves a decision unknown.
    SourceMissing { source: Source },
}

/// The open items and the ordered evidence for withholding each.
pub type Holds = BTreeMap<String, Vec<Hold>>;

/// Input shared by dispatch and the read model.
#[derive(Clone, Default)]
pub(crate) struct Evidence {
    change_rules: Option<std::sync::Arc<crate::plan::rules::KindRules>>,
    assigned_at: BTreeMap<String, i64>,
    pub(super) holds: Holds,
    pub(super) pulls: BTreeMap<String, BTreeSet<PullRequestRef>>,
    /// The moment the read is for, when it is known.
    pub(super) at: Option<i64>,
}

impl Evidence {
    #[implements("FR-097-AC-8")]
    pub(crate) fn with_change_rules(
        mut self,
        rules: Option<&crate::plan::rules::KindRules>,
    ) -> Self {
        self.change_rules = rules.cloned().map(std::sync::Arc::new);
        self
    }

    #[implements("FR-090-AC-15")]
    pub(crate) fn include_handoffs(&mut self, projection: &crate::plan::handoff::Projection) {
        for row in &projection.operations {
            let change = &row.operation.change;
            if row.next && !row.holds.is_empty() {
                self.holds.entry(change.clone()).or_default().extend(
                    row.holds.iter().cloned().map(|handoff| Hold::NamedHandoff {
                        handoff: Box::new(handoff),
                    }),
                );
            }
        }
    }

    pub(crate) fn at(mut self, at: i64) -> Self {
        self.at = Some(at);
        self
    }

    /// Whether this exact change still occupies its files in the dispatch projection.
    #[implements("FR-090-AC-19")]
    pub(crate) fn reserves_files(&self, plan: &Plan, change: &Change) -> bool {
        let status = &change.status;
        if status.ended || self.is_final_or_merged(change) {
            return false;
        }
        let last_work = self
            .assigned_at
            .get(&change.ticket)
            .copied()
            .unwrap_or(status.since_ms)
            .max(status.since_ms);
        let mut landed = false;
        for batch in plan
            .batches
            .iter()
            .filter(|batch| batch.members.contains(&change.ticket))
        {
            if !batch.status.ended {
                return true;
            }
            landed |= batch.facts.get("landed") == Some(&true)
                && batch.status.since_ms > last_work
                && !plan.history.iter().any(|entry| {
                    entry.item == change.ticket
                        && entry.operation.as_deref() == Some("assign")
                        && entry.at_ms >= batch.status.since_ms
                });
        }
        !landed
    }

    fn is_final_or_merged(&self, change: &Change) -> bool {
        let Some(rules) = &self.change_rules else {
            return false;
        };
        let state = &change.status.state;
        change.status.lifecycle == rules.lifecycle.id
            && rules.lifecycle.states.contains(state)
            && (rules.lifecycle.is_final(state)
                || rules
                    .pack
                    .late_discovery
                    .iter()
                    .any(|entry| entry.to == *state && entry.sets.get("merged") == Some(&true))
                || rules.lifecycle.operations_into(state).any(|operation| {
                    rules
                        .pack
                        .operations
                        .get(operation)
                        .is_some_and(|entry| entry.sets.get("merged") == Some(&true))
                }))
    }

    pub(crate) fn partial_batch(&self, plan: &Plan, id: &str) -> bool {
        plan.batch(id).is_some_and(|b| {
            (!plan.delivery.is_empty() && {
                let state = State::new(plan, self.at).with_rules(self.change_rules.as_deref());
                b.members.iter().any(|t| {
                    plan.status(t).is_some_and(|s| !s.ended)
                        && state.holds(t).iter().any(|held| !within(held, &b.members))
                })
            }) || b.members.iter().any(|t| {
                plan.status(t).is_some_and(|s| !s.ended && s.wait.is_some())
                    || self.holds.get(t).is_some_and(|list| {
                        list.iter().any(|h| {
                            matches!(h, Hold::DependencyOpen { .. } | Hold::NamedHandoff { .. })
                        })
                    })
            }) || b.members.iter().any(|t| {
                plan.change(t)
                    .and_then(|c| c.radius.as_ref())
                    .is_some_and(|r| {
                        r.depends_on
                            .iter()
                            .any(|d| plan.status(d).is_some_and(|s| !s.ended))
                    })
            })
        })
    }
}

/// Waits entered by a lane, in order of specificity. A partial batch gives
/// its independent members a separate offer; a batch's own wait still gates each.
pub(crate) fn recorded_waits<'a>(plan: &'a Plan, id: &'a str) -> Vec<(&'a str, &'a Wait)> {
    let Some(status) = plan.status(id).filter(|s| !s.ended) else {
        return Vec::new();
    };
    let mut waits: Vec<_> = status.wait.iter().map(|wait| (id, wait)).collect();
    if let Some(batch) = plan.batch(id) {
        // A held ticket may be left out of a partial offer, never worked inside it.
        for member in &batch.members {
            if let Some(wait) = plan
                .status(member)
                .filter(|s| !s.ended)
                .and_then(|s| s.wait.as_ref())
            {
                waits.push((member.as_str(), wait));
            }
        }
    } else if plan.change(id).is_some() {
        for batch in &plan.batches {
            if !batch.status.ended
                && batch.members.iter().any(|member| member == id)
                && let Some(wait) = &batch.status.wait
                && wait.target() != Some(id)
            {
                waits.push((batch.name.as_str(), wait));
            }
        }
    }
    waits
}

/// Whether nothing but `members` will release the hold, so work on them together is not held.
#[implements("FR-098-AC-9")]
fn within<T: AsRef<str>>(held: &Held, members: impl IntoIterator<Item = T> + Clone) -> bool {
    held.missing().is_empty()
        && held.tickets().iter().all(|ticket| {
            members
                .clone()
                .into_iter()
                .any(|member| member.as_ref() == ticket)
        })
}

/// Return every reason this item cannot move, in the same order in both consumers.
#[implements(
    "FR-090-AC-5",
    "FR-090-AC-6",
    "FR-090-AC-7",
    "FR-090-AC-18",
    "FR-090-AC-19",
    "FR-098-AC-2"
)]
pub(crate) fn eligibility(
    plan: &Plan,
    id: &str,
    busy: &[(String, Footprint)],
    evidence: &Evidence,
) -> Vec<Hold> {
    let Some(status) = plan.status(id) else {
        return Vec::new();
    };
    let footprint = Footprint::of(plan, id);
    let mut holds = Vec::new();
    let delivery = (!plan.delivery.is_empty())
        .then(|| State::new(plan, evidence.at).with_rules(evidence.change_rules.as_deref()));
    for ticket in &footprint.tickets {
        let open = plan.status(ticket).is_some_and(|s| !s.ended);
        if let Some(delivery) = delivery.as_ref().filter(|_| open) {
            holds.extend(
                delivery
                    .holds(ticket)
                    .into_iter()
                    .filter(|held| !within(held, &footprint.tickets))
                    .map(|held| match held {
                        Held::Dependency {
                            id, tickets, owner, ..
                        } => Hold::DependencyOpen {
                            ticket: tickets.into_iter().next().unwrap_or_else(|| ticket.clone()),
                            state: format!("{id} requires {owner}"),
                            source: Source::Plan,
                        },
                        Held::Need(need) => Hold::DeliverableOpen {
                            need: Box::new(need),
                        },
                        Held::Milestone(milestone) => Hold::MilestoneOpen {
                            milestone: Box::new(milestone),
                        },
                    }),
            );
        }
        if let Some(radius) = plan.change(ticket).and_then(|c| c.radius.as_ref()) {
            for dep in &radius.depends_on {
                if !footprint.tickets.contains(dep)
                    && let Some(s) = plan.status(dep).filter(|s| !s.ended)
                {
                    holds.push(Hold::DependencyOpen {
                        ticket: dep.clone(),
                        state: s.state.clone(),
                        source: Source::Plan,
                    });
                }
            }
        }
        if let Some(extra) = evidence.holds.get(ticket) {
            holds.extend(
                extra
                    .iter()
                    .filter(|hold| {
                        !matches!(
                            hold,
                            Hold::SourceMissing {
                                source: Source::Repo
                            }
                        ) || plan
                            .change(ticket)
                            .is_none_or(|change| evidence.reserves_files(plan, change))
                    })
                    .cloned(),
            );
        }
    }
    if let Some(batch) = plan.batch(id) {
        batch_start_holds(plan, &mut holds, batch);
    } else if plan.change(id).is_some() {
        for batch in plan
            .batches
            .iter()
            .filter(|batch| !batch.status.ended && batch.members.iter().any(|member| member == id))
        {
            batch_start_holds(plan, &mut holds, batch);
        }
    }
    if status.lane.is_none() {
        let unfinished = Footprint::unfinished(plan, id, evidence);
        for (with, other) in busy {
            let files = unfinished.shared(other);
            if !files.is_empty() {
                holds.push(Hold::FileConflict {
                    with: with.clone(),
                    files,
                });
            }
        }
    }
    if let Some(lane) = &status.lane
        && let Some((with, _)) = busy.iter().find(|(with, other)| {
            with != id
                && other.tickets.is_disjoint(&footprint.tickets)
                && plan
                    .status(with)
                    .and_then(|s| s.lane.as_ref())
                    .is_some_and(|owner| owner.eq_ignore_ascii_case(lane))
        })
    {
        holds.push(Hold::LaneBusy {
            lane: lane.clone(),
            with: with.clone(),
        });
    }
    if let Some(extra) = evidence
        .holds
        .get(id)
        .filter(|_| !footprint.tickets.contains(id))
    {
        holds.extend(extra.iter().cloned());
    }
    if let Some(group) = plan
        .landing_groups
        .iter()
        .find(|g| !g.status.ended && g.members.iter().any(|m| m.batch == id))
    {
        holds.push(Hold::MergePosition {
            group: group.name.clone(),
            ahead: group
                .members
                .iter()
                .take_while(|m| m.batch != id)
                .map(|m| m.batch.clone())
                .collect(),
            base: group.base.clone(),
        });
    }
    holds.extend(
        recorded_waits(plan, id)
            .into_iter()
            .map(|(_, wait)| Hold::ManualHold { wait: wait.clone() }),
    );
    holds.sort_by_key(|hold| match hold {
        Hold::DependencyOpen { .. }
        | Hold::NamedHandoff { .. }
        | Hold::DeliverableOpen { .. }
        | Hold::MilestoneOpen { .. } => 0,
        Hold::WaitsOnBatch { .. } => 1,
        Hold::FileConflict { .. } => 2,
        Hold::LaneBusy { .. } => 3,
        Hold::HostCapacity { .. } => 4,
        Hold::ReviewPending { .. } => 5,
        Hold::FindingsOpen { .. } => 6,
        Hold::MergePosition { .. } => 7,
        Hold::ManualHold { .. } => 8,
        Hold::SourceMissing { .. } => 9,
    });
    // Several members may depend on the same missing source. Sorting by hold kind
    // alone does not make repetitions adjacent when two sources are missing.
    let mut missing = BTreeSet::new();
    holds.retain(|hold| match hold {
        Hold::SourceMissing { source } => missing.insert(*source),
        _ => true,
    });
    holds.dedup();
    holds
}

/// The holds of work already assigned to `lane`, excluding same-lane contention while lane
/// evidence is available. The plan queue and factory view use the same rule.
#[must_use]
pub(crate) fn eligibility_for_lane(
    plan: &Plan,
    id: &str,
    lane: &str,
    busy: &[(String, Footprint)],
    evidence: &Evidence,
) -> Vec<Hold> {
    let mut holds = eligibility(plan, id, busy, evidence);
    let assigned_here = plan
        .status(id)
        .and_then(|status| status.lane.as_deref())
        .is_some_and(|owner| owner.eq_ignore_ascii_case(lane));
    let lane_source_missing = evidence.holds.values().flatten().any(|hold| {
        matches!(
            hold,
            Hold::SourceMissing {
                source: Source::Lane
            }
        )
    });
    if assigned_here && !lane_source_missing {
        holds.retain(|hold| {
            !matches!(hold, Hold::LaneBusy { lane: held_lane, .. } if held_lane.eq_ignore_ascii_case(lane))
        });
    }
    holds
}

/// Before the first observation there is no gap marker. Only a concrete reference
/// to work needing this adapter makes its silence relevant to dispatch.
#[implements("FR-090-AC-7")]
fn needs_source(plan: &Plan, evidence: &Evidence, id: &str, source: Source) -> bool {
    match source {
        Source::Lane => plan.status(id).is_some_and(|s| s.lane.is_some()),
        Source::Build => plan.batch(id).is_some_and(|batch| {
            batch
                .builds
                .iter()
                .any(|build| build.request.is_some() && build.failed.is_none())
        }),
        Source::Review => evidence.pulls.contains_key(id),
        Source::Tracker => plan
            .change(id)
            .and_then(|change| change.radius.as_ref())
            .is_some_and(|radius| {
                radius
                    .depends_on
                    .iter()
                    .any(|dep| plan.status(dep).is_none())
            }),
        _ => false,
    }
}

fn frozen_pull(value: &str) -> Option<PullRequestRef> {
    let (repository, number) = value.rsplit_once('#')?;
    let (owner, name) = repository.split_once('/')?;
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }
    let number = number.parse::<u64>().ok().filter(|number| *number > 0)?;
    Some(PullRequestRef {
        repository: Repository::new(repository).ok()?,
        number,
    })
}

#[implements("FR-090-AC-18")]
fn repo_unread(
    plan: &Plan,
    evidence: &Evidence,
    id: &str,
    health: &SourceHealth,
    heads: &BTreeMap<PullRequestRef, CommitId>,
) -> bool {
    let unread = |pull: &PullRequestRef| {
        !heads.contains_key(pull)
            || health.gaps.is_empty()
            || health.gaps.iter().any(|gap| {
                gap.repo.as_ref().is_none_or(|scope| {
                    scope.repositories.is_empty()
                        || scope.repositories.iter().any(|repository| {
                            repository
                                .as_str()
                                .eq_ignore_ascii_case(pull.repository.as_str())
                        })
                })
            })
    };
    evidence
        .pulls
        .get(id)
        .is_some_and(|pulls| pulls.iter().any(unread))
        || plan.batch(id).is_some_and(|batch| {
            batch
                .heads
                .keys()
                .any(|key| frozen_pull(key).as_ref().is_none_or(unread))
        })
}

fn batch_start_holds(plan: &Plan, holds: &mut Vec<Hold>, batch: &crate::plan::document::Batch) {
    for other in &batch.waits_on {
        if plan.batch(other).is_none_or(|b| !b.status.ended) {
            holds.push(Hold::WaitsOnBatch {
                batch: other.clone(),
            });
        }
    }
}

#[implements("FR-090-AC-5", "FR-090-AC-7", "FR-090-AC-18", "FR-090-AC-19")]
pub(super) fn evidence(
    plan: &Plan,
    events: &[&Event],
    builds: &Builds,
    coverage: &CoverageReport,
) -> Evidence {
    let mut result = Evidence::default();
    let mut blockers = BTreeSet::new();
    let mut reviews = BTreeMap::new();
    let mut heads = BTreeMap::new();
    for event in events {
        for subject in std::iter::once(&event.subject).chain(&event.related) {
            if let Subject::Change(ticket) = subject
                && let Some(pr) = super::pull(event)
            {
                result
                    .pulls
                    .entry(ticket.to_string())
                    .or_default()
                    .insert(pr);
            }
        }
        match (&event.subject, &event.payload) {
            (_, Payload::PlanAssigned(assignment)) if assignment.lane.is_some() => {
                let at = super::time(event).millis();
                result
                    .assigned_at
                    .entry(assignment.item.to_string())
                    .and_modify(|last| *last = (*last).max(at))
                    .or_insert(at);
            }
            (Subject::Change(t), Payload::TrackerBlockerAdded(b)) => {
                blockers.insert((t.to_string(), b.blocker.to_string()));
            }
            (Subject::Change(t), Payload::TrackerBlockerRemoved(b)) => {
                blockers.remove(&(t.to_string(), b.blocker.to_string()));
            }
            (Subject::Change(t), Payload::TrackerTicketClosed(_)) => {
                blockers.retain(|(_, b)| b != t.as_str())
            }
            (Subject::PullRequest(pr), Payload::RepoPullOpened(o)) => {
                heads.insert(pr.clone(), o.head.clone());
                if let Some(t) = &o.ticket {
                    result
                        .pulls
                        .entry(t.to_string())
                        .or_default()
                        .insert(pr.clone());
                }
            }
            (Subject::PullRequest(pr), Payload::RepoPushed(p)) => {
                heads.insert(pr.clone(), p.head.clone());
            }
            (_, Payload::ReviewRequested(r)) => {
                reviews.insert(
                    (r.pull_request.clone(), r.head.clone(), r.method.clone()),
                    Hold::ReviewPending {
                        pull_request: r.pull_request.clone(),
                        head: r.head.clone(),
                    },
                );
            }
            (_, Payload::ReviewRecorded(r)) => {
                let key = (r.pull_request.clone(), r.head.clone(), r.method.clone());
                if r.verdict == ReviewVerdict::Findings || r.findings > 0 {
                    reviews.insert(
                        key,
                        Hold::FindingsOpen {
                            pull_request: r.pull_request.clone(),
                            head: r.head.clone(),
                        },
                    );
                } else {
                    reviews.remove(&key);
                }
            }
            (_, Payload::ReviewDispositionRecorded(d)) if d.resolved => {
                reviews.remove(&(d.pull_request.clone(), d.head.clone(), d.method.clone()));
            }
            _ => {}
        }
    }
    for (ticket, blocker) in blockers {
        if !plan.status(&blocker).is_some_and(|s| s.ended) {
            result
                .holds
                .entry(ticket)
                .or_default()
                .push(Hold::DependencyOpen {
                    ticket: blocker,
                    state: "open".into(),
                    source: Source::Tracker,
                });
        }
    }
    for ((pr, head, _), hold) in reviews {
        if heads.get(&pr).is_some_and(|current| *current != head) {
            continue;
        }
        for (ticket, pulls) in &result.pulls {
            if pulls.contains(&pr) {
                result
                    .holds
                    .entry(ticket.clone())
                    .or_default()
                    .push(hold.clone());
            }
        }
    }
    for build in &builds.requests {
        if build.phase == Phase::Queued
            || (build.phase == Phase::Admitted && build.wait_cause.is_some())
        {
            for item in build.batches.iter().chain(&build.tickets) {
                result
                    .holds
                    .entry(item.clone())
                    .or_default()
                    .push(Hold::HostCapacity {
                        request: build.request.clone(),
                        cause: build.wait_cause.clone(),
                        units: build.units,
                        memory_bytes: build.memory_bytes,
                        hosts: builds.hosts.clone(),
                    });
            }
        }
    }
    for (source, health) in &coverage.sources {
        if health.freshness != Freshness::Unavailable {
            continue;
        }
        for kind in [Kind::Batch, Kind::Change] {
            for id in plan.ids(kind) {
                let unreadable = !health.gaps.is_empty()
                    && matches!(
                        source,
                        Source::Tracker | Source::Build | Source::Review | Source::Plan
                    );
                if unreadable
                    || needs_source(plan, &result, id, *source)
                    || (*source == Source::Repo && repo_unread(plan, &result, id, health, &heads))
                {
                    result
                        .holds
                        .entry(id.to_owned())
                        .or_default()
                        .push(Hold::SourceMissing { source: *source });
                }
            }
        }
    }
    result
}

#[implements("FR-090-AC-5", "FR-090-AC-6")]
pub(crate) fn explain(
    plan: &Plan,
    evidence: &Evidence,
    rules: &crate::factory::fold::FoldRules,
) -> Holds {
    use crate::factory::fold::FoldKind;
    let evidence = &evidence
        .clone()
        .with_change_rules(rules.of(FoldKind::Change));
    let lifecycle = |id: &str| {
        let kind = match plan.kind(id)? {
            Kind::Batch => FoldKind::Batch,
            Kind::Change => FoldKind::Change,
            Kind::LandingGroup => FoldKind::LandingGroup,
        };
        rules.of(kind).map(|r| &r.lifecycle)
    };
    let ids = plan
        .ids(Kind::Batch)
        .into_iter()
        .chain(plan.ids(Kind::Change))
        .filter(|id| plan.status(id).is_some_and(|s| !s.ended))
        .collect::<Vec<_>>();
    let mut busy = recorded_busy(plan, evidence);
    let mut result = Holds::new();
    let mut candidates = ids;
    candidates.sort_by_key(|id| {
        let status = plan.status(id);
        let stage = lifecycle(id).and_then(|l| {
            l.states
                .iter()
                .position(|s| status.is_some_and(|st| st.state == *s))
        });
        crate::plan::queue::dispatch_rank(
            status.is_some_and(|s| s.lane.is_some()),
            plan.kind(id).unwrap_or(Kind::Change),
            stage,
        )
    });
    for id in candidates {
        let Some(status) = plan.status(id) else {
            continue;
        };
        if lifecycle(id).is_some_and(|l| l.is_final(&status.state)) {
            continue;
        }
        let contained = plan.batches.iter().any(|b| {
            !b.status.ended
                && b.members.iter().any(|m| m == id)
                && !evidence.partial_batch(plan, &b.name)
        });
        let assignable = lifecycle(id).is_none_or(|l| {
            l.return_operation(&status.state).is_none()
                && crate::plan::queue::can_assign(l, &status.state)
        });
        let holds = status.lane.as_deref().map_or_else(
            || eligibility(plan, id, &busy, evidence),
            |lane| eligibility_for_lane(plan, id, lane, &busy, evidence),
        );
        if !holds.is_empty() {
            result.insert(id.to_owned(), holds);
        } else if !contained && assignable && status.lane.is_none() {
            busy.push((id.to_owned(), Footprint::unfinished(plan, id, evidence)));
        }
    }
    result
}

/// Items that already occupy lanes or hold files while they wait to land.
pub(crate) fn recorded_busy(plan: &Plan, evidence: &Evidence) -> Vec<(String, Footprint)> {
    plan.ids(Kind::Batch)
        .into_iter()
        .chain(plan.ids(Kind::Change))
        .filter(|id| {
            plan.status(id).is_some_and(|s| {
                !s.ended
                    && (s.lane.is_some()
                        || plan.landing_groups.iter().any(|group| {
                            !group.status.ended
                                && group.members.iter().any(|member| member.batch == *id)
                        }))
            })
        })
        .map(|id| (id.to_owned(), Footprint::unfinished(plan, id, evidence)))
        .collect()
}
