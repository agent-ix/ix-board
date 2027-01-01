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
    /// Source item to release and its recorded gate, by affected ticket.
    pub recorded_gates: BTreeMap<String, (String, Wait)>,
    /// Tickets with a queued or admitted ix-build request, with the request ids; the reason when
    /// the status was not read.
    pub build_queue: Result<BTreeMap<String, Vec<String>>, String>,
    /// Tickets whose repository's main branch checks fail, with those repositories; the reason
    /// when they were not read.
    pub failing_main: Result<BTreeMap<String, Vec<String>>, String>,
    /// Tickets with a repository whose checks could not be read, with why: only they lose the
    /// failing-main cause.
    pub main_unread: BTreeMap<String, String>,
}

impl Default for WaitFacts {
    fn default() -> Self {
        let unread = || Err("no source was read".to_owned());
        Self {
            owner_holds: BTreeMap::new(),
            recorded_gates: BTreeMap::new(),
            build_queue: unread(),
            failing_main: unread(),
            main_unread: BTreeMap::new(),
        }
    }
}

fn holds_on_owner(wait: &Wait) -> bool {
    wait.target()
        .is_some_and(|on| on.eq_ignore_ascii_case(OWNER))
}

/// Recorded gates inherited by a ticket through the dispatch rule, including the
/// reason and the person or system responsible for clearing the hold.
#[must_use]
pub fn recorded_gates(plan: &Plan) -> BTreeMap<String, (String, Wait)> {
    let mut gates = BTreeMap::new();
    for change in &plan.changes {
        let ticket = &change.ticket;
        if let Some((source, wait)) =
            crate::factory::view::why_not_moving::recorded_waits(plan, ticket)
                .into_iter()
                .find(|(_, wait)| wait.kind.is_some())
        {
            gates.insert(
                ticket.to_ascii_uppercase(),
                (source.to_owned(), wait.clone()),
            );
        }
    }
    gates
}

