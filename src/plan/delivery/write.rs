// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `plan delivery` commands: each leaves the delivery records whole or changes nothing.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use clap::Subcommand;
use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    Content, Deliverable, Delivers, Delivery, Level, Mark, Milestone, Need, On, Opens, ReasonKind,
    State, Target, state::Piece,
};
use crate::factory::model::delivery::{DeliveryKey as Key, TicketDelivery};
use crate::plan::{
    PlanError,
    document::{Kind, Plan, Status},
    edit::Editor,
    handoff::{Graph, HandoffRecord, OutputId},
    rules::KindRules,
};

/// `plan delivery`.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Add, replace and remove records from one JSON document, all of them or none.
    Apply {
        /// The document: lists of deliverables, delivers, needs, milestones and targets, and
        /// under remove the keys to take out.
        file: PathBuf,
        /// Confirm every reader supports delivery.typed-why, delivery.dependency-edges and delivery.ticket-delivery before recording typed dependencies.
        #[arg(long)]
        allow_incompatible_readers: bool,
    },
    /// Record what a ticket delivers.
    Deliver {
        /// The ticket of a change in the plan.
        ticket: String,
        /// The deliverable, or DELIVERABLE/PART.
        #[arg(value_name = "DELIVERABLE[/PART]")]
        piece: String,
        /// The level the ticket brings it to.
        #[arg(long, value_enum, default_value_t)]
        level: Level,
        /// The named output that shows it, PROVIDER/OUTPUT, in place of the ticket's state.
        #[arg(long, value_parser = output_id, conflicts_with = "remove")]
        output: Option<OutputId>,
        /// Take the record out.
        #[arg(long)]
        remove: bool,
    },
    /// Record what a ticket needs before it can start, and why.
    Need {
        /// The ticket of a change in the plan.
        ticket: String,
        /// The deliverable, or DELIVERABLE/PART.
        #[arg(value_name = "DELIVERABLE[/PART]")]
        piece: String,
        /// The level it must have reached.
        #[arg(long, value_enum, default_value_t)]
        level: Level,
        /// JSON with kind, kind_revision, subject and an optional diagnostic note.
        #[arg(long, value_name = "REASON", required_unless_present = "remove")]
        because: Option<String>,
        /// Confirm every reader supports delivery.typed-why.
        #[arg(long)]
        allow_incompatible_readers: bool,
        /// Take the record out.
        #[arg(long, conflicts_with = "because")]
        remove: bool,
    },
    /// Record that something is agreed or proven when no ticket brings it there.
    Mark {
        /// The deliverable, or DELIVERABLE/PART.
        #[arg(value_name = "DELIVERABLE[/PART]")]
        piece: String,
        /// `agreed` or `proven`.
        #[arg(long, value_enum)]
        level: Level,
        /// What shows it.
        #[arg(long, required_unless_present = "withdraw")]
        evidence: Option<String>,
        /// Take the mark back.
        #[arg(long, conflicts_with = "evidence")]
        withdraw: bool,
    },
    /// Print what is delivered, what is left and what it waits on.
    Show {
        /// A release, milestone, deliverable, target or ticket.
        name: Option<String>,
    },
}

fn output_id(text: &str) -> Result<OutputId, String> {
    match text.split_once('/') {
        Some((provider, output)) if !provider.is_empty() && !output.is_empty() => Ok(OutputId {
            provider: provider.to_owned(),
            output: output.to_owned(),
        }),
        _ => Err(format!("{text:?} is not PROVIDER/OUTPUT")),
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Removals {
    ticket_delivery: Vec<String>,
    dependency_edges: Vec<String>,
    reason_kinds: Vec<KindKey>,
    deliverables: Vec<String>,
    delivers: Vec<Key>,
    needs: Vec<Key>,
    milestones: Vec<String>,
    targets: Vec<String>,
}

/// The document of `plan delivery apply`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Input {
    ticket_delivery: Vec<TicketDelivery>,
    dependency_edges: Vec<super::DependencyEdge>,
    reason_kinds: Vec<ReasonKind>,
    deliverables: Vec<Deliverable>,
    delivers: Vec<Delivers>,
    needs: Vec<Need>,
    milestones: Vec<Milestone>,
    targets: Vec<Target>,
    remove: Removals,
}

/// Something a list of the plan holds once per key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct KindKey {
    id: String,
    revision: u64,
}

impl Keyed for TicketDelivery {
    type Key = String;
    const WORD: &'static str = "ticket delivery";
    fn key(&self) -> String {
        self.ticket.clone()
    }
}

