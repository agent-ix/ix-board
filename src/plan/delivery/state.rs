// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Which deliverables have reached which level, and what still holds each ticket (FR-097, FR-098).

use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Content, Delivers, Level, Mark, Milestone, Need, Opens};
use crate::plan::{
    document::Plan,
    handoff::{Graph, OutputId},
};

/// A deliverable or one part of it.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Piece<'a> {
    pub(crate) deliverable: &'a str,
    pub(crate) part: Option<&'a str>,
}

impl std::fmt::Display for Piece<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.deliverable)?;
        self.part.map_or(Ok(()), |part| write!(f, "/{part}"))
    }
}

impl<'a> Piece<'a> {
    pub(crate) fn new(deliverable: &'a str, part: Option<&'a String>) -> Self {
        Self {
            deliverable,
            part: part.map(String::as_str),
        }
    }

    /// Whether an entry for `deliverable` and `part` contributes to this piece: one for the whole
    /// contributes to every part, and every part to the whole.
    fn takes(self, deliverable: &str, part: Option<&String>) -> bool {
        self.deliverable == deliverable
            && (self.part.is_none() || part.is_none() || self.part == part.map(String::as_str))
    }

    /// Whether a mark on `deliverable` and `part` speaks for all of this piece.
    fn covered_by(self, deliverable: &str, part: Option<&String>) -> bool {
        self.deliverable == deliverable && (part.is_none() || self.part == part.map(String::as_str))
    }
}

/// Why a piece cannot be placed after any open ticket.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "cause", rename_all = "snake_case", deny_unknown_fields)]
pub enum Cause {
    /// No ticket delivers it.
    Undelivered,
    /// The ticket that delivered it was cancelled.
    Cancelled {
        /// The ticket.
        ticket: String,
    },
    /// The named output of a ticket has no current observation.
    Unobserved {
        /// The output.
        output: String,
    },
    /// Missing or mismatched typed dependency.
    ReasonUnknown {
        /// The waiting ticket.
        ticket: String,
    },
    /// Terminal status without a qualified non-cancelling transition.
    OutcomeUnknown {
        /// The member lacking an authoritative outcome.
        ticket: String,
    },
    /// Nobody has recorded that it is at the level, and no ticket brings it there.
    MarkAwaited,
}

/// Something missing that no open ticket will bring.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Gap {
    /// The deliverable, or `deliverable/part`.
    pub piece: String,
    /// What is missing.
    #[serde(flatten)]
    pub cause: Cause,
}

impl std::fmt::Display for Gap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let piece = &self.piece;
        match &self.cause {
            Cause::Undelivered => write!(f, "no ticket delivers {piece}"),
            Cause::Cancelled { ticket } => {
                write!(f, "{ticket}, which delivered {piece}, was cancelled")
            }
            Cause::Unobserved { output } => {
                write!(f, "output {output} of {piece} has no current observation")
            }
            Cause::ReasonUnknown { ticket } => {
                write!(f, "{ticket} has no qualified dependency reason for {piece}")
            }
            Cause::OutcomeUnknown { ticket } => {
                write!(f, "{ticket} has no verified closure for {piece}")
            }
            Cause::MarkAwaited => write!(f, "nobody has recorded the level of {piece}"),
        }
    }
}

/// What brings a piece to a level and has not yet.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Unmet {
    /// The open tickets that deliver it.
    pub(crate) tickets: BTreeSet<String>,
    /// What no open ticket will bring.
    pub(crate) missing: BTreeSet<Gap>,
    /// What it cannot be reached without: the ticket, or the output that shows its work.
    pub(crate) certain: BTreeSet<First>,
}

/// What comes before a ticket that waits.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum First {
    /// The end of a ticket.
    Ticket(String),
    /// An output, which its ticket may bring long before it ends.
    Output(OutputId),
}

impl Unmet {
    fn extend(&mut self, other: Self) {
        self.tickets.extend(other.tickets);
        self.missing.extend(other.missing);
        self.certain.extend(other.certain);
    }
}

/// A need that is not met.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OpenNeed {
    /// The ticket that needs it.
    pub ticket: String,
    /// The deliverable.
    pub deliverable: String,
    /// The part; absent for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level needed.
    pub level: Level,
    /// Why.
    pub reason: String,
    /// The open tickets that deliver it.
    pub tickets: Vec<String>,
    /// What no open ticket will bring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Gap>,
}

