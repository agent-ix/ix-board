// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `plan why`: for each open item of the plan, why it is not moving, read-only. Blockers come
//! from the same facts dispatch uses (`queue`): holds, open dependencies and shared files. The
//! projection's own waits are compared with them, and where they differ both are shown.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::PlanError;
use super::document::{Kind, Plan};
use super::queue::{Footprint, Withhold, container, in_progress, next_with_evidence};
use super::rules::Rules;
use crate::factory::view::{Evidence, Hold, eligibility};
use crate::project::Projection;
use crate::project::model::{TicketProjection, WaitsFor};
use ix_trace_rs::implements;

/// The format of [`Why`].
pub const FORMAT: &str = "plan-why/1";

/// An item that has a lane, no hold and no build is quiet after this long without a recorded
/// move. It is the idle threshold `logjam` flags started tickets by.
pub const QUIET_AFTER_SECONDS: u64 = crate::logjam::DEFAULT_STUCK_AFTER_SECONDS;

/// What stops an item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "cause", rename_all = "snake_case")]
pub enum Blocker {
    /// The plan holds it.
    Hold {
        /// The recorded gate, when supplied.
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<super::document::WaitKind>,
        /// Who clears the gate, or what it waits on.
        on: Option<String>,
        /// Why.
        reason: String,
    },
    /// A recorded batch prerequisite is unfinished.
    WaitsOnBatch { batch: String },
    /// A dispatch hold from live evidence.
    Dispatch { hold: Hold },
    /// A ticket it depends on is not done.
    OpenDependency {
        /// The ticket.
        ticket: String,
        /// Its state.
        state: String,
    },
    /// An item in progress changes files that it also changes, by the recorded radii.
    MeasuredOverlap {
        /// That item.
        with: String,
        /// The files both change.
        files: Vec<String>,
    },
    /// Every lane has a ticket in progress.
    LaneLimit {
        /// How many tickets may work at once.
        lanes: u32,
        /// How many are in progress.
        running: u32,
    },
}

/// A shared repository where one side names no files, so overlap can be neither shown nor ruled
/// out. Dispatch does not hold the item for it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PossibleOverlap {
    /// The item in progress.
    pub with: String,
    /// The repository both change.
    pub repository: String,
    /// What is not known.
    pub unknown: String,
}

/// How an item that is not held is going.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "motion", rename_all = "snake_case")]
pub enum Motion {
    /// No lane holds it.
    NotStarted,
    /// The plan holds it.
    Held,
    /// A lane holds it and it moved lately.
    Moving {
        /// Seconds since its last recorded move.
        idle_seconds: u64,
    },
    /// A lane holds it, a build is queued or running for it, and the build explains the time.
    ActiveBuild {
        /// The ix-build requests.
        requests: Vec<String>,
        /// Seconds since its last recorded move.
        idle_seconds: u64,
    },
    /// A lane holds it, no build is queued for it, and nothing moved for longer than the limit.
    Quiet {
        /// Seconds since its last recorded move.
        idle_seconds: u64,
    },
    /// Nothing moved for longer than the limit and the build queue was not read, so a quiet item
    /// cannot be told from a long build.
    QuietUnknown {
        /// Seconds since its last recorded move.
        idle_seconds: u64,
        /// Why the builds are not known.
        reason: String,
    },
}

/// One open item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ItemWhy {
    /// Its id.
    pub item: String,
    /// Its kind.
    pub kind: Kind,
    /// Its state.
    pub state: String,
    /// The lane that holds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    /// How it is going.
    #[serde(flatten)]
    pub motion: Motion,
    /// What stops it; none for an item dispatch would offer or one that is moving.
    pub blockers: Vec<Blocker>,
    /// Overlap that is not measured.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub possible_overlap: Vec<PossibleOverlap>,
    /// Why file conflicts cannot be judged for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_coverage: Option<String>,
    /// Dispatch would offer it to a lane now.
    pub eligible_now: bool,
    /// For a batch: the members that could proceed now, each still held by its own
    /// dependencies, and the others with what stops them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Members>,
}

/// The members of a batch, split by whether each can proceed now.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Members {
    /// Members with no blocker.
    pub eligible_now: Vec<String>,
    /// Members that have one.
    pub blocked: Vec<MemberBlocked>,
}

