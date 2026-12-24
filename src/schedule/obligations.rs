// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A role's declared obligations and whether each is done. The declaration names every
//! obligation and how often it recurs; this module holds none of them. An action is a recorded
//! line saying an obligation was acted on at a time.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::duration::IsoDuration;
use crate::flow::pack::{time_seconds, time_text};

const FORMAT: &str = "coordinator-obligations/1";

/// One declared obligation.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Declared {
    id: String,
    title: String,
    /// ISO 8601 duration: the obligation recurs at least this often.
    every: String,
}

/// The declaration file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    format: String,
    role: String,
    obligations: Vec<Declared>,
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
    /// Done: the newest action is within `every` of the time of the check.
    pub done: bool,
    /// The newest action at or before the time of the check.
    pub last_action_at: Option<String>,
    /// When it falls due: the newest action plus `every`.
    pub due_at: Option<String>,
}

/// The report of a check.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ObligationReport {
    /// The declared role.
    pub role: String,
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
        self.unknown_actions.is_empty() && self.obligations.iter().all(|o| o.done)
    }
}

/// Checks the declared obligations of `declared` against the actions in `actions` (JSON lines
/// of `{"obligation": id, "at": RFC 3339}`) at `now` Unix seconds.
///
/// # Errors
///
/// A file cannot be read or is not what it must be.
pub fn check(declared: &Path, actions: Option<&Path>, now: i64) -> Result<ObligationReport, String> {
    let text = fs::read_to_string(declared).map_err(|e| format!("{}: {e}", declared.display()))?;
    let declaration: Declaration =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", declared.display()))?;
    if declaration.format != FORMAT {
        return Err(format!("{}: format must be {FORMAT}", declared.display()));
    }
    let actions = read_actions(actions)?;
    let mut newest: BTreeMap<&str, i64> = BTreeMap::new();
    for (id, at) in &actions {
        if *at <= now {
            let entry = newest.entry(id).or_insert(*at);
            *entry = (*entry).max(*at);
        }
    }
    let mut obligations = Vec::new();
    for item in &declaration.obligations {
        let every = IsoDuration::parse(&item.every, true)
            .map_err(|e| format!("obligation {}: {e}", item.id))?;
        let last = newest.get(item.id.as_str()).copied();
        let due = last.and_then(|at| every.after_seconds(at));
        obligations.push(ObligationStatus {
            id: item.id.clone(),
            title: item.title.clone(),
            done: due.is_some_and(|due| now <= due),
            last_action_at: last.map(time_text),
            due_at: due.map(time_text),
        });
    }
    let unknown_actions = actions
        .iter()
        .filter(|(id, _)| !declaration.obligations.iter().any(|o| &o.id == id))
        .map(|(id, _)| id.clone())
        .collect();
    Ok(ObligationReport {
        role: declaration.role,
        checked_at: time_text(now),
        obligations,
        unknown_actions,
    })
}

fn read_actions(path: Option<&Path>) -> Result<Vec<(String, i64)>, String> {
    let Some(path) = path else {
        return Ok(Vec::new());
    };
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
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
