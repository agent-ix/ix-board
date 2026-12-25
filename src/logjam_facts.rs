// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The structured facts `logjam` reads for the wait causes the Linear snapshot cannot give: the
//! plan's holds on the owner, the build queue and the state of a repository's main branch.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::fleet::contract::ixbuild;
use crate::fleet::github::PullRequestReads;
use crate::plan::document::{Plan, Wait};

/// What a plan hold's `on` says when the owner is the party awaited.
pub const OWNER: &str = "owner";

/// The facts of the wait causes beyond dependency, review and the API limit. A map is keyed by
/// upper-case ticket identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaitFacts {
    /// Tickets whose plan hold is on the owner, with the hold's reason.
    pub owner_holds: BTreeMap<String, String>,
    /// Tickets with a queued or admitted ix-build request, with the request ids; the reason when
    /// the status was not read.
    pub build_queue: Result<BTreeMap<String, Vec<String>>, String>,
    /// Tickets whose repository's main branch checks fail, with those repositories; the reason
    /// when they were not read.
    pub failing_main: Result<BTreeMap<String, Vec<String>>, String>,
}

impl Default for WaitFacts {
    fn default() -> Self {
        let unread = || Err("no source was read".to_owned());
        Self {
            owner_holds: BTreeMap::new(),
            build_queue: unread(),
            failing_main: unread(),
        }
    }
}

fn holds_on_owner(wait: &Wait) -> bool {
    wait.on
        .as_deref()
        .is_some_and(|on| on.eq_ignore_ascii_case(OWNER))
}

/// The tickets of the plan that wait on the owner: their own hold, or the hold of a batch that
/// has not ended and holds them, whose `--on` is exactly `owner`.
#[must_use]
#[implements("FR-085-AC-9")]
pub fn owner_holds(plan: &Plan) -> BTreeMap<String, String> {
    let mut held = BTreeMap::new();
    for change in &plan.changes {
        let batch_wait = plan
            .batches
            .iter()
            .filter(|batch| !batch.status.ended && batch.members.contains(&change.ticket))
            .find_map(|batch| batch.status.wait.as_ref());
        if let Some(wait) = change.status.wait.as_ref().or(batch_wait)
            && holds_on_owner(wait)
        {
            held.insert(change.ticket.to_ascii_uppercase(), wait.reason.clone());
        }
    }
    held
}

/// The queued or admitted requests of `ix-build status` per ticket.
///
/// # Errors
///
/// The status does not decode.
#[implements("FR-085-AC-7")]
pub fn queued_builds(status: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let status = ixbuild::status(status).map_err(|error| error.to_string())?;
    let mut queued: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in &status.rows {
        let trace = &row.request.trace;
        let waiting = matches!(trace.lifecycle_state.as_str(), "queued" | "admitted")
            && trace.finished_at_ms.is_none();
        let ticket = row.ticket.as_deref().filter(|ticket| *ticket != "-");
        if let (true, Some(ticket)) = (waiting, ticket) {
            queued
                .entry(ticket.to_ascii_uppercase())
                .or_default()
                .push(row.request.request_id.clone());
        }
    }
    Ok(queued)
}

/// Whether a check rollup state names a main that is failing.
fn failing(state: &str) -> bool {
    matches!(state, "FAILURE" | "ERROR")
}

/// The tickets of `plan` among `flagged` whose repositories have a failing main, from
/// `states`, the rollup state of each repository read.
#[must_use]
#[implements("FR-085-AC-8")]
pub fn failing_main(
    plan: &Plan,
    flagged: &BTreeSet<String>,
    states: &BTreeMap<String, String>,
) -> BTreeMap<String, Vec<String>> {
    let mut found = BTreeMap::new();
    for change in &plan.changes {
        let key = change.ticket.to_ascii_uppercase();
        if !flagged.contains(&key) {
            continue;
        }
        let repos: Vec<String> = change
            .repositories()
            .into_iter()
            .filter(|repo| states.get(*repo).is_some_and(|state| failing(state)))
            .map(str::to_owned)
            .collect();
        if !repos.is_empty() {
            found.insert(key, repos);
        }
    }
    found
}

/// [`read`] with GitHub as this process's credentials give it.
#[must_use]
pub fn read_live(plan: &Plan, flagged: &BTreeSet<String>) -> WaitFacts {
    read(plan, flagged, &crate::flow::sources::github())
}