/// A member of a batch and what stops it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MemberBlocked {
    /// The ticket.
    pub item: String,
    /// What stops it.
    pub blockers: Vec<Blocker>,
}

/// A wait that dispatch and the projection do not both have.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Disagreement {
    /// The ticket.
    pub item: String,
    /// What differs.
    pub text: String,
}

/// The answer.
#[derive(Clone, Debug, Serialize)]
pub struct Why {
    /// [`FORMAT`].
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// The plan's revision.
    pub revision: u64,
    /// The quiet limit in seconds.
    pub quiet_after_seconds: u64,
    /// How many tickets may work at once, when the projection gave it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lanes: Option<u32>,
    /// Open batches and loose changes.
    pub items: Vec<ItemWhy>,
    /// Where the projection and dispatch differ.
    pub disagreements: Vec<Disagreement>,
    /// Sources that were not read.
    pub notes: Vec<String>,
}

/// What is read from outside the plan.
pub struct Observed {
    /// Now, Unix milliseconds.
    pub now_ms: i64,
    /// Open ix-build requests by upper-case ticket, or why they were not read.
    pub builds: Result<BTreeMap<String, Vec<String>>, String>,
    /// The projection, when it could be made, and else why not.
    pub projection: Result<Projection, String>,
}

fn last_move_ms(plan: &Plan, id: &str) -> i64 {
    let since = plan.status(id).map_or(0, |status| status.since_ms);
    plan.history
        .iter()
        .filter(|event| event.names(id))
        .map(|event| event.at_ms)
        .fold(since, i64::max)
}

fn motion(plan: &Plan, id: &str, footprint: &Footprint, observed: &Observed) -> Motion {
    let Some(status) = plan.status(id) else {
        return Motion::NotStarted;
    };
    if status.wait.is_some() {
        return Motion::Held;
    }
    if status.lane.is_none() {
        return Motion::NotStarted;
    }
    let idle_seconds =
        u64::try_from((observed.now_ms - last_move_ms(plan, id)).max(0) / 1000).unwrap_or(0);
    let quiet = idle_seconds > QUIET_AFTER_SECONDS;
    match &observed.builds {
        Ok(builds) => {
            let requests = footprint
                .tickets
                .iter()
                .filter_map(|ticket| builds.get(&ticket.to_ascii_uppercase()))
                .flatten()
                .cloned()
                .collect::<Vec<_>>();
            if !requests.is_empty() {
                Motion::ActiveBuild {
                    requests,
                    idle_seconds,
                }
            } else if quiet {
                Motion::Quiet { idle_seconds }
            } else {
                Motion::Moving { idle_seconds }
            }
        }
        Err(reason) if quiet => Motion::QuietUnknown {
            idle_seconds,
            reason: reason.clone(),
        },
        Err(_) => Motion::Moving { idle_seconds },
    }
}

/// What the plan's own facts say stops `id`, and what overlap it cannot judge.
struct Judged {
    blockers: Vec<Blocker>,
    possible: Vec<PossibleOverlap>,
    unknown_coverage: Option<String>,
}

struct Context<'a> {
    plan: &'a Plan,
    rules: &'a Rules,
    busy: &'a [(String, Footprint)],
    lanes: Option<u32>,
    running: u32,
    evidence: &'a Evidence,
}

fn blocker(hold: Hold) -> Blocker {
    match hold {
        Hold::ManualHold { wait } => Blocker::Hold {
            kind: wait.kind,
            on: wait.on,
            reason: wait.reason,
        },
        Hold::DependencyOpen { ticket, state, .. } => Blocker::OpenDependency { ticket, state },
        Hold::WaitsOnBatch { batch } => Blocker::WaitsOnBatch { batch },
        Hold::FileConflict { with, files } => Blocker::MeasuredOverlap { with, files },
        hold => Blocker::Dispatch { hold },
    }
}

