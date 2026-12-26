// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The projection as text.

use std::fmt::Write as _;

use crate::flow::pack::time_text;

use super::model::{
    BatchProjection, Instant, Projection, StageEstimate, TicketProjection, WaitsFor,
};

/// `4h 20m`, `3d 2h`, `45s`.
fn duration(seconds: i64) -> String {
    let (days, hours, minutes) = (
        seconds / 86_400,
        seconds % 86_400 / 3600,
        seconds % 3600 / 60,
    );
    match (days, hours, minutes) {
        (0, 0, 0) => format!("{seconds}s"),
        (0, 0, m) => format!("{m}m"),
        (0, h, m) => format!("{h}h {m:02}m"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

fn at(ms: i64) -> String {
    time_text(ms.div_euclid(1000)).replace(":00Z", "Z")
}

fn instant(value: &Instant) -> String {
    match value {
        Instant::Estimate { span, actual: true } => at(span.median_ms),
        Instant::Estimate { span, .. } => format!(
            "{} ({} to {})",
            at(span.median_ms),
            at(span.low_ms),
            at(span.high_ms)
        ),
        Instant::NoEstimate { reason } => format!("no estimate: {reason}"),
    }
}

fn stage(estimate: &StageEstimate) -> String {
    match (estimate.median_seconds, &estimate.no_estimate) {
        (Some(median), _) => format!(
            "{}: median {} ({} to {}), {} tickets",
            estimate.stage,
            duration(median),
            duration(estimate.low_seconds.unwrap_or(median)),
            duration(estimate.high_seconds.unwrap_or(median)),
            estimate.samples
        ),
        (None, reason) => format!(
            "{}: no estimate: {}",
            estimate.stage,
            reason.as_deref().unwrap_or("no reason recorded")
        ),
    }
}

fn waits(entries: &[WaitsFor]) -> String {
    entries
        .iter()
        .map(|wait| match (&wait.on, wait.wait_kind) {
            (Some(on), Some(kind)) => {
                format!("{}: {} (cleared by {on})", kind.as_str(), wait.reason)
            }
            (Some(on), None) => format!("{} on {on} ({})", wait.kind, wait.reason),
            (None, _) => format!("{} ({})", wait.kind, wait.reason),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn ticket(out: &mut String, ticket: &TicketProjection) {
    let mark = if ticket.critical { " *critical" } else { "" };
    let order = ticket
        .merge_order
        .map_or_else(String::new, |order| format!(", merges #{order}"));
    let _ = writeln!(
        out,
        "    {} {}{order}{mark}{}",
        ticket.ticket,
        if ticket.ended { "done" } else { &ticket.stage },
        ticket
            .lane
            .as_ref()
            .map_or_else(String::new, |lane| format!(" on {lane}"))
    );
    for pr in &ticket.pull_requests {
        let _ = writeln!(out, "      PR {}#{} {}", pr.repository, pr.number, pr.state);
    }
    if !ticket.waits_for.is_empty() {
        let _ = writeln!(out, "      waits for: {}", waits(&ticket.waits_for));
    }
    if !ticket.ended {
        let _ = writeln!(out, "      start  {}", instant(&ticket.start));
    }
    let _ = writeln!(out, "      finish {}", instant(&ticket.finish));
}

fn batch(out: &mut String, batch: &BatchProjection) {
    let group = match (&batch.landing_group, batch.merge_order) {
        (Some(group), Some(order)) => format!(" [landing group {group}, #{order}]"),
        _ => String::new(),
    };
    let _ = writeln!(
        out,
        "\nBatch {} ({}) {} since {}{group}",
        batch.name,
        batch.repository,
        batch.stage,
        at(batch.since_ms)
    );
    if !batch.waits_for.is_empty() {
        let _ = writeln!(out, "  waits for: {}", waits(&batch.waits_for));
    }
    let _ = writeln!(out, "  start  {}", instant(&batch.start));
    let _ = writeln!(out, "  finish {}", instant(&batch.finish));
    for part in &batch.tickets {
        ticket(out, part);
    }
}

/// The text of `projection`.
#[must_use]
pub fn text(projection: &Projection) -> String {
    let mut out = String::new();
    let inputs = &projection.inputs;
    let _ = writeln!(
        out,
        "Projection of {} (plan revision {}) as of {}",
        projection.program,
        projection.revision,
        at(projection.as_of_ms)
    );
    let _ = writeln!(
        out,
        "Lanes: {} ({}). Read: {} stays from logs, {} from the plan's history, {} pull requests. Ranges are the quicker and slower quarter of each stage.",
        inputs.lanes,
        inputs.lanes_source,
        inputs.log_stays,
        inputs.history_stays,
        inputs.pull_requests
    );
    let _ = writeln!(out, "\nStages:");
    for estimate in &projection.stages {
        let _ = writeln!(out, "  {}", stage(estimate));
    }
    for part in &projection.batches {
        batch(&mut out, part);
    }
    if !projection.unbatched.is_empty() {
        let _ = writeln!(out, "\nTickets in no batch:");
        for part in &projection.unbatched {
            ticket(&mut out, part);
        }
    }
    let _ = writeln!(out, "\nPlan finish: {}", instant(&projection.finish));
    let path = &projection.critical_path;
    if let Some(reason) = &path.no_estimate {
        let _ = writeln!(out, "Critical path: no estimate: {reason}");
    } else {
        let chain = path
            .steps
            .iter()
            .map(|step| match &step.after_by {
                Some(kind) => format!("-({kind})-> {}", step.ticket),
                None => step.ticket.clone(),
            })
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(out, "Critical path: {chain}");
    }
    let test = &projection.backtest;
    match (&test.no_estimate, test.median_abs_error_seconds) {
        (_, Some(error)) => {
            let _ = writeln!(
                out,
                "Backtest on {} finished journeys: typical error {} (median absolute), {} {} on average, {} inside the range",
                test.samples,
                duration(error),
                duration(test.median_signed_error_seconds.unwrap_or(0).abs()),
                if test.median_signed_error_seconds.unwrap_or(0) >= 0 {
                    "too slow"
                } else {
                    "too fast"
                },
                test.within_range
            );
        }
        (reason, None) => {
            let _ = writeln!(
                out,
                "Backtest: no estimate: {}",
                reason.as_deref().unwrap_or("no reason recorded")
            );
        }
    }
    if !inputs.notes.is_empty() {
        let _ = writeln!(out, "\nNotes:");
        for note in &inputs.notes {
            let _ = writeln!(out, "  {note}");
        }
    }
    out.trim_end().to_owned()
}
