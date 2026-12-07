// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Human text for the fleet report; it carries the same rows, defects and `complete` as JSON.

use super::report::{Defect, FleetReport, LaneRow};
use ix_trace_rs::implements;
use std::fmt::Write;

fn class_text(row: &LaneRow) -> String {
    let name = match serde_json::to_value(row.class) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    };
    match (&row.reason, name.as_str()) {
        (Some(reason), "BLOCKED") => format!("BLOCKED({reason})"),
        (Some(reason), _) => format!("{name}({reason})"),
        (None, _) => name,
    }
}

/// The operator pause and the lane focus of a row, as text appended to its line.
#[implements("FR-034-AC-45", "FR-037-AC-9")]
fn lane_notes(row: &LaneRow) -> String {
    let mut notes = String::new();
    if let Some(pause) = &row.pause {
        let _ = write!(
            notes,
            "  paused until_ms={} by={}: {}",
            pause
                .until_ms
                .map_or_else(|| "-".to_owned(), |until| until.to_string()),
            pause.by,
            pause.reason.as_deref().unwrap_or("-")
        );
    }
    if let Some(focus) = &row.lane_focus {
        let _ = write!(
            notes,
            "  focus={}:{}",
            focus.target.kind.as_str(),
            focus.target.id
        );
    }
    if let Some(derived) = &row.focus {
        let _ = write!(notes, "  branch_focus={derived}");
    }
    notes
}

fn defect_text(defect: &Defect) -> String {
    let kind = match serde_json::to_value(defect.kind) {
        Ok(serde_json::Value::String(kind)) => kind,
        _ => String::new(),
    };
    let first_seen = defect
        .first_seen_ms
        .map_or_else(String::new, |ms| format!(" first_seen_ms={ms}"));
    format!(
        "{} source={} host={} lane={} observed_ms={}{} {}",
        kind,
        defect.source,
        defect.host.as_deref().unwrap_or("-"),
        defect.lane.as_deref().unwrap_or("-"),
        defect.observed_ms,
        first_seen,
        defect.reason
    )
}

/// Renders the report as text: one line per lane, one per defect, then `complete`.
#[implements("FR-034-AC-20", "FR-034-AC-29")]
pub fn render_text(report: &FleetReport) -> String {
    let mut out = String::new();
    for row in &report.rows {
        if let Some(activity) = &row.activity {
            let _ = writeln!(
                out,
                "{}  {}  {}{}{}{}  {}",
                row.lane,
                row.host,
                class_text(row),
                lane_notes(row),
                if row.stale_order { " stale_order" } else { "" },
                if activity.long_wait { " long-wait" } else { "" },
                activity
                    .phrases
                    .iter()
                    .map(|phrase| phrase.split_whitespace().collect::<Vec<_>>().join(" "))
                    .collect::<Vec<_>>()
                    .join("; "),
            );
            continue;
        }
        let age = row
            .state_age_secs
            .map_or_else(|| "-".to_owned(), |secs| format!("{secs}s"));
        let last = row
            .last_event_ms
            .map_or_else(|| "-".to_owned(), |ms| ms.to_string());
        let _ = writeln!(
            out,
            "{}  {}  {}{}  age={}  last_event_ms={}{}",
            row.lane,
            row.host,
            class_text(row),
            lane_notes(row),
            age,
            last,
            if row.thresholds_defaulted {
                "  thresholds_defaulted"
            } else {
                ""
            }
        );
    }
    for host in &report.hosts {
        let blocked = report
            .rows
            .iter()
            .find(|row| row.host == host.host)
            .and_then(|row| {
                row.evidence
                    .iter()
                    .find(|item| item.source == "prometheus.blocked")
            })
            .map_or("", |item| item.item.as_str());
        let _ = writeln!(
            out,
            "host {}: lanes={} working={} not_working={} {}",
            host.host, host.lanes, host.working, host.not_working, blocked
        );
    }
    for defect in &report.defects {
        let _ = writeln!(out, "defect: {}", defect_text(defect));
    }
    for notice in &report.notices {
        let _ = writeln!(out, "notice: {}", defect_text(notice));
    }
    let _ = write!(out, "complete: {}", report.complete);
    out
}