fn judge(cx: &Context<'_>, id: &str, footprint: &Footprint) -> Judged {
    let status = cx.plan.status(id);
    let mut blockers = eligibility(cx.plan, id, cx.busy, cx.evidence)
        .into_iter()
        .map(blocker)
        .collect::<Vec<_>>();
    let assigned = status.is_some_and(|status| status.lane.is_some());
    let covered = !footprint.files.is_empty();
    let mut possible = Vec::new();
    for (with, other) in cx.busy.iter().filter(|(with, _)| with != id) {
        if !footprint.tickets.is_disjoint(&other.tickets) {
            continue;
        }
        let Some(repository) = footprint
            .repositories
            .intersection(&other.repositories)
            .next()
        else {
            continue;
        };
        let files = footprint.shared(other);
        if files.is_empty() && (!covered || other.files.is_empty()) {
            let side = if covered { with.as_str() } else { id };
            possible.push(PossibleOverlap {
                with: with.clone(),
                repository: repository.clone(),
                unknown: format!(
                    "{side} names no files, so overlap is neither shown nor ruled out"
                ),
            });
        }
    }
    if let Some(lanes) = cx.lanes
        && !assigned
        && cx.running >= lanes
    {
        blockers.push(Blocker::LaneLimit {
            lanes,
            running: cx.running,
        });
    }
    let unknown_coverage = (!covered)
        .then(|| "no recorded radius names files, so file conflicts cannot be judged".to_owned());
    Judged {
        blockers,
        possible,
        unknown_coverage,
    }
}

fn is_final(plan: &Plan, rules: &Rules, kind: Kind, id: &str) -> Result<bool, PlanError> {
    let Some(status) = plan.status(id) else {
        return Ok(true);
    };
    Ok(rules.lifecycle(kind, id, status)?.is_final(&status.state))
}

fn members_of(cx: &Context<'_>, batch: &str) -> Result<Members, PlanError> {
    let mut members = Members {
        eligible_now: Vec::new(),
        blocked: Vec::new(),
    };
    let Some(batch) = cx.plan.batch(batch) else {
        return Ok(members);
    };
    for member in &batch.members {
        if is_final(cx.plan, cx.rules, Kind::Change, member)? {
            continue;
        }
        let footprint = Footprint::of(cx.plan, member);
        let judged = judge(cx, member, &footprint);
        // A member is held by its own dependencies, the batch's lane and files are not its own.
        let blockers = judged
            .blockers
            .into_iter()
            .filter(|blocker| {
                matches!(
                    blocker,
                    Blocker::Hold { .. }
                        | Blocker::OpenDependency { .. }
                        | Blocker::WaitsOnBatch { .. }
                )
            })
            .collect::<Vec<_>>();
        if blockers.is_empty() {
            members.eligible_now.push(member.clone());
        } else {
            members.blocked.push(MemberBlocked {
                item: member.clone(),
                blockers,
            });
        }
    }
    Ok(members)
}

/// Why each open batch and loose change of `plan` is not moving; with `only`, that item.
///
/// # Errors
///
/// A lifecycle the plan names is not in the packs.
pub fn explain(
    plan: &Plan,
    rules: &Rules,
    program: &str,
    revision: u64,
    only: Option<&str>,
    observed: &Observed,
) -> Result<Why, PlanError> {
    explain_with_evidence(
        plan,
        rules,
        program,
        revision,
        only,
        observed,
        &Evidence::default(),
    )
}

