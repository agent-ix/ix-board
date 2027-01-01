// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What is delivered, what is left and what it waits on (FR-099).

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    Cause, Content, Gap, Held, Level, Milestone, On, Opens, State, state::Piece, write::cancelled,
};
use crate::{
    factory::{model::Timestamp, view::why_not_moving::recorded_waits},
    plan::{
        PlanCode, PlanError,
        document::{Plan, Wait},
        queue::can_assign,
        rules::KindRules,
    },
};

/// Where the work of a ticket is.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Progress {
    /// Its work has not started.
    Queued,
    /// Its work has started and can go on.
    Running,
    /// Its work has started and cannot go on.
    Blocked,
    /// It is done.
    Done,
    /// It was cancelled.
    Dropped,
}

impl std::fmt::Display for Progress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Blocked => "blocked",
            Self::Done => "done",
            Self::Dropped => "dropped",
        })
    }
}

/// A ticket that delivers a piece.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DelivererRow {
    /// The ticket.
    pub ticket: String,
    /// The part, when it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level it brings.
    pub level: Level,
    /// Whether it has.
    pub done: bool,
    /// The state of the ticket.
    pub state: String,
    /// Where its work is.
    pub progress: Progress,
}

/// One part of a deliverable.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PartRow {
    /// Its name.
    pub name: String,
    /// The highest level reached.
    pub reached: Option<Level>,
    /// Whether that is the level the deliverable counts as done at.
    pub done: bool,
}

/// A deliverable.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeliverableRow {
    /// Its name.
    pub name: String,
    /// Its title.
    pub title: String,
    /// The test that it is done.
    pub done_when: String,
    /// The architecture component it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// The level at which it counts as done.
    pub level: Level,
    /// The highest level reached.
    pub reached: Option<Level>,
    /// Whether it is done.
    pub done: bool,
    /// Its parts, in name order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartRow>,
    /// The tickets that deliver it.
    pub delivered_by: Vec<DelivererRow>,
    /// The open tickets that will bring it to the level it counts as done at.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tickets: Vec<String>,
    /// What no open ticket will bring to that level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Gap>,
}

/// Something a ticket needs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NeedRow {
    /// The deliverable or `deliverable/part`; the ticket for a dependency on all of it; the
    /// milestone for a milestone link.
    pub on: String,
    /// The level needed; absent for a whole ticket and for a milestone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    /// Why; absent when nobody recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether the ticket names it itself, so that no milestone line shows it.
    pub direct: bool,
    /// Whether it is met.
    pub met: bool,
    /// The open tickets that will meet it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tickets: Vec<String>,
    /// What no open ticket will bring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Gap>,
}

/// A ticket with everything it delivers and needs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TicketRow {
    /// The ticket.
    pub ticket: String,
    /// Its state.
    pub state: String,
    /// Where its work is.
    pub progress: Progress,
    /// The pieces it delivers, each as `deliverable` or `deliverable/part`, with the level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delivers: Vec<(String, Level)>,
    /// What it needs, met or not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<NeedRow>,
    /// The wait someone recorded on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
}

/// The work that one link of a milestone holds.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HeldRow {
    /// The link, as the plan records it.
    pub link: Opens,
    /// The tickets that wait for the milestone by it now.
    pub tickets: Vec<String>,
}

/// A milestone.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MilestoneRow {
    /// Its name.
    pub name: String,
    /// Its title.
    pub title: String,
    /// The project it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Whether everything in it is reached.
    pub reached: bool,
    /// How many of its contents are.
    pub done: usize,
    /// What it is made of.
    pub contents: Vec<Content>,
    /// Those not reached.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<Content>,
    /// The open tickets that deliver what is left.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tickets: Vec<String>,
    /// What no open ticket will bring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Gap>,
    /// The work it opens, as the plan records it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opens: Vec<Opens>,
    /// The tickets that wait for it by that link now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<String>,
    /// The same tickets under the link that holds them, for each link that holds any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<HeldRow>,
    /// The targets on it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
}

/// A milestone that ships.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseRow {
    /// The milestone.
    pub milestone: String,
    /// The version.
    pub version: String,
    /// The ticket that carries the release out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    /// The state of that ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Where its work is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
    /// Whether everything that goes in is there.
    pub ready: bool,
    /// Whether the release ticket is done.
    pub shipped: bool,
}