/// The tickets of the plan that wait on the owner: their own hold, or the hold of a batch that
/// has not ended and holds them, whose `--on` is exactly `owner`.
#[must_use]
#[implements("FR-085-AC-9")]
pub fn owner_holds(plan: &Plan) -> BTreeMap<String, String> {
    let mut held = BTreeMap::new();
    for change in &plan.changes {
        if let Some((_, wait)) =
            crate::factory::view::why_not_moving::recorded_waits(plan, &change.ticket)
                .into_iter()
                .find(|(_, wait)| holds_on_owner(wait))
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

/// The reason `failing_main` gives when GitHub reads are off.
pub const GITHUB_OFF: &str = "not read: GitHub reads off";

/// [`read`] with GitHub as this process's credentials give it, or not at all when
/// `github_off`, and `ix-build status` from this host.
#[must_use]
pub fn read_live(plan: &Plan, flagged: &BTreeSet<String>, github_off: bool) -> WaitFacts {
    let github = (!github_off).then(crate::flow::sources::github);
    read(plan, flagged, github.as_ref(), || {
        crate::plan::observe::run_command(&["ix-build".to_owned(), "status".to_owned()])
    })
}

/// Reads the facts for the `flagged` tickets: the build status once, from `status`, and the
/// checks of each repository of their changes once, through `github`. With no `github` the
/// checks of main are not read and `failing_main` says so.
#[must_use]
#[implements("FR-085-AC-7", "FR-085-AC-8")]
pub fn read(
    plan: &Plan,
    flagged: &BTreeSet<String>,
    github: Option<&PullRequestReads>,
    status: impl FnOnce() -> Result<String, String>,
) -> WaitFacts {
    let build_queue = status().and_then(|text| queued_builds(&text));
    let Some(github) = github else {
        return WaitFacts {
            owner_holds: owner_holds(plan),
            recorded_gates: recorded_gates(plan),
            build_queue,
            failing_main: Err(GITHUB_OFF.to_owned()),
            main_unread: BTreeMap::new(),
        };
    };
    let in_flagged = |change: &&crate::plan::document::Change| {
        flagged.contains(&change.ticket.to_ascii_uppercase())
    };
    let repositories: BTreeSet<&str> = plan
        .changes
        .iter()
        .filter(in_flagged)
        .flat_map(crate::plan::document::Change::repositories)
        .collect();
    let mut states = BTreeMap::new();
    let mut unread = BTreeMap::new();
    for repository in repositories {
        match github.main_check_state(repository) {
            Ok(state) => {
                states.insert(repository.to_owned(), state);
            }
            Err(error) => {
                unread.insert(repository, error);
            }
        }
    }
    let main_unread = plan
        .changes
        .iter()
        .filter(in_flagged)
        .filter_map(|change| {
            let repository = change
                .repositories()
                .into_iter()
                .find(|repository| unread.contains_key(repository))?;
            Some((
                change.ticket.to_ascii_uppercase(),
                format!("{repository}: {}", unread[repository]),
            ))
        })
        .collect();
    WaitFacts {
        owner_holds: owner_holds(plan),
        recorded_gates: recorded_gates(plan),
        build_queue,
        failing_main: Ok(failing_main(plan, flagged, &states)),
        main_unread,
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
            kind: None,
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
            waits_on: Vec::new(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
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

    #[test]
    #[trace("FR-085-AC-9")]
    fn a_batch_hold_on_the_owner_shows_through_the_changes_own_hold_on_something_else() {
        let batch = Batch {
            name: "B".to_owned(),
            repository: "o/main-repo".to_owned(),
            other_repositories: Vec::new(),
            members: vec!["T-1".to_owned(), "T-2".to_owned()],
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            waits_on: Vec::new(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
            status: status("Held", Some(hold(Some("owner")))),
        };
        let plan = Plan {
            changes: vec![
                change("T-1", Some(hold(Some("T-9")))),
                change("T-2", Some(hold(Some("owner")))),
            ],
            batches: vec![batch],
            ..Plan::default()
        };
        assert_eq!(
            owner_holds(&plan).keys().collect::<Vec<_>>(),
            ["T-1", "T-2"]
        );
    }

    fn github(address: std::net::SocketAddr) -> PullRequestReads {
        PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            std::time::Duration::from_secs(5),
        )
    }

    fn rollup(state: &str) -> String {
        serde_json::json!({"data": {"repository": {"defaultBranchRef": {"target": {
            "statusCheckRollup": {"state": state}
        }}}}})
        .to_string()
    }

    #[test]
    #[trace("FR-085-AC-8")]
    fn a_repository_that_cannot_be_read_drops_failing_main_for_its_tickets_only() {
        let mut other = change("T-2", None);
        other.repository = "o/other".to_owned();
        let plan = Plan {
            changes: vec![change("T-1", None), other],
            ..Plan::default()
        };
        let flagged = BTreeSet::from(["T-1".to_owned(), "T-2".to_owned()]);
        // Repositories are read in name order: o/main-repo, then o/other.
        let (address, server) = crate::fleet::github::fixture::serve(vec![
            rollup("FAILURE"),
            serde_json::json!({"errors": [{"message": "boom"}]}).to_string(),
        ]);
        let mut asked = 0;
        let facts = read(&plan, &flagged, Some(&github(address)), || {
            asked += 1;
            Ok(format!(
                r#"{{"requests":[{}]}}"#,
                request("a", "T-1", "queued", None)
            ))
        });
        assert_eq!(asked, 1);
        assert_eq!(server.join().unwrap().len(), 2);
        assert_eq!(facts.failing_main.as_ref().unwrap()["T-1"], ["o/main-repo"]);
        assert_eq!(facts.main_unread.keys().collect::<Vec<_>>(), ["T-2"]);
        assert!(facts.main_unread["T-2"].starts_with("o/other: "));
        assert_eq!(facts.build_queue.as_ref().unwrap()["T-1"], ["a"]);
    }

    #[test]
    #[trace("FR-085-AC-7")]
    fn an_unreadable_build_status_is_kept_as_the_reason() {
        let plan = Plan::default();
        let (address, _server) = crate::fleet::github::fixture::serve(Vec::new());
        let facts = read(&plan, &BTreeSet::new(), Some(&github(address)), || {
            Err("ix-build: not found".to_owned())
        });
        assert_eq!(facts.build_queue, Err("ix-build: not found".to_owned()));
        assert_eq!(facts.failing_main, Ok(BTreeMap::new()));
    }

    #[test]
    #[trace("FR-085-AC-12")]
    fn with_github_off_no_request_is_made_and_failing_main_says_so() {
        let plan = Plan {
            changes: vec![change("T-1", None)],
            ..Plan::default()
        };
        let flagged = BTreeSet::from(["T-1".to_owned()]);
        let facts = read(
            &plan,
            &flagged,
            None,
            || Ok(r#"{"requests":[]}"#.to_owned()),
        );
        assert_eq!(
            facts.failing_main,
            Err("not read: GitHub reads off".to_owned())
        );
        assert!(facts.build_queue.is_ok());
    }
}