#[implements("FR-090-AC-5")]
pub(super) fn explain_with_evidence(
    plan: &Plan,
    rules: &Rules,
    program: &str,
    revision: u64,
    only: Option<&str>,
    observed: &Observed,
    evidence: &Evidence,
) -> Result<Why, PlanError> {
    if let Some(only) = only {
        super::queue::item(plan, only)?;
    }
    let busy = in_progress(plan, rules)?;
    let mut notes = Vec::new();
    let lanes = match &observed.projection {
        Ok(projection) if projection.inputs.lanes_source == "assumed" => {
            notes.push(
                "lane limit not judged: the program names no lanes and --lanes was not given"
                    .to_owned(),
            );
            None
        }
        Ok(projection) => Some(projection.inputs.lanes),
        Err(reason) => {
            notes.push(format!(
                "lane limits and projection waits not read: {reason}"
            ));
            None
        }
    };
    if let Err(reason) = &observed.builds {
        notes.push(format!("build queue not read: {reason}"));
    }
    let mut running = 0_u32;
    for change in &plan.changes {
        if change.status.lane.is_some()
            && change.status.wait.is_none()
            && !is_final(plan, rules, Kind::Change, &change.ticket)?
        {
            running = running.saturating_add(1);
        }
    }
    // What dispatch offers an unassigned lane: the same rules, so "eligible now" is its answer.
    let next = next_with_evidence(plan, rules, "", evidence)?;
    let offered = next
        .queue
        .into_iter()
        .map(|takeable| takeable.item)
        .collect::<BTreeSet<_>>();
    let cx = Context {
        plan,
        rules,
        busy: &busy,
        lanes,
        running,
        evidence,
    };
    let mut items = Vec::new();
    for kind in [Kind::Batch, Kind::Change] {
        for id in plan.ids(kind) {
            if only.is_some_and(|only| !only.eq_ignore_ascii_case(id))
                || is_final(plan, rules, kind, id)?
                || (only.is_none() && container(plan, rules, id)?.is_some())
            {
                continue;
            }
            let footprint = Footprint::of(plan, id);
            let mut judged = judge(&cx, id, &footprint);
            for withheld in next.withheld.iter().filter(|held| held.item == id) {
                if let Withhold::SharedFiles { with, files } = &withheld.why {
                    let hold = Blocker::MeasuredOverlap {
                        with: with.clone(),
                        files: files.clone(),
                    };
                    if !judged.blockers.contains(&hold) {
                        judged.blockers.push(hold);
                    }
                }
            }
            let status = plan.status(id);
            let motion = motion(plan, id, &footprint, observed);
            let eligible_now = offered.contains(id);
            items.push(ItemWhy {
                item: id.to_owned(),
                kind,
                state: status
                    .map(|status| status.state.clone())
                    .unwrap_or_default(),
                lane: status.and_then(|status| status.lane.clone()),
                motion,
                blockers: judged.blockers,
                possible_overlap: judged.possible,
                unknown_coverage: judged.unknown_coverage,
                eligible_now,
                members: (kind == Kind::Batch)
                    .then(|| members_of(&cx, id))
                    .transpose()?,
            });
        }
    }
    let disagreements = match &observed.projection {
        Ok(projection) => disagreements(plan, rules, projection, only, evidence)?,
        Err(_) => Vec::new(),
    };
    Ok(Why {
        format: FORMAT,
        program: program.to_owned(),
        revision,
        quiet_after_seconds: QUIET_AFTER_SECONDS,
        lanes,
        items,
        disagreements,
        notes,
    })
}

fn projected(projection: &Projection) -> BTreeMap<&str, &TicketProjection> {
    projection
        .batches
        .iter()
        .flat_map(|batch| &batch.tickets)
        .chain(&projection.unbatched)
        .map(|ticket| (ticket.ticket.as_str(), ticket))
        .collect()
}

/// The tickets the projection waits for that dispatch also reads: holds and dependencies. Merge
/// order and lanes are about landing and capacity, which the open-dependency rule does not read.
fn projection_waits(ticket: &TicketProjection) -> BTreeSet<&str> {
    ticket
        .waits_for
        .iter()
        .filter(|wait: &&WaitsFor| matches!(wait.kind.as_str(), "dependency" | "hold"))
        .filter(|wait| wait.wait_kind.is_none())
        .filter_map(|wait| wait.on.as_deref())
        .collect()
}

fn disagreements(
    plan: &Plan,
    rules: &Rules,
    projection: &Projection,
    only: Option<&str>,
    evidence: &Evidence,
) -> Result<Vec<Disagreement>, PlanError> {
    let projected = projected(projection);
    let mut found = Vec::new();
    for change in &plan.changes {
        let id = change.ticket.as_str();
        if only.is_some_and(|only| !only.eq_ignore_ascii_case(id))
            || is_final(plan, rules, Kind::Change, id)?
        {
            continue;
        }
        let Some(ticket) = projected.get(id) else {
            continue;
        };
        let mut dispatch = BTreeSet::new();
        for hold in eligibility(plan, id, &[], evidence) {
            match hold {
                Hold::DependencyOpen { ticket, .. } => {
                    dispatch.insert(ticket);
                }
                Hold::WaitsOnBatch { batch } => {
                    dispatch.insert(batch);
                }
                Hold::ManualHold { wait } if wait.kind.is_none() => dispatch.extend(wait.on),
                _ => {}
            }
        }
        if !dispatch.is_empty()
            && matches!(
                ticket.start,
                crate::project::model::Instant::Estimate { actual: true, .. }
            )
        {
            found.push(Disagreement {
                item: id.to_owned(),
                text: format!(
                    "a lane started it while it still waits on {}",
                    dispatch.iter().cloned().collect::<Vec<_>>().join(", ")
                ),
            });
        }
        let scheduled = projection_waits(ticket);
        for held in dispatch
            .iter()
            .filter(|on| !scheduled.contains(on.as_str()))
        {
            found.push(Disagreement {
                item: id.to_owned(),
                text: format!(
                    "dispatch holds it on {held}; the projection schedules it without waiting on {held}"
                ),
            });
        }
        for waits in scheduled.iter().filter(|on| !dispatch.contains(**on)) {
            found.push(Disagreement {
                item: id.to_owned(),
                text: format!(
                    "the projection waits on {waits}; dispatch would not hold it for {waits}"
                ),
            });
        }
    }
    Ok(found)
}