impl Keyed for super::DependencyEdge {
    type Key = String;
    const WORD: &'static str = "dependency edge";
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl Keyed for ReasonKind {
    type Key = KindKey;
    const WORD: &'static str = "reason kind";
    fn key(&self) -> KindKey {
        KindKey {
            id: self.id.clone(),
            revision: self.revision,
        }
    }
}

trait Keyed {
    type Key: PartialEq + std::fmt::Debug;
    const WORD: &'static str;
    fn key(&self) -> Self::Key;
}

macro_rules! named {
    ($($record:ty => $word:literal),*) => {$(
        impl Keyed for $record {
            type Key = String;
            const WORD: &'static str = $word;
            fn key(&self) -> String {
                self.name.clone()
            }
        }
    )*};
}
named!(Deliverable => "deliverable", Milestone => "milestone", Target => "target");

macro_rules! by_ticket {
    ($($record:ty => $word:literal),*) => {$(
        impl Keyed for $record {
            type Key = Key;
            const WORD: &'static str = $word;
            fn key(&self) -> Key {
                Key {
                    ticket: self.ticket.clone(),
                    deliverable: self.deliverable.clone(),
                    part: self.part.clone(),
                    level: self.level,
                }
            }
        }
    )*};
}
by_ticket!(Delivers => "delivers entry", Need => "need");

fn declaration(delivery: &Delivery, ticket: &str) -> TicketDelivery {
    let mut row = TicketDelivery {
        ticket: ticket.to_owned(),
        delivers: delivery
            .delivers
            .iter()
            .filter(|d| d.ticket == ticket)
            .map(Keyed::key)
            .collect(),
        needs: delivery
            .needs
            .iter()
            .filter(|d| d.ticket == ticket)
            .map(Keyed::key)
            .collect(),
    };
    row.delivers.sort();
    row.needs.sort();
    row
}

/// The presence of rows alone never proves that the owner declared both sets.
pub(crate) fn anchored(plan: &Plan) -> bool {
    let d = &plan.delivery;
    d.ticket_delivery.len() == plan.changes.len()
        && plan.changes.iter().all(|change| {
            let expected = declaration(d, &change.ticket);
            d.ticket_delivery.contains(&expected)
        })
        && d.delivers.iter().all(|r| plan.change(&r.ticket).is_some())
        && d.needs.iter().all(|r| plan.change(&r.ticket).is_some())
}

/// Takes out the keys of `remove` and puts in `given`, each in place of the one with its key.
fn merge<T: Keyed + Clone>(
    list: &mut Vec<T>,
    given: &[T],
    remove: &[T::Key],
) -> Result<(), PlanError> {
    for key in remove {
        let before = list.len();
        list.retain(|entry| entry.key() != *key);
        if list.len() == before {
            return Err(PlanError::refused(format!(
                "the plan has no {} {key:?} to remove",
                T::WORD
            )));
        }
    }
    for (index, entry) in given.iter().enumerate() {
        let key = entry.key();
        if given[..index].iter().any(|other| other.key() == key) {
            return Err(PlanError::refused(format!(
                "{} {key:?} is given twice",
                T::WORD
            )));
        }
        match list.iter_mut().find(|other| other.key() == key) {
            Some(place) => *place = entry.clone(),
            None => list.push(entry.clone()),
        }
    }
    Ok(())
}

fn piece_of(text: &str) -> (String, Option<String>) {
    match text.split_once('/') {
        Some((deliverable, part)) => (deliverable.to_owned(), Some(part.to_owned())),
        None => (text.to_owned(), None),
    }
}

fn refuse_blank(what: &str, text: &str) -> Result<(), PlanError> {
    if text.trim().is_empty() {
        return Err(PlanError::refused(format!("{what} is blank")));
    }
    Ok(())
}

fn check_name(what: &str, name: &str) -> Result<(), PlanError> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(PlanError::refused(format!(
            "{name:?} is not a {what} name: one word of letters, digits, '-', '_' and '.'"
        )));
    }
    Ok(())
}