/// Reads the facts for the `flagged` tickets: `ix-build status` once, and the checks of each
/// repository of their changes once, through `github`.
#[must_use]
pub fn read(plan: &Plan, flagged: &BTreeSet<String>, github: &PullRequestReads) -> WaitFacts {
    let build_queue =
        crate::plan::observe::run_command(&["ix-build".to_owned(), "status".to_owned()])
            .and_then(|text| queued_builds(&text));
    let repositories: BTreeSet<&str> = plan
        .changes
        .iter()
        .filter(|change| flagged.contains(&change.ticket.to_ascii_uppercase()))
        .flat_map(crate::plan::document::Change::repositories)
        .collect();
    let mut states = BTreeMap::new();
    let mut first_error = None;
    for repository in repositories {
        match github.main_check_state(repository) {
            Ok(state) => {
                states.insert(repository.to_owned(), state);
            }
            Err(error) => {
                first_error.get_or_insert(format!("{repository}: {error}"));
            }
        }
    }
    let failing_main = match first_error {
        Some(error) => Err(error),
        None => Ok(failing_main(plan, flagged, &states)),
    };
    WaitFacts {
        owner_holds: owner_holds(plan),
        build_queue,
        failing_main,
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::plan::document::{Batch, Change, Status};

    fn status(state: &str, wait: Option<Wait>) -> Status {
        Status {
            lifecycle: "L".to_owned(),
            state: state.to_owned(),
            since_ms: 0,
            lane: None,
            wait,
            ended: false,
        }
    }

    fn change(ticket: &str, wait: Option<Wait>) -> Change {
        Change {
            ticket: ticket.to_owned(),
            repository: "o/main-repo".to_owned(),
            radius: None,
            status: status("Making", wait),
        }
    }

    fn hold(on: Option<&str>) -> Wait {
        Wait {
            reason: "a decision".to_owned(),
            on: on.map(str::to_owned),
            since_ms: 0,
            by: "lead".to_owned(),
            resumes_to: "Making".to_owned(),
        }
    }

    #[test]
    #[trace("FR-085-AC-9")]
    fn only_a_hold_on_exactly_owner_counts_and_a_batch_hold_reaches_its_members() {
        let batch = Batch {
            name: "B".to_owned(),
            repository: "o/main-repo".to_owned(),
            other_repositories: Vec::new(),
            members: vec!["T-3".to_owned()],
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            status: status("Held", Some(hold(Some("Owner")))),
        };
        let plan = Plan {
            changes: vec![
                change("T-1", Some(hold(Some("owner")))),
                change("T-2", Some(hold(Some("an owner of the repo")))),
                change("T-3", None),
                change("T-4", Some(hold(None))),
            ],
            batches: vec![batch],
            ..Plan::default()
        };
        let held = owner_holds(&plan);
        assert_eq!(held.keys().collect::<Vec<_>>(), ["T-1", "T-3"]);
        assert_eq!(held["T-1"], "a decision");
    }

    fn request(id: &str, ticket: &str, state: &str, finished: Option<i64>) -> String {
        let finished = finished.map_or("null".to_owned(), |at| at.to_string());
        format!(
            r#"{{"request_id":"{id}","owner":"peter@terra:lane","ticket":"{ticket}","class":"point","priority":0,"state":"{state}","lifecycle_state":"{state}","finished_at_ms":{finished}}}"#
        )
    }

    #[test]
    #[trace("FR-085-AC-7")]
    fn queued_and_admitted_requests_are_read_per_ticket_and_finished_ones_are_not() {
        let rows = [
            request("a", "swm-1", "queued", None),
            request("b", "SWM-1", "admitted", None),
            request("c", "SWM-2", "running", None),
            request("d", "SWM-3", "queued", Some(5)),
            request("e", "-", "queued", None),
        ]
        .join(",");
        let found = queued_builds(&format!(r#"{{"requests":[{rows}]}}"#)).unwrap();
        assert_eq!(found.keys().collect::<Vec<_>>(), ["SWM-1"]);
        assert_eq!(found["SWM-1"], ["a", "b"]);
        assert!(queued_builds("not json").is_err());
    }

    #[test]
    #[trace("FR-085-AC-8")]
    fn only_a_failing_or_erroring_rollup_of_a_repository_of_a_flagged_change_counts() {
        let mut other = change("T-2", None);
        other.repository = "o/other".to_owned();
        let plan = Plan {
            changes: vec![change("T-1", None), other, change("T-3", None)],
            ..Plan::default()
        };
        let states = BTreeMap::from([
            ("o/main-repo".to_owned(), "FAILURE".to_owned()),
            ("o/other".to_owned(), "PENDING".to_owned()),
        ]);
        let flagged = BTreeSet::from(["T-1".to_owned(), "T-2".to_owned()]);
        let found = failing_main(&plan, &flagged, &states);
        assert_eq!(found.keys().collect::<Vec<_>>(), ["T-1"]);
        assert_eq!(found["T-1"], ["o/main-repo"]);
        let states = BTreeMap::from([("o/other".to_owned(), "ERROR".to_owned())]);
        assert_eq!(failing_main(&plan, &flagged, &states).len(), 1);
    }
}
