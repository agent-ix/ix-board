// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Text output of the plan commands.

use std::fmt::Write;

use super::cli::{Changed, NO_BASIS, NOT_RECORDED, NextReport, RadiusReport, ShowReport};
use super::document::{Event, Kind, Plan, Radius, Status};
use super::edit::RADIUS_SET;
use super::queue::{Withhold, members, repository};
use super::waves::QueueReport;
use crate::work_scope::rfc3339;

fn status_text(status: &Status) -> String {
    let mut text = format!("{} since {}", status.state, rfc3339(status.since_ms));
    if let Some(lane) = &status.lane {
        let _ = write!(text, ", lane {lane}");
    }
    if let Some(wait) = &status.wait {
        let _ = write!(text, ", waits: {}", wait.reason);
        if let Some(on) = &wait.on {
            let _ = write!(text, " (on {on})");
        }
        let _ = write!(text, ", returns to {}", wait.resumes_to);
    }
    text
}

fn event_text(event: &Event) -> String {
    let mut text = format!(
        "{} {} {} {}",
        rfc3339(event.at_ms),
        event.by,
        event.command,
        event.item
    );
    match (&event.operation, &event.from, &event.to) {
        _ if event.command == RADIUS_SET => {
            let _ = write!(
                text,
                ": radius {} to {}",
                event.from.as_deref().unwrap_or("none"),
                event.to.as_deref().unwrap_or("none")
            );
        }
        (Some(operation), Some(from), Some(to)) => {
            let _ = write!(text, ": {operation}, {from} to {to}");
        }
        (_, _, Some(to)) => {
            let _ = write!(text, ": starts in {to}");
        }
        _ => {}
    }
    if event.reached_before_recording {
        text.push_str(" (reached before recording; time is when it was seen)");
    }
    if !event.members.is_empty() {
        let _ = write!(text, " [{}]", event.members.join(", "));
    }
    if let Some(other) = &event.other {
        let _ = write!(text, " ({other})");
    }
    if let Some(reason) = &event.reason {
        let _ = write!(text, " reason: {reason}");
    }
    if let Some(guard) = &event.guard_not_checked {
        let _ = write!(text, " GUARD NOT CHECKED: {guard}");
    }
    text
}

/// A blast radius in one line.
fn radius_text(radius: &Radius) -> String {
    let list = |entries: &[String]| {
        if entries.is_empty() {
            "none".to_owned()
        } else {
            entries.join(", ")
        }
    };
    let risk = radius.risk.as_ref().map_or_else(
        || "not recorded".to_owned(),
        |risk| format!("{} ({})", risk.level, risk.reason),
    );
    let builds = radius
        .expected_builds
        .map_or_else(|| "not recorded".to_owned(), |builds| builds.to_string());
    let mut text = format!(
        "depends on {}; repositories {}; files {}; risk {risk}; expected builds {builds}",
        list(&radius.depends_on),
        list(&radius.repositories),
        list(&radius.files),
    );
    if !radius.size.is_empty() {
        let size = radius
            .size
            .iter()
            .map(|(name, amount)| format!("{name}={amount}"))
            .collect::<Vec<_>>();
        let _ = write!(text, "; size {}", size.join(", "));
    }
    if !radius.complexity.is_empty() {
        let factors = radius
            .complexity
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>();
        let _ = write!(text, "; complexity {}", factors.join(", "));
    }
    if let Some(consequence) = &radius.consequence {
        let _ = write!(text, "; consequence: {consequence}");
    }
    let range = |likely: Option<u64>, high: Option<u64>, unit: &str| match (likely, high) {
        (Some(likely), Some(high)) => format!("{likely}-{high} {unit}"),
        _ => format!("{unit} {NO_BASIS}"),
    };
    let estimate = radius.estimate.as_ref().map_or_else(
        || NO_BASIS.to_owned(),
        |estimate| {
            format!(
                "{}, {}",
                range(estimate.time_likely_s, estimate.time_high_s, "s"),
                range(estimate.tokens_likely, estimate.tokens_high, "tokens")
            )
        },
    );
    let _ = write!(text, "; estimate {estimate}");
    if let Some(actuals) = &radius.actuals {
        let part = |value: Option<u64>, unit: &str| {
            value.map_or_else(|| format!("{unit} not recorded"), |v| format!("{v} {unit}"))
        };
        let _ = write!(
            text,
            "; actual {}, {}",
            part(actuals.time_s, "s"),
            part(actuals.tokens, "tokens")
        );
        if !actuals.files.is_empty() {
            let _ = write!(text, ", {} files", actuals.files.len());
        }
    }
    text
}