/// Refuses records that name something the plan does not hold.
#[implements("FR-097-AC-6")]
fn check(plan: &Plan) -> Result<(), PlanError> {
    let delivery = &plan.delivery;
    if !delivery.ticket_delivery.is_empty() && !anchored(plan) {
        return Err(PlanError::refused(
            "ticket_delivery must declare each planned ticket and its exact delivers and needs",
        ));
    }
    let ticket = |what: &str, id: &str| {
        plan.change(id).map(|_| ()).ok_or_else(|| {
            PlanError::refused(format!(
                "{what} names {id}, which is not a change of the plan; `ix-board plan add` puts it in"
            ))
        })
    };
    let piece = |what: &str, deliverable: &str, part: Option<&String>| {
        if delivery.deliverable(deliverable).is_none() {
            return Err(PlanError::refused(format!(
                "{what} names the deliverable {deliverable}, which the plan does not hold"
            )));
        }
        if let Some(part) = part
            && !delivery
                .delivers
                .iter()
                .any(|entry| entry.deliverable == deliverable && entry.part.as_ref() == Some(part))
        {
            return Err(PlanError::refused(format!(
                "{what} names {deliverable}/{part}, a part that no ticket delivers"
            )));
        }
        Ok(())
    };
    for item in &delivery.deliverables {
        check_name("deliverable", &item.name)?;
        refuse_blank(&format!("the title of {}", item.name), &item.title)?;
        refuse_blank(&format!("done_when of {}", item.name), &item.done_when)?;
    }
    for entry in &delivery.delivers {
        let what = format!("what {} delivers", entry.ticket);
        ticket(&what, &entry.ticket)?;
        piece(&what, &entry.deliverable, None)?;
        if let Some(part) = &entry.part {
            check_name("part", part)?;
        }
        if let Some(output) = &entry.output
            && (output.provider != entry.ticket || plan.handoffs.output(output).is_none())
        {
            return Err(PlanError::refused(format!(
                "{what} names {output}, which is not a named output of {}",
                entry.ticket
            )));
        }
    }
    for edge in &delivery.dependency_edges {
        check_name("dependency edge", &edge.id)?;
        if !super::edges::valid(plan, edge) {
            return Err(PlanError::refused(format!(
                "invalid dependency edge {} or missing endpoint",
                edge.id
            )));
        }
        if let crate::factory::model::dependency::Subject::Delivery(subject) = &edge.why.subject {
            piece(&edge.id, &subject.deliverable, subject.part.as_ref())?;
        }
    }
    for kind in &delivery.reason_kinds {
        check_name("reason kind", &kind.id)?;
        if kind.id == "deliverable" || !kind.supports_delivery() {
            return Err(PlanError::refused(format!(
                "unsupported reason kind {}@{}",
                kind.id, kind.revision
            )));
        }
    }
    for need in &delivery.needs {
        let what = format!("what {} needs", need.ticket);
        ticket(&what, &need.ticket)?;
        piece(&what, &need.deliverable, need.part.as_ref())?;
        if need.why.is_some() && !need.qualified(delivery) {
            return Err(PlanError::refused(format!(
                "invalid typed reason for {what}"
            )));
        }
    }
    for milestone in &delivery.milestones {
        check_milestone(plan, milestone, &ticket, &piece)?;
    }
    for target in &delivery.targets {
        check_name("target", &target.name)?;
        refuse_blank(&format!("the title of {}", target.name), &target.title)?;
        let what = format!("target {}", target.name);
        match &target.on {
            On::Deliverable(name) => piece(&what, name, None)?,
            On::Milestone(name) if delivery.milestone(name).is_none() => {
                return Err(PlanError::refused(format!(
                    "{what} names the milestone {name}, which the plan does not hold"
                )));
            }
            On::Milestone(_) => {}
        }
    }
    for mark in &delivery.marks {
        piece("a mark", &mark.deliverable, mark.part.as_ref())?;
    }
    Ok(())
}

fn check_milestone(
    plan: &Plan,
    milestone: &Milestone,
    ticket: &impl Fn(&str, &str) -> Result<(), PlanError>,
    piece: &impl Fn(&str, &str, Option<&String>) -> Result<(), PlanError>,
) -> Result<(), PlanError> {
    check_name("milestone", &milestone.name)?;
    refuse_blank(
        &format!("the title of {}", milestone.name),
        &milestone.title,
    )?;
    let what = format!("milestone {}", milestone.name);
    if milestone.contents.is_empty() {
        return Err(PlanError::refused(format!("{what} has no contents")));
    }
    let mut contents = BTreeSet::new();
    for Content {
        deliverable, part, ..
    } in &milestone.contents
    {
        piece(&what, deliverable, part.as_ref())?;
        if !contents.insert((deliverable, part)) {
            return Err(PlanError::refused(format!(
                "{what} holds {} twice",
                Piece::new(deliverable, part.as_ref())
            )));
        }
    }
    let mut opened = BTreeSet::new();
    for entry in &milestone.opens {
        if !opened.insert(entry) {
            return Err(PlanError::refused(format!("{what} opens {entry:?} twice")));
        }
        match entry {
            Opens::Ticket(id) => ticket(&what, id)?,
            Opens::Batch(name) if plan.batch(name).is_none() => {
                return Err(PlanError::refused(format!(
                    "{what} opens the batch {name}, which the plan does not hold"
                )));
            }
            Opens::Wave(id) if !plan.handoffs.waves.iter().any(|w| w.id.as_str() == id) => {
                return Err(PlanError::refused(format!(
                    "{what} opens the delivery wave {id}, which the plan does not hold"
                )));
            }
            Opens::Batch(_) | Opens::Wave(_) => {}
        }
    }
    if let Some(release) = &milestone.release {
        refuse_blank(&format!("the version of {what}"), &release.version)?;
        if let Some(id) = &release.ticket {
            ticket(&format!("the release of {what}"), id)?;
        }
    }
    Ok(())
}