/// A target.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetRow {
    /// Its name.
    pub name: String,
    /// Its title.
    pub title: String,
    /// What it is on.
    pub on: On,
    /// The wanted date.
    pub by: Timestamp,
    /// Whether what it is on is done.
    pub done: bool,
    /// Whether the date has passed; absent when the read has no clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<bool>,
}

/// Something that no ticket will deliver as the plan stands.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct GapRow {
    /// The milestones it is in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<String>,
    /// What is missing.
    #[serde(flatten)]
    pub gap: Gap,
}

/// `plan-delivery/1`.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    /// The name on the wire.
    pub format: String,
    /// The releases.
    pub releases: Vec<ReleaseRow>,
    /// The milestones.
    pub milestones: Vec<MilestoneRow>,
    /// The targets.
    pub targets: Vec<TargetRow>,
    /// The deliverables.
    pub deliverables: Vec<DeliverableRow>,
    /// The tickets that deliver or need something.
    pub tickets: Vec<TicketRow>,
    /// What no ticket will deliver.
    pub gaps: Vec<GapRow>,
    /// How many of the needs shown have no reason recorded.
    pub without_reason: usize,
    /// The newest issued forecast of this plan revision, in a view that has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<crate::factory::forecast::DeliveryForecast>,
    /// Why a view of a plan with deliverables has no such forecast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_forecast: Option<String>,
}

struct Reader<'a> {
    plan: &'a Plan,
    state: State<'a>,
    rules: Option<&'a KindRules>,
}

