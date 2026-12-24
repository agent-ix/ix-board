// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A role's declared obligations and whether each is done. The kb note `Coordinator
//! obligations` declares them in an `## Obligations` table; this module holds none. An action
//! is a recorded line saying an obligation was acted on at a time.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::duration::IsoDuration;
use super::records::Sections;
use crate::flow::pack::{time_seconds, time_text};

const COLUMNS: [&str; 7] = ["Id", "Title", "Role", "Every", "At", "Zone", "Window"];
const DAY: i64 = 86_400;

/// How often an obligation recurs.
#[derive(Clone, Debug)]
enum Schedule {
    /// At least this often.
    Every(IsoDuration),
    /// A deadline at each clock time of each day in a fixed offset; an action counts from
    /// `window` before the deadline.
    Clock {
        /// Seconds after local midnight.
        at: Vec<i64>,
        /// Seconds east of UTC.
        offset: i64,
        window: IsoDuration,
    },
}

#[derive(Clone, Debug)]
struct Declared {
    id: String,
    title: String,
    role: String,
    schedule: Schedule,
}

#[derive(Debug, Deserialize)]
struct Action {
    obligation: String,
    at: String,
}

/// Whether one obligation is done.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ObligationStatus {
    /// The declared id.
    pub id: String,
    /// The declared title.
    pub title: String,
    /// The declared role.
    pub role: String,
    /// Done: see the note's rules for Every and At.
    pub done: bool,
    /// The newest action at or before the time of the check.
    pub last_action_at: Option<String>,
    /// When it falls due next if done, or fell due if not.
    pub due_at: Option<String>,
}

/// The report of a check.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ObligationReport {
    /// The time of the check.
    pub checked_at: String,
    /// One entry for each declared obligation.
    pub obligations: Vec<ObligationStatus>,
    /// Actions that name no declared obligation.
    pub unknown_actions: Vec<String>,
}

impl ObligationReport {
    /// Every declared obligation is done and every action names one.
    #[must_use]
    pub fn clean(&self) -> bool {
        !self.obligations.is_empty()
            && self.unknown_actions.is_empty()
            && self.obligations.iter().all(|o| o.done)
    }
}

/// Reads the `## Obligations` table of the note at `declared`.
fn read_declared(declared: &Path) -> Result<Vec<Declared>, String> {
    let text = fs::read_to_string(declared).map_err(|e| format!("{}: {e}", declared.display()))?;
    let sections = Sections::new(&text);
    let header = sections.header("Obligations");
    if header != COLUMNS {
        return Err(format!(
            "{}: the `## Obligations` table must have the columns {}",
            declared.display(),
            COLUMNS.join(" | ")
        ));
    }
    let rows = sections.table("Obligations");
    let declared_rows = rows
        .iter()
        .map(|row| declare(row).map_err(|e| format!("{}: {e}", declared.display())))
        .collect::<Result<Vec<_>, _>>()?;
    if declared_rows.is_empty() {
        return Err(format!("{}: no obligation is declared", declared.display()));
    }
    Ok(declared_rows)
}

fn declare(row: &[String]) -> Result<Declared, String> {
    let [id, title, role, every, at, zone, window] = row else {
        return Err(format!(
            "a row of {} cells, not {}",
            row.len(),
            COLUMNS.len()
        ));
    };
    let schedule = match (every.is_empty(), at.is_empty()) {
        (false, true) => {
            let every = IsoDuration::parse(every, true).map_err(|e| format!("{id}: {e}"))?;
            if every.after_seconds(0).is_none() {
                return Err(format!("{id}: Every may not hold years or months"));
            }
            Schedule::Every(every)
        }
        (true, false) => Schedule::Clock {
            at: at
                .split(',')
                .map(|t| clock(t.trim()))
                .collect::<Result<Vec<i64>, String>>()
                .map_err(|e| format!("{id}: {e}"))?,
            offset: offset(zone).map_err(|e| format!("{id}: {e}"))?,
            window: IsoDuration::parse(window, true).map_err(|e| format!("{id}: Window: {e}"))?,
        },
        _ => {
            return Err(format!(
                "{id}: a row has Every or At, not both and not neither"
            ));
        }
    };
    Ok(Declared {
        id: id.clone(),
        title: title.clone(),
        role: role.clone(),
        schedule,
    })
}

/// `07:00` as seconds after midnight.
fn clock(text: &str) -> Result<i64, String> {
    let bad = || format!("`{text}` is not a time HH:MM");
    let (hours, minutes) = text.split_once(':').ok_or_else(bad)?;
    let (hours, minutes): (i64, i64) = (
        hours.parse().map_err(|_| bad())?,
        minutes.parse().map_err(|_| bad())?,
    );
    if !(0..24).contains(&hours) || !(0..60).contains(&minutes) || text.len() != 5 {
        return Err(bad());
    }
    Ok(hours * 3600 + minutes * 60)
}