/// Whether two plans record the same waits, leaving aside the evidence of what is there.
fn same_waits(one: &Plan, other: &Plan) -> bool {
    let depends_on = |plan: &Plan| {
        plan.changes
            .iter()
            .filter_map(|change| Some((change.ticket.clone(), change.radius.as_ref()?)))
            .map(|(ticket, radius)| (ticket, radius.depends_on.clone()))
            .collect::<Vec<_>>()
    };
    let batches = |plan: &Plan| {
        plan.batches
            .iter()
            .map(|batch| {
                (
                    batch.name.clone(),
                    batch.members.clone(),
                    batch.waits_on.clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = (&one.delivery, &other.delivery);
    let (c, d) = (&one.handoffs, &other.handoffs);
    a.dependency_edges == b.dependency_edges
        && a.reason_kinds == b.reason_kinds
        && a.deliverables == b.deliverables
        && a.delivers == b.delivers
        && a.needs == b.needs
        && a.milestones == b.milestones
        && c.paths == d.paths
        && c.outputs == d.outputs
        && c.uses == d.uses
        && c.waves == d.waves
        && depends_on(one) == depends_on(other)
        && batches(one) == batches(other)
}

/// Refuses a command that makes waits lead back to themselves through what the tickets need. One
/// that only moves work or withdraws evidence is never refused for it.
#[implements("FR-097-AC-7")]
fn check_cycle(earlier: &Plan, plan: &Plan) -> Result<(), PlanError> {
    if same_waits(earlier, plan) {
        return Ok(());
    }
    match cycle(plan) {
        Some(path) if cycle(earlier).is_none() => Err(PlanError::refused(format!(
            "the plan would wait on itself: {path}"
        ))),
        _ => Ok(()),
    }
}

pub(crate) fn valid_candidate(plan: &Plan) -> bool {
    anchored(plan)
        && super::edges::complete(plan)
        && check(plan).is_ok()
        && plan
            .delivery
            .needs
            .iter()
            .all(|need| need.qualified(&plan.delivery))
        && plan
            .delivery
            .deliverables
            .iter()
            .all(|row| row.owner.as_ref().is_some_and(|o| !o.trim().is_empty()))
        && cycle(plan).is_none()
}

fn cycle(plan: &Plan) -> Option<String> {
    let state = State::new(plan, None);
    let mut before = Vec::new();
    for change in plan.changes.iter().filter(|change| !change.status.ended) {
        for first in state.before(&change.ticket) {
            before.push((first, change.ticket.as_str()));
        }
    }
    Graph::cycle_with(plan, before)
}

fn read(path: &Path) -> Result<Input, PlanError> {
    let error =
        |why: &dyn std::fmt::Display| PlanError::refused(format!("{}: {why}", path.display()));
    let file = std::fs::File::open(path).map_err(|why| error(&why))?;
    serde_json::from_reader(file).map_err(|why| error(&why))
}

impl Command {
    /// The command as the history names it.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Apply { .. } => "delivery apply",
            Self::Deliver { .. } => "delivery deliver",
            Self::Need { .. } => "delivery need",
            Self::Mark { .. } => "delivery mark",
            Self::Show { .. } => "delivery show",
        }
    }

    /// Makes the command's change; `show` makes none.
    #[implements("FR-097-AC-1")]
    pub(crate) fn apply(&self, editor: &mut Editor<'_>) -> Result<(), PlanError> {
        let upper = crate::plan::cli::id;
        match self {
            Self::Show { .. } => Ok(()),
            Self::Apply {
                file,
                allow_incompatible_readers,
            } => {
                let input = read(file)?;
                if !input.needs.is_empty()
                    || !input.ticket_delivery.is_empty()
                    || !input.remove.ticket_delivery.is_empty()
                    || !input.reason_kinds.is_empty()
                    || !input.dependency_edges.is_empty()
                    || !input.remove.dependency_edges.is_empty()
                    || !input.remove.reason_kinds.is_empty()
                {
                    check_readers(*allow_incompatible_readers)?;
                }
                put(editor, &input, None)
            }
            Self::Deliver {
                ticket,
                piece,
                level,
                output,
                remove,
            } => {
                let (deliverable, part) = piece_of(piece);
                let entry = Delivers {
                    ticket: upper(ticket),
                    deliverable,
                    part,
                    level: *level,
                    output: output.clone(),
                    dropped: false,
                };
                let mut input = Input::default();
                if *remove {
                    input.remove.delivers.push(entry.key());
                } else {
                    input.delivers.push(entry);
                }
                put(editor, &input, Some(upper(ticket)))
            }
            Self::Need {
                ticket,
                piece,
                level,
                because,
                allow_incompatible_readers,
                remove,
            } => {
                let (deliverable, part) = piece_of(piece);
                if !remove {
                    check_readers(*allow_incompatible_readers)?;
                }
                let entry = Need {
                    ticket: upper(ticket),
                    deliverable,
                    part,
                    level: *level,
                    why: because
                        .as_deref()
                        .map(serde_json::from_str)
                        .transpose()
                        .map_err(|e| PlanError::refused(format!("expected a typed reason: {e}")))?,
                    historical_reason: None,
                };
                let mut input = Input::default();
                if *remove {
                    input.remove.needs.push(entry.key());
                } else {
                    input.needs.push(entry);
                }
                put(editor, &input, Some(upper(ticket)))
            }
            Self::Mark {
                piece,
                level,
                evidence,
                withdraw,
            } => {
                let (deliverable, part) = piece_of(piece);
                mark(
                    editor,
                    (deliverable, part),
                    *level,
                    evidence.as_deref().filter(|_| !withdraw),
                )
            }
        }
    }
}

#[implements("FR-097-CON-1")]
fn check_readers(confirmed: bool) -> Result<(), PlanError> {
    if !confirmed {
        return Err(PlanError::refused(
            "confirm delivery.typed-why, delivery.dependency-edges and delivery.ticket-delivery on all readers before using --allow-incompatible-readers",
        ));
    }
    Ok(())
}

fn put(editor: &mut Editor<'_>, input: &Input, update: Option<String>) -> Result<(), PlanError> {
    if input
        .needs
        .iter()
        .any(|need| need.why.is_none() || need.historical_reason.is_some())
    {
        return Err(PlanError::refused(
            "a new need requires a typed reason with its deliverable, part and level",
        ));
    }
    let before = editor.plan.delivery.clone();
    if input.delivers.iter().any(|entry| entry.dropped) {
        return Err(PlanError::refused(
            "dropped is recorded when a ticket is cancelled and cannot be given",
        ));
    }
    if !input.delivers.is_empty() {
        check_endings(editor, &input.delivers)?;
    }
    let next = &mut editor.plan.delivery;
    merge(
        &mut next.dependency_edges,
        &input.dependency_edges,
        &input.remove.dependency_edges,
    )?;
    merge(
        &mut next.reason_kinds,
        &input.reason_kinds,
        &input.remove.reason_kinds,
    )?;
    merge(
        &mut next.deliverables,
        &input.deliverables,
        &input.remove.deliverables,
    )?;
    merge(&mut next.delivers, &input.delivers, &input.remove.delivers)?;
    merge(&mut next.needs, &input.needs, &input.remove.needs)?;
    merge(
        &mut next.ticket_delivery,
        &input.ticket_delivery,
        &input.remove.ticket_delivery,
    )?;
    if let Some(ticket) = update
        && let Some(index) = next
            .ticket_delivery
            .iter()
            .position(|row| row.ticket == ticket)
    {
        next.ticket_delivery[index] = declaration(next, &ticket);
    }
    if !before.ticket_delivery.is_empty()
        && next.ticket_delivery.is_empty()
        && !editor.plan.changes.is_empty()
    {
        return Err(PlanError::refused(
            "cannot remove ticket_delivery from a planned ticket",
        ));
    }
    for row in &mut next.ticket_delivery {
        row.delivers.sort();
        row.needs.sort();
    }
    merge(
        &mut next.milestones,
        &input.milestones,
        &input.remove.milestones,
    )?;
    merge(&mut next.targets, &input.targets, &input.remove.targets)?;
    // What was said of a deliverable or a part goes with it.
    let Delivery {
        deliverables,
        delivers,
        marks,
        ..
    } = next;
    marks.retain(|mark| {
        deliverables.iter().any(|d| d.name == mark.deliverable)
            && (mark.part.is_none()
                || delivers
                    .iter()
                    .any(|d| d.deliverable == mark.deliverable && d.part == mark.part))
    });
    drop_cancelled(editor, &before, &BTreeSet::new());
    finish(editor, &before)
}

fn mark(
    editor: &mut Editor<'_>,
    (deliverable, part): (String, Option<String>),
    level: Level,
    evidence: Option<&str>,
) -> Result<(), PlanError> {
    let before = editor.plan.delivery.clone();
    let name = Piece::new(&deliverable, part.as_ref()).to_string();
    let same =
        |mark: &Mark| mark.deliverable == deliverable && mark.part == part && mark.level == level;
    let Some(evidence) = evidence else {
        if !before.marks.iter().any(same) {
            return Err(PlanError::refused(format!(
                "{name} has no mark that it is {level}"
            )));
        }
        editor.plan.delivery.marks.retain(|mark| !same(mark));
        return finish(editor, &before);
    };
    refuse_blank("--evidence", evidence)?;
    let mut event = editor.event(&name);
    match level {
        Level::InPlace => {
            return Err(PlanError::refused(
                "a deliverable is in place when the tickets that deliver it are done; mark agreed or proven",
            ));
        }
        Level::Proven => {
            let piece = Piece::new(&deliverable, part.as_ref());
            // What another host saw is not undone by a clock that is behind that host's.
            let seen = editor.plan.handoffs.observations.iter().map(|o| o.at_ms);
            let state = State::new(&editor.plan, seen.chain([event.at_ms]).max())
                .with_rules(editor.rules().of(Kind::Change).ok());
            if !state.reached(piece, Level::InPlace) {
                return Err(PlanError::refused(format!(
                    "{name} is not in place, so it cannot be proven yet"
                )));
            }
            let maker = editor
                .plan
                .delivery
                .delivers
                .iter()
                .filter(|entry| {
                    entry.level == Level::InPlace
                        && entry.deliverable == deliverable
                        && (part.is_none() || entry.part.is_none() || entry.part == part)
                })
                .find(|entry| works_on(&editor.plan, &entry.ticket, &event.by));
            if let Some(maker) = maker {
                return Err(PlanError::refused(format!(
                    "{} made {name} with {}, so someone else has to record that it is proven",
                    event.by, maker.ticket
                )));
            }
            // The host that finished the work may have had a clock ahead of this one.
            event.at_ms = state.last_done(piece).unwrap_or_default().max(event.at_ms);
        }
        Level::Agreed => {}
    }
    let marks = &mut editor.plan.delivery.marks;
    marks.retain(|mark| !same(mark));
    marks.push(Mark {
        deliverable,
        part,
        level,
        evidence: evidence.to_owned(),
        by: event.by,
        at_ms: event.at_ms,
    });
    finish(editor, &before)
}

/// Whether a ticket in this final state was cancelled; `None` where the lifecycle reaches the state
/// by cancelling and by other moves or not at all, so that the state alone does not say.
#[implements("FR-097-AC-8")]
pub(super) fn cancelled(
    rules: &KindRules,
    status: &Status,
    ticket: &str,
    history: &[crate::plan::document::Event],
) -> Option<bool> {
    if !status.ended {
        return Some(false);
    }
    if rules.lifecycle.id != status.lifecycle
        || !rules.lifecycle.is_final(&status.state)
        || untold_endings(rules).is_some()
    {
        return None;
    }
    crate::plan::authority::terminal(rules, status, ticket, history)
        .map(|outcome| outcome == crate::plan::authority::Terminal::Cancelled)
}

/// Why the pack cannot tell a cancelled ticket from a done one, when it cannot.
fn untold_endings(rules: &KindRules) -> Option<PlanError> {
    let lifecycle = &rules.lifecycle;
    let endings: Vec<_> = lifecycle
        .states
        .iter()
        .filter(|state| lifecycle.is_final(state))
        .map(String::as_str)
        .collect();
    let marked = rules
        .pack
        .operations
        .values()
        .any(|operation| operation.cancels);
    (endings.len() > 1 && !marked).then(|| {
        PlanError::refused(format!(
            "lifecycle {} ends in {}, and its pack declares no operation that cancels; without \"cancels\": true on one, a cancelled ticket would count as done",
            lifecycle.id,
            endings.join(" and ")
        ))
    })
}

/// Refuses to record what a ticket delivers where nobody could tell later, or now, whether the ticket
/// was done or cancelled: only the change pack says so.
#[implements("FR-097-AC-8")]
fn check_endings(editor: &Editor<'_>, given: &[Delivers]) -> Result<(), PlanError> {
    let rules = editor.rules().of(Kind::Change)?;
    if let Some(error) = untold_endings(rules) {
        return Err(error);
    }
    for entry in given {
        let unknown = editor.plan.status(&entry.ticket).is_some_and(|status| {
            cancelled(rules, status, &entry.ticket, &editor.plan.history).is_none()
        });
        if unknown {
            return Err(PlanError::refused(format!(
                "{} is over, and lifecycle {} does not say whether it was done or cancelled",
                entry.ticket, rules.lifecycle.id
            )));
        }
    }
    Ok(())
}

/// Marks what a cancelled ticket was to deliver as dropped, and what one taken up again delivers as
/// not dropped. `now` names the tickets that this command cancelled.
fn drop_cancelled(editor: &mut Editor<'_>, before: &Delivery, now: &BTreeSet<String>) {
    let rules = editor.rules().of(Kind::Change).ok().cloned();
    let plan = &mut editor.plan;
    for entry in &mut plan.delivery.delivers {
        let status = plan
            .changes
            .iter()
            .find(|change| change.ticket == entry.ticket)
            .map(|change| &change.status);
        let was = || {
            before
                .delivers
                .iter()
                .any(|old| old.ticket == entry.ticket && old.dropped)
        };
        entry.dropped = status.is_some_and(|status| status.ended)
            && (now.contains(&entry.ticket)
                || rules
                    .as_ref()
                    .zip(status)
                    .and_then(|(rules, status)| {
                        cancelled(rules, status, &entry.ticket, &plan.history)
                    })
                    .unwrap_or_else(was));
    }
}

/// Whether `lane` works on the ticket, alone or in its batch.
fn works_on(plan: &Plan, ticket: &str, lane: &str) -> bool {
    let holds = |held: Option<&String>| held.is_some_and(|held| held.eq_ignore_ascii_case(lane));
    plan.status(ticket)
        .is_some_and(|status| holds(status.lane.as_ref()))
        || plan
            .batches
            .iter()
            .filter(|batch| batch.members.iter().any(|member| member == ticket))
            .any(|batch| {
                holds(batch.status.lane.as_ref())
                    || holds(batch.dispatch.as_ref().map(|dispatch| &dispatch.lane))
            })
}

/// Checks the records as a whole and journals what changed.
fn finish(editor: &mut Editor<'_>, before: &Delivery) -> Result<(), PlanError> {
    let next = &mut editor.plan.delivery;
    next.dependency_edges.sort_by(|a, b| a.id.cmp(&b.id));
    next.ticket_delivery.sort_by(|a, b| a.ticket.cmp(&b.ticket));
    next.reason_kinds
        .sort_by(|a, b| (&a.id, a.revision).cmp(&(&b.id, b.revision)));
    next.deliverables.sort_by(|a, b| a.name.cmp(&b.name));
    next.milestones.sort_by(|a, b| a.name.cmp(&b.name));
    next.targets.sort_by(|a, b| a.name.cmp(&b.name));
    next.delivers.sort_by(|a, b| {
        (&a.ticket, &a.deliverable, &a.part, a.level).cmp(&(
            &b.ticket,
            &b.deliverable,
            &b.part,
            b.level,
        ))
    });
    next.needs.sort_by(|a, b| {
        (&a.ticket, &a.deliverable, &a.part, a.level).cmp(&(
            &b.ticket,
            &b.deliverable,
            &b.part,
            b.level,
        ))
    });
    next.marks.sort_by(|a, b| {
        (&a.deliverable, &a.part, a.level).cmp(&(&b.deliverable, &b.part, b.level))
    });
    if next == before {
        return Err(PlanError::refused(
            "the plan already says that; nothing was written",
        ));
    }
    check(&editor.plan)?;
    journal(editor, before)
}

fn journal(editor: &mut Editor<'_>, before: &Delivery) -> Result<(), PlanError> {
    let edits = differences(before, &editor.plan.delivery);
    editor.record_journal(edits)
}

type Edit = (HandoffRecord, HandoffRecord);

/// One pair of records, before and after, for each key whose record changed.
fn differences(before: &Delivery, after: &Delivery) -> Vec<Edit> {
    fn keys<'a, T>(
        before: &'a [T],
        after: &'a [T],
        key: fn(&T) -> &String,
    ) -> BTreeSet<&'a String> {
        before.iter().chain(after).map(key).collect()
    }
    fn one<T: Clone>(list: &[T], name: &String, key: fn(&T) -> &String) -> Option<Box<T>> {
        list.iter()
            .find(|item| key(item) == name)
            .map(|item| Box::new(item.clone()))
    }
    fn all<T: Clone>(list: &[T], name: &String, key: fn(&T) -> &String) -> Vec<T> {
        list.iter()
            .filter(|item| key(item) == name)
            .cloned()
            .collect()
    }
    let mut edits = Vec::new();
    macro_rules! diff {
        ($list:ident, $read:ident, $field:ident, $record:ident) => {
            for name in keys(&before.$list, &after.$list, |item| &item.$field) {
                let old = $read(&before.$list, name, |item| &item.$field);
                let new = $read(&after.$list, name, |item| &item.$field);
                if old != new {
                    let record = |value| HandoffRecord::$record {
                        key: name.clone(),
                        value,
                    };
                    edits.push((record(old), record(new)));
                }
            }
        };
    }
    diff!(dependency_edges, one, id, DependencyEdge);
    diff!(reason_kinds, all, id, ReasonKinds);
    diff!(deliverables, one, name, Deliverable);
    if before.ticket_delivery.is_empty() && after.ticket_delivery.is_empty() {
        diff!(delivers, all, ticket, Delivers);
        diff!(needs, all, ticket, Needs);
    } else {
        for ticket in keys(&before.ticket_delivery, &after.ticket_delivery, |row| {
            &row.ticket
        }) {
            let record = |d: &Delivery| HandoffRecord::TicketDelivery {
                key: ticket.clone(),
                value: one(&d.ticket_delivery, ticket, |r| &r.ticket),
                delivers: all(&d.delivers, ticket, |r| &r.ticket),
                needs: all(&d.needs, ticket, |r| &r.ticket),
            };
            let old = record(before);
            let new = record(after);
            if old != new {
                edits.push((old, new));
            }
        }
    }
    diff!(milestones, one, name, Milestone);
    diff!(targets, one, name, Target);
    diff!(marks, all, deliverable, Marks);
    edits
}