fn item_line(plan: &Plan, id: &str, status: &Status) -> String {
    let members = members(plan, id);
    let list = if members.is_empty() {
        String::new()
    } else {
        format!(" [{}]", members.join(", "))
    };
    let others = plan
        .batch(id)
        .filter(|batch| !batch.other_repositories.is_empty())
        .map(|batch| format!(" and {}", batch.other_repositories.join(", ")))
        .unwrap_or_default();
    let mut line = format!(
        "  {id} {}{others}: {}{list}",
        repository(plan, id),
        status_text(status)
    );
    if let Some(batch) = plan.batch(id) {
        if !batch.waits_on.is_empty() {
            let _ = write!(line, "\n    waits on: {}", batch.waits_on.join(", "));
        }
        for build in &batch.builds {
            let _ = write!(
                line,
                "\n    build {} [{}]: {}",
                build.purpose,
                build.targets.join(", "),
                build.request.as_deref().unwrap_or("not submitted")
            );
        }
        if let Some(plan) = &batch.verification {
            let _ = write!(
                line,
                "\n    verification: targets [{}], review methods [{}], scope {}, rounds {}",
                plan.targets.join(", "),
                plan.review_methods.join(", "),
                plan.review_scope.as_deref().unwrap_or("not recorded"),
                plan.review_rounds
                    .map_or_else(|| "not recorded".to_owned(), |n| n.to_string())
            );
        }
    }
    if let Some(change) = plan.change(id) {
        let radius = match &change.radius {
            Some(radius) => radius_text(radius),
            None if !status.ended => NOT_RECORDED.to_owned(),
            None => "not recorded".to_owned(),
        };
        let _ = write!(line, "\n    radius: {radius}");
    }
    line
}

pub(super) fn radius(report: &RadiusReport) -> String {
    let mut lines = vec![format!(
        "radius of {} in program {} (revision {}): {}",
        report.ticket,
        report.program,
        report.revision,
        report
            .radius
            .as_ref()
            .map_or_else(|| NOT_RECORDED.to_owned(), radius_text)
    )];
    for change in &report.history {
        lines.push(format!(
            "  {} {}: {} -> {}",
            rfc3339(change.at_ms),
            change.by,
            change
                .from
                .as_ref()
                .map_or_else(|| "none".to_owned(), radius_text),
            change
                .to
                .as_ref()
                .map_or_else(|| "none".to_owned(), radius_text),
        ));
    }
    lines.join("\n")
}