/// `-08:00` as seconds east of UTC.
fn offset(text: &str) -> Result<i64, String> {
    let bad = || format!("`{text}` is not an offset such as -08:00");
    let sign = match text.chars().next() {
        Some('-') => -1,
        Some('+') => 1,
        _ => return Err(bad()),
    };
    Ok(sign * clock(&text[1..]).map_err(|_| bad())?)
}

/// The deadlines around `now`: the latest at or before it and the next after it.
fn deadlines(at: &[i64], offset: i64, now: i64) -> Option<(i64, i64)> {
    let day = (now + offset).div_euclid(DAY);
    let mut all: Vec<i64> = (day - 2..=day + 2)
        .flat_map(|d| at.iter().map(move |t| d * DAY + t - offset))
        .collect();
    all.sort_unstable();
    let before = all.iter().rposition(|d| *d <= now)?;
    Some((all[before], *all.get(before + 1)?))
}

fn status(item: &Declared, actions: &[i64], now: i64) -> ObligationStatus {
    let last = actions.iter().copied().filter(|at| *at <= now).max();
    let (done, due) = match &item.schedule {
        Schedule::Every(every) => {
            let due = last.and_then(|at| every.after_seconds(at));
            (due.is_some_and(|due| now <= due), due)
        }
        Schedule::Clock { at, offset, window } => clock_status(at, *offset, *window, actions, now),
    };
    ObligationStatus {
        id: item.id.clone(),
        title: item.title.clone(),
        role: item.role.clone(),
        done,
        last_action_at: last.map(time_text),
        due_at: due.map(time_text),
    }
}

/// Done for the latest deadline `d` when an action fell in `[d - window, next - window)`.
fn clock_status(
    at: &[i64],
    offset: i64,
    window: IsoDuration,
    actions: &[i64],
    now: i64,
) -> (bool, Option<i64>) {
    let Some((deadline, next)) = deadlines(at, offset, now) else {
        return (false, None);
    };
    let opens = |d: i64| window.after_seconds(0).map_or(d, |w| d - w);
    let done = actions
        .iter()
        .any(|a| *a <= now && *a >= opens(deadline) && *a < opens(next));
    (done, Some(if done { next } else { deadline }))
}

/// Checks the declared obligations of `declared` against the actions in `actions` (JSON lines
/// of `{"obligation": id, "at": RFC 3339}`) at `now` Unix seconds, for `role` when given.
///
/// # Errors
///
/// A file cannot be read or is not what it must be.
pub fn check(
    declared: &Path,
    actions: Option<&Path>,
    now: i64,
    role: Option<&str>,
) -> Result<ObligationReport, String> {
    let all = read_declared(declared)?;
    let actions = read_actions(actions)?;
    let mut by_id: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for (id, at) in &actions {
        by_id.entry(id).or_default().push(*at);
    }
    let obligations: Vec<_> = all
        .iter()
        .filter(|item| role.is_none_or(|role| item.role == role))
        .map(|item| {
            status(
                item,
                by_id.get(item.id.as_str()).map_or(&[][..], Vec::as_slice),
                now,
            )
        })
        .collect();
    let unknown_actions = actions
        .iter()
        .filter(|(id, _)| !all.iter().any(|o| &o.id == id))
        .map(|(id, _)| id.clone())
        .collect();
    Ok(ObligationReport {
        checked_at: time_text(now),
        obligations,
        unknown_actions,
    })
}

/// Appends an action for the declared obligation `id` at `at` Unix seconds.
///
/// # Errors
///
/// `id` is not declared, or a file cannot be read or written.
pub fn record(declared: &Path, actions: &Path, id: &str, at: i64) -> Result<(), String> {
    if !read_declared(declared)?.iter().any(|o| o.id == id) {
        return Err(format!("`{id}` is not a declared obligation"));
    }
    if let Some(parent) = actions.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let line = serde_json::json!({ "obligation": id, "at": time_text(at) });
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(actions)
        .map_err(|e| format!("{}: {e}", actions.display()))?;
    writeln!(file, "{line}").map_err(|e| format!("{}: {e}", actions.display()))
}

fn read_actions(path: Option<&Path>) -> Result<Vec<(String, i64)>, String> {
    let Some(path) = path else {
        return Ok(Vec::new());
    };
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let action: Action =
                serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
            let at = time_seconds(&action.at)
                .ok_or_else(|| format!("{}: `{}` is not RFC 3339", path.display(), action.at))?;
            Ok((action.obligation, at))
        })
        .collect()
}