/// The text a person reads.
#[must_use]
pub fn text(why: &Why) -> String {
    let mut lines = Vec::new();
    for item in &why.items {
        lines.push(format!(
            "{} {} in {}: {}",
            item.kind.as_str(),
            item.item,
            item.state,
            motion_text(&item.motion, item.eligible_now)
        ));
        lines.extend(
            item.blockers
                .iter()
                .map(|b| format!("  blocked: {}", blocker_text(b))),
        );
        for overlap in &item.possible_overlap {
            lines.push(format!(
                "  possible overlap with {} in {} (not measured): {}",
                overlap.with, overlap.repository, overlap.unknown
            ));
        }
        if let Some(reason) = &item.unknown_coverage {
            lines.push(format!("  unknown coverage: {reason}"));
        }
        if let Some(members) = &item.members {
            if !members.eligible_now.is_empty() {
                lines.push(format!(
                    "  eligible now: {}",
                    members.eligible_now.join(", ")
                ));
            }
            for member in &members.blocked {
                for blocker in &member.blockers {
                    lines.push(format!(
                        "  {} waits: {}",
                        member.item,
                        blocker_text(blocker)
                    ));
                }
            }
        }
    }
    for note in &why.notes {
        lines.push(format!("not read: {note}"));
    }
    for item in &why.disagreements {
        lines.push(format!("disagree {}: {}", item.item, item.text));
    }
    if lines.is_empty() {
        lines.push("no open item in the plan".to_owned());
    }
    lines.join("\n")
}

fn motion_text(motion: &Motion, eligible_now: bool) -> String {
    let minutes = |seconds: &u64| seconds / 60;
    match motion {
        Motion::NotStarted if eligible_now => "ready, no lane has taken it".to_owned(),
        Motion::NotStarted => "not started".to_owned(),
        Motion::Held => "held".to_owned(),
        Motion::Moving { idle_seconds } => {
            format!("moving, last move {}m ago", minutes(idle_seconds))
        }
        Motion::ActiveBuild {
            requests,
            idle_seconds,
        } => format!(
            "building ({}), last move {}m ago",
            requests.join(", "),
            minutes(idle_seconds)
        ),
        Motion::Quiet { idle_seconds } => {
            format!("quiet: no move for {}m and no build", minutes(idle_seconds))
        }
        Motion::QuietUnknown {
            idle_seconds,
            reason,
        } => format!(
            "no move for {}m; a quiet stall cannot be told from a long build ({reason})",
            minutes(idle_seconds)
        ),
    }
}

fn blocker_text(blocker: &Blocker) -> String {
    match blocker {
        Blocker::Hold {
            kind: Some(kind),
            on: Some(on),
            reason,
        } => {
            format!("{}: {reason} (cleared by {on})", kind.as_str())
        }
        Blocker::Hold { on, reason, .. } => match on {
            Some(on) => format!("held on {on}: {reason}"),
            None => format!("held: {reason}"),
        },
        Blocker::WaitsOnBatch { batch } => format!("waits for batch {batch}"),
        Blocker::Dispatch { hold } => format!("{hold:?}"),
        Blocker::OpenDependency { ticket, state } => {
            format!("depends on {ticket}, which is {state}")
        }
        Blocker::MeasuredOverlap { with, files } => {
            format!("{with} is changing {}", files.join(", "))
        }
        Blocker::LaneLimit { lanes, running } => {
            format!("all {lanes} lane(s) are in use ({running} in progress)")
        }
    }
}