/// Keeps the delivery records true to what any plan command did: a cancelled ticket no longer
/// delivers, a milestone follows a batch that was split or merged, and no wait leads back to
/// itself.
///
/// # Errors
///
/// The command takes away something the records name, makes a chain of waits that leads back to its
/// start, or ends a ticket that delivers something with a pack that cannot say whether it was done.
#[implements("FR-097-AC-7", "FR-097-AC-8")]
pub(crate) fn settle(earlier: &Plan, editor: &mut Editor<'_>) -> Result<(), PlanError> {
    if editor.plan.delivery.is_empty() {
        return Ok(());
    }
    let before = editor.plan.delivery.clone();
    let ended = |plan: &Plan, id: &str| plan.status(id).is_some_and(|status| status.ended);
    if let Ok(rules) = editor.rules().of(Kind::Change)
        && let Some(error) = untold_endings(rules)
        && before
            .delivers
            .iter()
            .any(|entry| ended(&editor.plan, &entry.ticket) && !ended(earlier, &entry.ticket))
    {
        return Err(error);
    }
    let now: BTreeSet<String> = editor
        .events()
        .iter()
        .filter(|event| {
            editor.plan.kind(&event.item) == Some(Kind::Change)
                && event.from.is_some()
                && event.to.is_some()
                && event.operation.as_ref().is_some_and(|operation| {
                    editor.rules().of(Kind::Change).is_ok_and(|rules| {
                        rules
                            .pack
                            .operations
                            .get(operation)
                            .is_some_and(|declared| declared.cancels)
                    })
                })
        })
        .map(|event| event.item.clone())
        .collect();
    let batches = &editor.plan.batches;
    let mut next = before.clone();
    if !before.ticket_delivery.is_empty() {
        for change in &editor.plan.changes {
            if earlier.change(&change.ticket).is_none()
                && !next
                    .ticket_delivery
                    .iter()
                    .any(|r| r.ticket == change.ticket)
            {
                next.ticket_delivery
                    .push(declaration(&next, &change.ticket));
            }
        }
        next.ticket_delivery.sort_by(|a, b| a.ticket.cmp(&b.ticket));
    }
    for milestone in &mut next.milestones {
        let mut opens: Vec<Opens> = Vec::new();
        for entry in &milestone.opens {
            let mut follow = vec![entry.clone()];
            if let Opens::Batch(name) = entry
                && let Some(old) = earlier.batch(name)
            {
                let gone = !batches.iter().any(|batch| batch.name == *name);
                if gone {
                    follow.clear();
                }
                follow.extend(
                    batches
                        .iter()
                        .filter(|batch| batch.name != *name && !batch.status.ended)
                        .filter(|batch| gone || earlier.batch(&batch.name).is_none())
                        .filter(|batch| batch.members.iter().any(|m| old.members.contains(m)))
                        .map(|batch| Opens::Batch(batch.name.clone())),
                );
            }
            for entry in follow {
                if !opens.contains(&entry) {
                    opens.push(entry);
                }
            }
        }
        milestone.opens = opens;
    }
    editor.plan.delivery = next;
    drop_cancelled(editor, &before, &now);
    if editor.plan.delivery != before {
        journal(editor, &before)?;
    }
    check(&editor.plan)?;
    check_cycle(earlier, &editor.plan)
}