impl Reader<'_> {
    fn started(&self, ticket: &str) -> bool {
        let Some(change) = self.plan.change(ticket) else {
            return false;
        };
        let laned = change.status.lane.is_some()
            || self.plan.batches.iter().any(|batch| {
                !batch.status.ended
                    && batch.status.lane.is_some()
                    && batch.members.iter().any(|member| member == ticket)
            });
        // A ticket that waits is where it was when the wait began.
        let state = change
            .status
            .wait
            .as_ref()
            .map(|wait| wait.resumes_to.as_str())
            .filter(|state| !state.is_empty())
            .unwrap_or(&change.status.state);
        self.rules
            .map(|rules| &rules.lifecycle)
            .filter(|lifecycle| lifecycle.id == change.status.lifecycle)
            .map_or(laned, |lifecycle| {
                let assigns = !lifecycle.declared_from("assign").is_empty();
                state != lifecycle.start() && !(assigns && can_assign(lifecycle, state))
            })
    }

    /// Whether the ticket is over because it was cancelled.
    fn cancelled(&self, ticket: &str) -> bool {
        let dropped = || {
            let delivery = &self.plan.delivery;
            delivery
                .delivers
                .iter()
                .any(|entry| entry.ticket == ticket && entry.dropped)
        };
        self.plan.status(ticket).is_some_and(|status| {
            status.ended
                && self
                    .rules
                    .and_then(|rules| cancelled(rules, status, ticket, &self.plan.history))
                    .unwrap_or_else(dropped)
        })
    }

    fn dependencies(&self, ticket: &str) -> &[String] {
        self.plan
            .change(ticket)
            .and_then(|change| change.radius.as_ref())
            .map_or(&[], |radius| &radius.depends_on)
    }

    /// Only started work that cannot go on is blocked; what waits in the queue is queued.
    #[implements("FR-099-AC-2")]
    fn progress(&self, ticket: &str) -> Progress {
        let Some(status) = self.plan.status(ticket) else {
            return Progress::Queued;
        };
        if self.cancelled(ticket) {
            return Progress::Dropped;
        }
        if status.ended {
            return Progress::Done;
        }
        if !self.started(ticket) {
            return Progress::Queued;
        }
        let open = |id: &String| self.plan.status(id).is_none_or(|status| !status.ended);
        if !recorded_waits(self.plan, ticket).is_empty()
            || !self.state.holds(ticket).is_empty()
            || self.dependencies(ticket).iter().any(open)
        {
            Progress::Blocked
        } else {
            Progress::Running
        }
    }

    fn state_of(&self, ticket: &str) -> String {
        self.plan
            .status(ticket)
            .map(|status| status.state.clone())
            .unwrap_or_default()
    }

    fn deliverables(&self) -> Vec<DeliverableRow> {
        let delivery = &self.plan.delivery;
        let row = |item: &super::Deliverable| {
            let entries: Vec<_> = delivery
                .delivers
                .iter()
                .filter(|entry| entry.deliverable == item.name)
                .collect();
            let names: BTreeSet<_> = entries.iter().filter_map(|e| e.part.as_ref()).collect();
            let read = |part: Option<&String>| {
                let piece = Piece::new(&item.name, part);
                (
                    self.state.level(piece),
                    self.state.reached(piece, item.level),
                )
            };
            let (reached, done) = read(None);
            let whole = Piece::new(&item.name, None);
            let unmet = self
                .state
                .unmet(whole, item.level, None)
                .unwrap_or_default();
            DeliverableRow {
                name: item.name.clone(),
                title: item.title.clone(),
                done_when: item.done_when.clone(),
                component: item.component.clone(),
                level: item.level,
                reached,
                done,
                parts: names
                    .into_iter()
                    .map(|name| {
                        let (reached, done) = read(Some(name));
                        PartRow {
                            name: name.clone(),
                            reached,
                            done,
                        }
                    })
                    .collect(),
                delivered_by: entries
                    .into_iter()
                    .map(|entry| DelivererRow {
                        ticket: entry.ticket.clone(),
                        part: entry.part.clone(),
                        level: entry.level,
                        done: self.state.done_at(entry).is_some(),
                        state: self.state_of(&entry.ticket),
                        progress: if entry.dropped {
                            Progress::Dropped
                        } else {
                            self.progress(&entry.ticket)
                        },
                    })
                    .collect(),
                tickets: unmet.tickets.into_iter().collect(),
                missing: unmet.missing.into_iter().collect(),
            }
        };
        delivery.deliverables.iter().map(row).collect()
    }

    /// Everything the ticket waits for or waited for: its own needs, whole tickets, milestones.
    #[implements("FR-099-AC-3")]
    fn needs(&self, ticket: &str) -> Vec<NeedRow> {
        let delivery = &self.plan.delivery;
        let mut rows: Vec<_> = delivery
            .needs
            .iter()
            .filter(|need| need.ticket == ticket)
            .map(|need| {
                let piece = Piece::new(&need.deliverable, need.part.as_ref());
                let unmet = self.state.unmet_need(need);
                let met = unmet.is_none();
                let unmet = unmet.unwrap_or_default();
                NeedRow {
                    on: piece.to_string(),
                    level: Some(need.level),
                    reason: Some(need.description()),
                    direct: true,
                    met,
                    tickets: unmet.tickets.into_iter().collect(),
                    missing: unmet.missing.into_iter().collect(),
                }
            })
            .collect();
        for edge in delivery
            .dependency_edges
            .iter()
            .filter(|e| e.waiting_task.id == ticket)
        {
            let owner = crate::plan::authority::readiness::unresolved(self.plan, edge);
            rows.push(NeedRow {
                on: edge.id.clone(),
                level: None,
                reason: Some(owner.map_or_else(|| edge.why.kind.clone(), |s| s.into())),
                direct: true,
                met: owner.is_none(),
                tickets: edge.producing_task.iter().map(|p| p.id.clone()).collect(),
                missing: owner
                    .map(|_| Gap {
                        piece: edge.id.clone(),
                        cause: Cause::ReasonUnknown {
                            ticket: ticket.into(),
                        },
                    })
                    .into_iter()
                    .collect(),
            });
        }
        rows.extend(self.dependencies(ticket).iter().map(|other| {
            let met = self.plan.status(other).is_some_and(|status| status.ended);
            NeedRow {
                on: other.clone(),
                level: None,
                reason: None,
                direct: true,
                met,
                tickets: (!met).then(|| other.clone()).into_iter().collect(),
                missing: Vec::new(),
            }
        }));
        if self.state.names_needs(ticket) {
            return rows;
        }
        let holds = self.state.holds(ticket);
        rows.extend(
            delivery
                .milestones
                .iter()
                .filter(|milestone| milestone.opens.iter().any(|o| self.state.opens(o, ticket)))
                .map(|milestone| {
                    let held = holds.iter().find(
                        |held| matches!(held, Held::Milestone(open) if open.milestone == milestone.name),
                    );
                    NeedRow {
                        on: milestone.name.clone(),
                        level: None,
                        reason: Some(format!("{} opens it", milestone.title)),
                        direct: false,
                        met: held.is_none(),
                        tickets: held.map(|held| held.tickets().to_vec()).unwrap_or_default(),
                        missing: held.map(|held| held.missing().to_vec()).unwrap_or_default(),
                    }
                }),
        );
        rows
    }

    /// The tickets that deliver or need something, or `all` of the plan.
    fn tickets(&self, all: bool) -> Vec<TicketRow> {
        self.plan
            .changes
            .iter()
            .filter_map(|change| {
                let ticket = &change.ticket;
                let delivers: Vec<_> = self
                    .plan
                    .delivery
                    .delivers
                    .iter()
                    .filter(|entry| entry.ticket == *ticket)
                    .map(|entry| {
                        let piece = Piece::new(&entry.deliverable, entry.part.as_ref());
                        (piece.to_string(), entry.level)
                    })
                    .collect();
                let needs = self.needs(ticket);
                (all || !delivers.is_empty() || !needs.is_empty()).then(|| TicketRow {
                    ticket: ticket.clone(),
                    state: change.status.state.clone(),
                    progress: self.progress(ticket),
                    delivers,
                    needs,
                    wait: change.status.wait.clone(),
                })
            })
            .collect()
    }

    #[implements("FR-099-AC-4")]
    fn milestone(&self, milestone: &Milestone) -> MilestoneRow {
        let left = self.state.left(milestone, None);
        let waiting: Vec<_> = self
            .plan
            .changes
            .iter()
            .filter(|change| !left.is_empty() && !change.status.ended)
            .map(|change| change.ticket.as_str())
            .filter(|ticket| {
                let link = |link| self.state.opens(link, ticket);
                milestone.opens.iter().any(link) && !self.state.names_needs(ticket)
            })
            .collect();
        let held: Vec<_> = milestone
            .opens
            .iter()
            .map(|link| HeldRow {
                link: link.clone(),
                tickets: waiting
                    .iter()
                    .filter(|ticket| self.state.opens(link, ticket))
                    .map(ToString::to_string)
                    .collect(),
            })
            .filter(|row| !row.tickets.is_empty())
            .collect();
        MilestoneRow {
            name: milestone.name.clone(),
            title: milestone.title.clone(),
            project: milestone.project.clone(),
            reached: left.is_empty(),
            done: milestone.contents.len() - left.len(),
            contents: milestone.contents.clone(),
            tickets: left
                .iter()
                .flat_map(|(_, unmet)| unmet.tickets.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            missing: left
                .iter()
                .flat_map(|(_, unmet)| unmet.missing.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            holds: waiting.into_iter().map(str::to_owned).collect(),
            held,
            left: left
                .into_iter()
                .map(|(content, _)| content.clone())
                .collect(),
            opens: milestone.opens.clone(),
            targets: self
                .plan
                .delivery
                .targets
                .iter()
                .filter(|target| target.on == On::Milestone(milestone.name.clone()))
                .map(|target| target.name.clone())
                .collect(),
        }
    }

    /// What no ticket will bring: undelivered and dropped pieces, by themselves or in a milestone.
    #[implements("FR-099-AC-5")]
    fn gaps(&self, milestones: &[MilestoneRow]) -> Vec<GapRow> {
        let mut gaps: BTreeMap<Gap, BTreeSet<String>> = BTreeMap::new();
        for row in milestones {
            for gap in &row.missing {
                gaps.entry(gap.clone())
                    .or_default()
                    .insert(row.name.clone());
            }
        }
        for entry in self.plan.delivery.delivers.iter().filter(|d| d.dropped) {
            let gap = Gap {
                piece: Piece::new(&entry.deliverable, entry.part.as_ref()).to_string(),
                cause: Cause::Cancelled {
                    ticket: entry.ticket.clone(),
                },
            };
            gaps.entry(gap).or_default();
        }
        for item in &self.plan.delivery.deliverables {
            let unmet = self
                .state
                .unmet(Piece::new(&item.name, None), item.level, None);
            for gap in unmet.into_iter().flat_map(|unmet| unmet.missing) {
                if gap.cause != Cause::MarkAwaited {
                    gaps.entry(gap).or_default();
                }
            }
        }
        gaps.into_iter()
            .map(|(gap, milestones)| GapRow {
                milestones: milestones.into_iter().collect(),
                gap,
            })
            .collect()
    }
}

/// The delivery report of a plan. `at` is the moment it is for, when there is one.
#[implements("FR-099-AC-1")]
pub(crate) fn report(plan: &Plan, rules: Option<&KindRules>, at: Option<i64>) -> Report {
    whole(plan, rules, at, false)
}

/// The part of the report about one release, milestone, deliverable, target or ticket, with
/// everything that is left of it; the whole report without a name.
///
/// # Errors
///
/// The plan holds nothing of that name.
#[implements("FR-099-AC-6")]
pub(crate) fn about(
    plan: &Plan,
    rules: Option<&KindRules>,
    at: Option<i64>,
    name: Option<&str>,
) -> Result<Report, PlanError> {
    match name {
        Some(name) => whole(plan, rules, at, true).about(name),
        None => Ok(report(plan, rules, at)),
    }
}

fn whole(plan: &Plan, rules: Option<&KindRules>, at: Option<i64>, all: bool) -> Report {
    let reader = Reader {
        plan,
        state: State::new(plan, at).with_rules(rules),
        rules,
    };
    let milestones: Vec<_> = plan
        .delivery
        .milestones
        .iter()
        .map(|milestone| reader.milestone(milestone))
        .collect();
    let deliverables = reader.deliverables();
    let tickets = reader.tickets(all);
    let done = |on: &On| match on {
        On::Deliverable(name) => deliverables.iter().any(|row| row.name == *name && row.done),
        On::Milestone(name) => milestones
            .iter()
            .any(|row| row.name == *name && row.reached),
    };
    Report {
        format: "plan-delivery/1".to_owned(),
        releases: plan
            .delivery
            .milestones
            .iter()
            .zip(&milestones)
            .filter_map(|(milestone, row)| {
                let release = milestone.release.as_ref()?;
                let status = release.ticket.as_ref().and_then(|id| plan.status(id));
                Some(ReleaseRow {
                    milestone: milestone.name.clone(),
                    version: release.version.clone(),
                    ticket: release.ticket.clone(),
                    state: status.map(|status| status.state.clone()),
                    progress: status
                        .and(release.ticket.as_ref())
                        .map(|id| reader.progress(id)),
                    ready: row.reached,
                    shipped: release
                        .ticket
                        .as_ref()
                        .is_some_and(|id| reader.progress(id) == Progress::Done),
                })
            })
            .collect(),
        targets: plan
            .delivery
            .targets
            .iter()
            .map(|target| TargetRow {
                name: target.name.clone(),
                title: target.title.clone(),
                on: target.on.clone(),
                by: target.by,
                done: done(&target.on),
                passed: at.map(|at| target.by.millis() < at),
            })
            .collect(),
        gaps: reader.gaps(&milestones),
        without_reason: count_without_reason(&tickets),
        forecast: None,
        no_forecast: None,
        milestones,
        deliverables,
        tickets,
    }
}

fn count_without_reason(tickets: &[TicketRow]) -> usize {
    tickets
        .iter()
        .flat_map(|row| &row.needs)
        .filter(|need| need.reason.is_none())
        .count()
}

impl Report {
    fn about(mut self, name: &str) -> Result<Self, PlanError> {
        let ticket = crate::plan::cli::id(name);
        let mut milestones = BTreeSet::new();
        let mut deliverables = BTreeSet::new();
        let mut tickets = BTreeSet::new();
        for row in &self.releases {
            if row.version == name {
                milestones.insert(row.milestone.clone());
            }
        }
        if self.milestones.iter().any(|row| row.name == name) {
            milestones.insert(name.to_owned());
        }
        if self.deliverables.iter().any(|row| row.name == name) {
            deliverables.insert(name.to_owned());
        }
        for row in self.targets.iter().filter(|row| row.name == name) {
            match &row.on {
                On::Deliverable(on) => deliverables.insert(on.clone()),
                On::Milestone(on) => milestones.insert(on.clone()),
            };
        }
        if self.tickets.iter().any(|row| row.ticket == ticket) {
            tickets.insert(ticket);
        }
        if milestones.is_empty() && deliverables.is_empty() && tickets.is_empty() {
            return Err(PlanError::new(
                PlanCode::UnknownItem,
                format!(
                    "the plan holds nothing named {name}; `ix-board plan delivery show` lists what it delivers"
                ),
            ));
        }
        for row in self
            .milestones
            .iter()
            .filter(|r| milestones.contains(&r.name))
        {
            deliverables.extend(
                row.contents
                    .iter()
                    .map(|content| content.deliverable.clone()),
            );
            tickets.extend(row.tickets.iter().cloned());
        }
        self.milestones.retain(|row| milestones.contains(&row.name));
        self.releases
            .retain(|row| milestones.contains(&row.milestone));
        self.deliverables
            .retain(|row| deliverables.contains(&row.name));
        for row in &self.deliverables {
            let open = row.delivered_by.iter().filter(|by| !by.done);
            tickets.extend(open.map(|by| by.ticket.clone()));
        }
        self.targets.retain(|row| {
            row.name == name
                || match &row.on {
                    On::Deliverable(on) => deliverables.contains(on),
                    On::Milestone(on) => milestones.contains(on),
                }
        });
        self.tickets.retain(|row| tickets.contains(&row.ticket));
        self.gaps.retain(|row| {
            let piece = row.gap.piece.split('/').next().unwrap_or_default();
            deliverables.contains(piece)
        });
        self.without_reason = count_without_reason(&self.tickets);
        Ok(self)
    }
}

fn need_text(need: &NeedRow) -> String {
    let mut text = if need.met { "has " } else { "waits for " }.to_owned();
    text.push_str(&need.on);
    if let Some(level) = need.level {
        let _ = write!(text, " {level}");
    }
    match &need.reason {
        Some(reason) => {
            let _ = write!(text, ": {reason}");
        }
        None => text.push_str(": no reason recorded"),
    }
    if !need.tickets.is_empty() {
        let _ = write!(text, " [{}]", need.tickets.join(", "));
    }
    for gap in &need.missing {
        let _ = write!(text, " ({gap})");
    }
    text
}

fn content_text(content: &Content) -> String {
    let piece = Piece::new(&content.deliverable, content.part.as_ref());
    content
        .level
        .map_or_else(|| piece.to_string(), |level| format!("{piece} {level}"))
}

/// The report for a person.
pub(crate) fn text(report: &Report) -> String {
    let mut lines = Vec::new();
    for row in &report.releases {
        let ticket = row.ticket.as_ref().map_or_else(
            || "no release ticket".to_owned(),
            |id| format!("{id} {}", row.state.as_deref().unwrap_or("not in the plan")),
        );
        lines.push(format!(
            "release {} from milestone {}: {} ({ticket})",
            row.version,
            row.milestone,
            match (row.shipped, row.ready) {
                (true, _) => "shipped",
                (false, true) => "ready",
                (false, false) => "not ready",
            }
        ));
    }
    for row in &report.milestones {
        lines.push(format!(
            "milestone {} {}: {} of {} done",
            row.name,
            row.title,
            row.done,
            row.contents.len()
        ));
        for content in &row.left {
            lines.push(format!("  left: {}", content_text(content)));
        }
        if !row.holds.is_empty() {
            lines.push(format!("  opens: {}", row.holds.join(", ")));
        }
    }
    for row in &report.targets {
        lines.push(format!(
            "target {} {}: by {}{}",
            row.name,
            row.title,
            row.by,
            match (row.done, row.passed) {
                (true, _) => ", done",
                (false, Some(true)) => ", date passed",
                _ => "",
            }
        ));
    }
    for row in &report.deliverables {
        lines.push(format!(
            "deliverable {} {}: {}",
            row.name,
            row.title,
            row.reached
                .map_or_else(|| "not started".to_owned(), |level| level.to_string())
        ));
        for by in &row.delivered_by {
            lines.push(format!(
                "  {} brings {} {}: {}",
                by.ticket,
                by.part.as_deref().unwrap_or("it"),
                by.level,
                by.progress
            ));
        }
        lines.extend(row.missing.iter().map(|gap| format!("  GAP: {gap}")));
    }
    for row in &report.tickets {
        lines.push(format!("ticket {}: {}", row.ticket, row.progress));
        lines.extend(
            row.needs
                .iter()
                .map(|need| format!("  {}", need_text(need))),
        );
        if let Some(wait) = &row.wait {
            lines.push(format!("  waits: {}", wait.description()));
        }
    }
    for row in &report.gaps {
        let of = if row.milestones.is_empty() {
            String::new()
        } else {
            format!(" (in {})", row.milestones.join(", "))
        };
        lines.push(format!("GAP: {}{of}", row.gap));
    }
    if report.without_reason > 0 {
        lines.push(format!(
            "{} waits have no reason recorded",
            report.without_reason
        ));
    }
    if lines.is_empty() {
        lines.push("the plan records no deliverables".to_owned());
    }
    lines.join("\n")
}