impl std::fmt::Display for OpenNeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} needs {} {}: {}",
            self.ticket,
            Piece::new(&self.deliverable, self.part.as_ref()),
            self.level,
            self.reason
        )
    }
}

/// A milestone that is not reached and opens a ticket.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OpenMilestone {
    /// The milestone.
    pub milestone: String,
    /// Its contents that are not reached.
    pub left: Vec<Content>,
    /// The open tickets that deliver them.
    pub tickets: Vec<String>,
    /// What no open ticket will bring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Gap>,
}

/// Why a ticket is held.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Held {
    Need(OpenNeed),
    Milestone(OpenMilestone),
    Dependency {
        id: String,
        tickets: Vec<String>,
        missing: Vec<Gap>,
        owner: &'static str,
    },
}

impl Held {
    pub(crate) fn tickets(&self) -> &[String] {
        match self {
            Self::Need(need) => &need.tickets,
            Self::Milestone(milestone) => &milestone.tickets,
            Self::Dependency { tickets, .. } => tickets,
        }
    }

    pub(crate) fn missing(&self) -> &[Gap] {
        match self {
            Self::Need(need) => &need.missing,
            Self::Milestone(milestone) => &milestone.missing,
            Self::Dependency { missing, .. } => missing,
        }
    }
}

/// The delivery records of a plan, read at one moment.
pub(crate) struct State<'a> {
    plan: &'a Plan,
    /// Present only when a ticket's delivery is shown by a named output.
    outputs: Option<Graph<'a>>,
    rules: Option<&'a crate::plan::rules::KindRules>,
}

impl<'a> State<'a> {
    /// `at` judges whether an observation has expired; without it the moment is that of the latest
    /// one recorded, so a read of the same plan always gives the same answer.
    pub(crate) fn new(plan: &'a Plan, at: Option<i64>) -> Self {
        let named = plan.delivery.delivers.iter().any(|d| d.output.is_some());
        let outputs = named.then(|| {
            let at = at.unwrap_or_else(|| {
                plan.handoffs
                    .observations
                    .iter()
                    .map(|seen| seen.at_ms)
                    .max()
                    .unwrap_or_default()
            });
            Graph::new(plan, &plan.handoffs, None, at)
        });
        Self {
            plan,
            outputs,
            rules: None,
        }
    }

    #[implements("FR-097-AC-8")]
    pub(crate) fn with_rules(mut self, rules: Option<&'a crate::plan::rules::KindRules>) -> Self {
        self.rules = rules;
        self
    }

    fn observed(&self, id: &OutputId) -> Option<i64> {
        self.outputs.as_ref()?.observed_at(id)
    }

    /// When a ticket brought what it delivers; `None` while it has not.
    #[implements("FR-097-AC-5", "FR-097-AC-8")]
    pub(crate) fn done_at(&self, entry: &Delivers) -> Option<i64> {
        if entry.dropped {
            return None;
        }
        if let Some(output) = &entry.output {
            return self.observed(output);
        }
        let status = &self.plan.change(&entry.ticket)?.status;
        (status.ended
            && super::write::cancelled(self.rules?, status, &entry.ticket, &self.plan.history)
                == Some(false))
        .then_some(status.since_ms)
    }