pub(super) fn show(report: &ShowReport) -> String {
    let plan = &report.plan;
    let mut lines = vec![format!(
        "plan of program {} (revision {})",
        report.program, report.revision
    )];
    if plan.is_empty() {
        lines.push("nothing is planned".to_owned());
    }
    for (kind, title) in [
        (Kind::LandingGroup, "Landing groups, in landing order:"),
        (Kind::Batch, "Batches:"),
        (Kind::Change, "Changes:"),
    ] {
        let ids = plan.ids(kind);
        if ids.is_empty() {
            continue;
        }
        lines.push(title.to_owned());
        lines.extend(
            ids.iter()
                .filter_map(|id| Some(item_line(plan, id, plan.status(id)?))),
        );
    }
    for (name, batch) in &report.planning.batches {
        lines.push(format!("Planning work for {name}:"));
        for (kind, row) in &batch.analyses {
            let mut line = format!("  {}: {}", kind.label(), row.status.label());
            if let Some(entry) = &row.record {
                let _ = write!(
                    line,
                    " — {} ({} at {}, inputs {}, evidence {}, next {} by {})",
                    entry.finding,
                    entry.by,
                    rfc3339(entry.at_ms),
                    entry.inputs,
                    entry.evidence,
                    entry.next,
                    entry.owner
                );
            }
            lines.push(line);
        }
        let lanes = &batch.lanes;
        let requested = lanes
            .requested
            .map_or_else(|| "unknown".to_owned(), |n| n.to_string());
        let assigned = lanes
            .assigned
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let observed = lanes.observed.as_ref().map_or_else(
            || {
                format!(
                    "unknown ({})",
                    lanes.unknown_reason.as_deref().unwrap_or("no evidence")
                )
            },
            |rows| {
                format!(
                    "{} [{}]",
                    rows.len(),
                    rows.iter()
                        .map(|r| format!("{} at {}", r.lane, rfc3339(r.at_ms)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
        );
        lines.push(format!(
            "  lanes requested {requested}, assigned {} [{assigned}], observed {observed}",
            lanes.assigned.len()
        ));
    }
    if let Some(unplanned) = &report.planning.unplanned {
        lines.push("Open tickets outside batches:".to_owned());
        lines.push(super::unplanned::render(unplanned));
    }
    if !report.waves.waves.is_empty() {
        lines.push("Waves, batches that may run together:".to_owned());
        for wave in &report.waves.waves {
            let waits = if wave.waits_on.is_empty() {
                String::new()
            } else {
                format!(", after {}", wave.waits_on.join(", "))
            };
            lines.push(format!(
                "  wave {}: {}{waits}",
                wave.wave,
                wave.batches.join(", ")
            ));
        }
    }
    for batch in &report.waves.cyclic {
        lines.push(format!(
            "CYCLE: batch {batch} waits on itself, directly or through others"
        ));
    }
    for external in &report.waves.external {
        lines.push(format!(
            "UNRESOLVED WAIT: {external}, which the plan does not hold"
        ));
    }
    for row in &report.explain {
        for why in &row.dispatch {
            lines.push(match why {
                Withhold::Evidence { hold } => format!("why {}: {hold:?}", row.item),
                Withhold::OpenDependency { ticket, state } => format!(
                    "why {}: plan next withholds it, it depends on {ticket}, which is {state}",
                    row.item
                ),
                Withhold::SharedFiles { with, files } => format!(
                    "why {}: plan next withholds it, {with} also changes {}",
                    row.item,
                    files.join(", ")
                ),
            });
        }
        if let Some(wait) = &row.wait {
            lines.push(format!(
                "why {}: plan next lists it as waiting: {}",
                row.item, wait.reason
            ));
        }
        for line in &row.disagreements {
            lines.push(format!("DISAGREE: {line}"));
        }
    }
    if !plan.history.is_empty() {
        lines.push("History:".to_owned());
        lines.extend(
            plan.history
                .iter()
                .map(|event| format!("  {}", event_text(event))),
        );
    }
    lines.join("\n")
}

pub(super) fn queue(report: &QueueReport) -> String {
    let mut lines = vec![format!(
        "merge queue of program {} (revision {})",
        report.program, report.revision
    )];
    for group in &report.landing {
        let members = group
            .members
            .iter()
            .map(|member| format!("{}. {} ({})", member.order, member.batch, member.state))
            .collect::<Vec<_>>();
        lines.push(format!(
            "{}. landing group {} {} in {}{}: {}",
            group.position,
            group.group,
            group.repository,
            group.state,
            if group.ended { " (ended)" } else { "" },
            if members.is_empty() {
                "no batch".to_owned()
            } else {
                members.join(", ")
            }
        ));
    }
    for batch in &report.waiting {
        let waits = if batch.waits_on.is_empty() {
            String::new()
        } else {
            format!(", waits on {}", batch.waits_on.join(", "))
        };
        lines.push(format!(
            "waiting to merge: batch {} {} in {}{}{waits}",
            batch.batch,
            batch.repository,
            batch.state,
            batch
                .lane
                .as_ref()
                .map_or_else(String::new, |lane| format!(", lane {lane}"))
        ));
    }
    for build in &report.builds {
        let state = match (&build.failed, &build.state, &build.unread, &build.request) {
            (Some(failed), ..) => format!("FAILED: {failed}"),
            (None, Some(state), ..) => state.clone(),
            (None, None, Some(why), _) => format!("unread: {why}"),
            (None, None, None, Some(_)) => "submitted".to_owned(),
            (None, None, None, None) => "not submitted".to_owned(),
        };
        lines.push(format!(
            "build of {} for {}{}: {state}",
            build.owner,
            build.purpose,
            build
                .request
                .as_ref()
                .map_or_else(String::new, |id| format!(" ({id})"))
        ));
    }
    lines.join("\n")
}

pub(super) fn changed(report: &Changed) -> String {
    let mut lines = vec![format!(
        "program {} is at revision {}",
        report.program, report.revision
    )];
    lines.extend(report.events.iter().map(event_text));
    lines.extend(report.cannot_tell.iter().map(|untold| {
        format!(
            "CANNOT TELL {} of {}: missing {}",
            untold.rule,
            untold.item,
            untold.missing.join(", ")
        )
    }));
    lines.extend(report.skipped.iter().map(|skipped| {
        format!(
            "NOT MADE {} of {}: {}",
            skipped.operation, skipped.item, skipped.reason
        )
    }));
    lines.extend(report.requests.iter().map(|request| {
        format!(
            "TEST ASKED for {} in {} on main {}: {}{}",
            request.group,
            request.repository,
            request.base,
            request.members.join(", "),
            request
                .submitted
                .as_ref()
                .map_or_else(String::new, |id| format!(" (submitted: {id})"))
        )
    }));
    lines.extend(report.requests.iter().filter_map(|request| {
        request.failed.as_ref().map(|why| {
            format!(
                "TEST BUILD FAILED for {} on main {}: {why}",
                request.group, request.base,
            )
        })
    }));
    lines.join("\n")
}

pub(super) fn next(report: &NextReport) -> String {
    let mut lines = Vec::new();
    for (index, item) in report.next.queue.iter().enumerate() {
        let members = if item.members.is_empty() {
            String::new()
        } else {
            format!(" [{}]", item.members.join(", "))
        };
        lines.push(format!(
            "{} {} {} {} in {}{}{members}",
            if index == 0 { "NEXT" } else { "then" },
            item.kind.as_str(),
            item.item,
            item.repository,
            item.state,
            if item.assigned { "" } else { ", no lane yet" },
        ));
        if index == 0 {
            lines.push(format!("     operations: {}", item.operations.join(", ")));
        }
    }
    if lines.is_empty() {
        lines.push(format!("nothing for {} in the plan", report.lane));
    }
    for ended in &report.next.ended {
        lines.push(format!(
            "left out {}: its batch {} ended in {}",
            ended.item, ended.batch, ended.batch_state
        ));
    }
    for withheld in &report.next.withheld {
        lines.push(match &withheld.why {
            Withhold::Evidence { hold } => format!("withheld {}: {hold:?}", withheld.item),
            Withhold::OpenDependency { ticket, state } => format!(
                "withheld {}: it depends on {ticket}, which is {state}",
                withheld.item
            ),
            Withhold::SharedFiles { with, files } => format!(
                "withheld {}: {with} also changes {}",
                withheld.item,
                files.join(", ")
            ),
        });
    }
    for waiting in &report.next.waiting {
        lines.push(match &waiting.wait {
            Some(wait) => format!(
                "waits {} in {} since {}: {}{}",
                waiting.item,
                waiting.state,
                rfc3339(wait.since_ms),
                wait.reason,
                wait.on
                    .as_ref()
                    .map(|on| format!(" (on {on})"))
                    .unwrap_or_default()
            ),
            None => format!("waits {} in {}", waiting.item, waiting.state),
        });
    }
    lines.join("\n")
}