    fn entries(&self, piece: Piece<'_>, level: Level) -> Vec<&'a Delivers> {
        self.plan
            .delivery
            .delivers
            .iter()
            .filter(|entry| {
                entry.level == level && piece.takes(&entry.deliverable, entry.part.as_ref())
            })
            .collect()
    }

    /// When the last of the work that puts the piece in place was done.
    pub(crate) fn last_done(&self, piece: Piece<'_>) -> Option<i64> {
        self.entries(piece, Level::InPlace)
            .into_iter()
            .filter_map(|entry| self.done_at(entry))
            .max()
    }

    /// Whether at least one ticket brings the piece to the level, and all that do have. A ticket
    /// that agrees or proves one part says nothing of the whole.
    fn brought(&self, piece: Piece<'_>, level: Level) -> bool {
        let entries = self.entries(piece, level);
        self.speaks_for(piece, level, &entries)
            && entries.iter().all(|entry| self.done_at(entry).is_some())
    }

    /// Whether the entries for a level reach all of the piece and not only parts of it.
    fn speaks_for(&self, piece: Piece<'_>, level: Level, entries: &[&Delivers]) -> bool {
        if piece.part.is_some() || level == Level::InPlace {
            return !entries.is_empty();
        }
        entries.iter().any(|entry| entry.part.is_none())
    }

    /// The parts of a deliverable, when every ticket that works on it names one: what is true of
    /// each is then true of the whole.
    fn parts(&self, piece: Piece<'_>) -> Vec<Piece<'a>> {
        let making = self.entries(piece, Level::InPlace);
        if piece.part.is_some() || making.iter().any(|entry| entry.part.is_none()) {
            return Vec::new();
        }
        // Before any ticket makes it, the parts are those that tickets agree.
        let entries = if making.is_empty() {
            let mut agreeing = self.entries(piece, Level::Agreed);
            agreeing.retain(|entry| entry.part.is_some());
            agreeing
        } else {
            making
        };
        let names: BTreeSet<_> = entries
            .into_iter()
            .map(|entry| Piece::new(&entry.deliverable, entry.part.as_ref()))
            .collect();
        names.into_iter().collect()
    }

    /// A mark counts while nothing it covers was finished after it.
    #[implements("FR-097-AC-4")]
    fn marked(&self, piece: Piece<'_>, level: Level) -> bool {
        let current = |mark: &&Mark| {
            mark.level == level
                && (level == Level::Agreed
                    || self
                        .entries(
                            Piece::new(&mark.deliverable, mark.part.as_ref()),
                            Level::InPlace,
                        )
                        .iter()
                        .all(|entry| self.done_at(entry).is_none_or(|at| at <= mark.at_ms)))
        };
        self.plan
            .delivery
            .marks
            .iter()
            .filter(current)
            .any(|mark| piece.covered_by(&mark.deliverable, mark.part.as_ref()))
    }

    /// Whether the piece has parts and each has reached the level.
    fn by_parts(&self, piece: Piece<'_>, level: Level) -> bool {
        let parts = self.parts(piece);
        !parts.is_empty() && parts.into_iter().all(|part| self.reached(part, level))
    }

    #[implements("FR-097-AC-8")]
    fn dropped(&self, piece: Piece<'_>) -> impl Iterator<Item = &'a Delivers> {
        self.plan.delivery.delivers.iter().filter(move |entry| {
            entry.dropped && piece.takes(&entry.deliverable, entry.part.as_ref())
        })
    }

    /// Whether the piece has reached the level.
    #[implements("FR-097-AC-2", "FR-097-AC-3", "FR-097-AC-8")]
    pub(crate) fn reached(&self, piece: Piece<'_>, level: Level) -> bool {
        if self.dropped(piece).next().is_some() {
            return false;
        }
        let in_place = self.brought(piece, Level::InPlace);
        match level {
            Level::Agreed => {
                in_place
                    || self.brought(piece, Level::Agreed)
                    || self.marked(piece, Level::Agreed)
                    || self.by_parts(piece, Level::Agreed)
            }
            Level::InPlace => in_place,
            Level::Proven => {
                in_place
                    && (self.brought(piece, Level::Proven)
                        || self.marked(piece, Level::Proven)
                        || self.by_parts(piece, Level::Proven))
            }
        }
    }

    /// The highest level the piece has reached.
    pub(crate) fn level(&self, piece: Piece<'_>) -> Option<Level> {
        [Level::Proven, Level::InPlace, Level::Agreed]
            .into_iter()
            .find(|level| self.reached(piece, *level))
    }
    pub(crate) fn satisfies(
        &self,
        subject: &crate::factory::model::dependency::DeliverySubject,
        ticket: &str,
    ) -> bool {
        self.unmet(
            Piece::new(&subject.deliverable, subject.part.as_ref()),
            subject.level,
            Some(ticket),
        )
        .is_none()
    }

    /// What still has to bring the piece to the level; `None` once it is there. `asker` is the
    /// ticket that waits for it, which cannot bring it by finishing its own work.
    #[implements("FR-097-AC-8")]
    pub(crate) fn unmet(
        &self,
        piece: Piece<'_>,
        level: Level,
        asker: Option<&str>,
    ) -> Option<Unmet> {
        if self.reached(piece, level) {
            return None;
        }
        let mut unmet = Unmet::default();
        let gap = |cause| Gap {
            piece: piece.to_string(),
            cause,
        };
        let mut wait_for = |entries: Vec<&Delivers>, certain: bool| {
            for entry in entries {
                let own = Piece::new(&entry.deliverable, entry.part.as_ref());
                let gap = |cause| Gap {
                    piece: own.to_string(),
                    cause,
                };
                if self.done_at(entry).is_some() {
                    continue;
                }
                let ended = self
                    .plan
                    .change(&entry.ticket)
                    .is_none_or(|change| change.status.ended);
                if entry.dropped {
                    unmet.missing.insert(gap(Cause::Cancelled {
                        ticket: entry.ticket.clone(),
                    }));
                } else if ended {
                    let cause = match &entry.output {
                        Some(id) => Cause::Unobserved {
                            output: id.to_string(),
                        },
                        None => Cause::OutcomeUnknown {
                            ticket: entry.ticket.clone(),
                        },
                    };
                    unmet.missing.insert(gap(cause));
                } else {
                    unmet.tickets.insert(entry.ticket.clone());
                    if certain {
                        unmet.certain.insert(match &entry.output {
                            Some(output) => First::Output(output.clone()),
                            None => First::Ticket(entry.ticket.clone()),
                        });
                    }
                }
            }
        };
        let in_place = self.entries(piece, Level::InPlace);
        let undelivered = in_place.is_empty();
        let bringing = self.entries(piece, level);
        let spoken = self.speaks_for(piece, level, &bringing);
        match level {
            Level::Agreed if spoken => wait_for(bringing, true),
            Level::Agreed => {
                let own = |entry: &&Delivers| Some(entry.ticket.as_str()) == asker;
                let parts = self.parts(piece);
                if !parts.is_empty() {
                    for unmet_part in parts
                        .into_iter()
                        .filter_map(|part| self.unmet(part, level, asker))
                    {
                        unmet.extend(unmet_part);
                    }
                } else if undelivered || in_place.iter().any(own) {
                    unmet.missing.insert(gap(Cause::MarkAwaited));
                } else {
                    // Someone may record the agreement before the work is in place.
                    wait_for(in_place, false);
                }
            }
            Level::InPlace => {
                wait_for(in_place, true);
                if undelivered {
                    unmet.missing.insert(gap(Cause::Undelivered));
                }
            }
            Level::Proven => {
                wait_for(in_place, true);
                wait_for(bringing, true);
                let parts = self.parts(piece);
                if undelivered {
                    unmet.missing.insert(gap(Cause::Undelivered));
                } else if !spoken && parts.is_empty() {
                    unmet.missing.insert(gap(Cause::MarkAwaited));
                } else if !spoken {
                    for unmet_part in parts
                        .into_iter()
                        .filter_map(|part| self.unmet(part, level, asker))
                    {
                        unmet.extend(unmet_part);
                    }
                }
            }
        }
        // A cancelled contribution at another level also prevents reaching this piece.
        unmet.missing.extend(self.dropped(piece).map(|entry| Gap {
            piece: Piece::new(&entry.deliverable, entry.part.as_ref()).to_string(),
            cause: Cause::Cancelled {
                ticket: entry.ticket.clone(),
            },
        }));
        Some(unmet)
    }

    /// The level a milestone asks of one of its contents.
    pub(crate) fn wanted(&self, content: &Content) -> Level {
        content.level.unwrap_or_else(|| {
            self.plan
                .delivery
                .deliverable(&content.deliverable)
                .map_or_else(Level::default, |deliverable| deliverable.level)
        })
    }

    /// The contents of a milestone that are not reached, with what brings each.
    pub(crate) fn left<'m>(
        &self,
        milestone: &'m Milestone,
        asker: Option<&str>,
    ) -> Vec<(&'m Content, Unmet)> {
        milestone
            .contents
            .iter()
            .filter_map(|content| {
                let piece = Piece::new(&content.deliverable, content.part.as_ref());
                Some((content, self.unmet(piece, self.wanted(content), asker)?))
            })
            .collect()
    }

    /// Whether an entry of `opens` names the ticket now.
    pub(crate) fn opens(&self, entry: &Opens, ticket: &str) -> bool {
        match entry {
            Opens::Ticket(id) => id == ticket,
            Opens::Batch(name) => self
                .plan
                .batch(name)
                .is_some_and(|batch| batch.members.iter().any(|member| member == ticket)),
            Opens::Wave(id) => self.plan.handoffs.waves.iter().any(|wave| {
                wave.id.as_str() == id && wave.members.iter().any(|m| m.as_str() == ticket)
            }),
        }
    }

    /// Whether the ticket says itself what it needs, and so follows that and no milestone.
    #[implements("FR-098-AC-4")]
    pub(crate) fn names_needs(&self, ticket: &str) -> bool {
        if self
            .plan
            .delivery
            .dependency_edges
            .iter()
            .any(|e| e.waiting_task.id == ticket)
        {
            return true;
        }
        self.plan
            .delivery
            .needs
            .iter()
            .any(|need| need.ticket == ticket)
            || self
                .plan
                .handoffs
                .uses
                .iter()
                .any(|usage| usage.operation.change == ticket)
    }

    #[implements("FR-097-AC-11", "FR-098-AC-8")]
    pub(super) fn unmet_need(&self, need: &Need) -> Option<Unmet> {
        let piece = Piece::new(&need.deliverable, need.part.as_ref());
        if need.qualified(&self.plan.delivery) && self.plan.change(&need.ticket).is_some() {
            return self.unmet(piece, need.level, Some(&need.ticket));
        }
        Some(Unmet {
            missing: BTreeSet::from([Gap {
                piece: piece.to_string(),
                cause: Cause::ReasonUnknown {
                    ticket: need.ticket.clone(),
                },
            }]),
            ..Unmet::default()
        })
    }

    fn need(&self, need: &Need) -> Option<(OpenNeed, BTreeSet<First>)> {
        let unmet = self.unmet_need(need)?;
        Some((
            OpenNeed {
                ticket: need.ticket.clone(),
                deliverable: need.deliverable.clone(),
                part: need.part.clone(),
                level: need.level,
                reason: need.description(),
                tickets: unmet.tickets.into_iter().collect(),
                missing: unmet.missing.into_iter().collect(),
            },
            unmet.certain,
        ))
    }

    fn held(&self, ticket: &str) -> Vec<(Held, BTreeSet<First>)> {
        let delivery = &self.plan.delivery;
        let mut held: Vec<_> = delivery
            .needs
            .iter()
            .filter(|need| need.ticket == ticket)
            .filter_map(|need| self.need(need))
            .map(|(need, certain)| (Held::Need(need), certain))
            .collect();
        if !delivery.ticket_delivery.is_empty() && !super::anchored(self.plan) {
            held.push((
                Held::Dependency {
                    id: "ticket_delivery".into(),
                    tickets: vec![],
                    missing: vec![Gap {
                        piece: "ticket_delivery".into(),
                        cause: Cause::ReasonUnknown {
                            ticket: ticket.into(),
                        },
                    }],
                    owner: "M04 complete ticket delivery declarations",
                },
                BTreeSet::new(),
            ));
        }
        for edge in delivery
            .dependency_edges
            .iter()
            .filter(|e| e.waiting_task.id == ticket)
        {
            if let Some(owner) = crate::plan::authority::readiness::unresolved(self.plan, edge) {
                let missing = vec![Gap {
                    piece: edge.id.clone(),
                    cause: Cause::ReasonUnknown {
                        ticket: ticket.to_owned(),
                    },
                }];
                let tickets = edge.producing_task.iter().map(|p| p.id.clone()).collect();
                held.push((
                    Held::Dependency {
                        id: edge.id.clone(),
                        tickets,
                        missing,
                        owner,
                    },
                    super::edges::predecessor(edge).into_iter().collect(),
                ));
            }
        }
        if self.names_needs(ticket) {
            return held;
        }
        for milestone in &delivery.milestones {
            if !milestone
                .opens
                .iter()
                .any(|entry| self.opens(entry, ticket))
            {
                continue;
            }
            let left = self.left(milestone, Some(ticket));
            if left.is_empty() {
                continue;
            }
            let mut all = Unmet::default();
            let mut contents = Vec::new();
            for (content, unmet) in left {
                contents.push(content.clone());
                all.extend(unmet);
            }
            held.push((
                Held::Milestone(OpenMilestone {
                    milestone: milestone.name.clone(),
                    left: contents,
                    tickets: all.tickets.into_iter().collect(),
                    missing: all.missing.into_iter().collect(),
                }),
                all.certain,
            ));
        }
        held
    }

    /// Every need of an open ticket that is not met, or the milestones that still hold it.
    #[implements("FR-098-AC-1", "FR-098-AC-3", "FR-098-AC-5", "FR-098-AC-6")]
    pub(crate) fn holds(&self, ticket: &str) -> Vec<Held> {
        self.held(ticket)
            .into_iter()
            .map(|(held, _)| held)
            .collect()
    }

    /// What certainly comes before this ticket.
    pub(crate) fn before(&self, ticket: &str) -> BTreeSet<First> {
        self.held(ticket)
            .into_iter()
            .flat_map(|(_, certain)| certain)
            .collect()
    }
}
