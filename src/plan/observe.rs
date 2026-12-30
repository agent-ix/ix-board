// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the plan cannot know itself: the facts a change has at its code host and tracker, and the
//! head of a repository's main branch. A command that needs one asks here; without an answer the
//! fact is missing and the move that needs it is not made.

use crate::tracker::Completion;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;

use ix_trace_rs::implements;

use super::document::Plan;
use crate::fleet::github::PullRequestReads;
use crate::flow::ObservedChanges;
use crate::flow::evaluate::Observed;
use crate::flow::pack::{FactValue, Pack};
use crate::request_runs::{BudgetScope, CONTROLLER_OBSERVATION_LIMIT, ObservationBudget};

/// A source of facts outside the plan.
pub trait Observations {
    /// Suspend or resume the observation journal, returning its previous state.
    fn set_recording(&self, _enabled: bool) -> bool {
        false
    }
    /// The commit the main branch of `repository` points at now.
    ///
    /// # Errors
    ///
    /// Why it could not be read.
    fn main_head(&self, repository: &str) -> Result<String, String>;

    /// What the sources left for a later run because this one may ask no more, if anything.
    fn deferred(&self) -> Option<String> {
        None
    }

    /// The facts the sources give for the change of `ticket`, by name. A ticket may have several
    /// pull requests: a fact is given only when every one of them gives the same value, so a
    /// ticket with one part merged and another open has no `merged`.
    ///
    /// # Errors
    ///
    /// Why none could be read.
    fn change_facts(&self, ticket: &str) -> Result<BTreeMap<String, FactValue>, String>;

    /// Whether the source snapshot successfully associated a pull request with `ticket`.
    ///
    /// An absent pull request is ordinary before work is sent. A source failure, including an
    /// unreadable tracker association, is returned so callers can report it.
    fn has_observed_pull_request(&self, _ticket: &str) -> Result<bool, String> {
        Ok(true)
    }

    /// Facts for a guarded move, with source failures reported only for facts this guard needs.
    fn guarded_change_facts(
        &self,
        ticket: &str,
        _required: &[String],
    ) -> Result<BTreeMap<String, FactValue>, String> {
        self.change_facts(ticket)
    }

    /// The head commit of every pull request of `ticket`, by pull request.
    ///
    /// # Errors
    ///
    /// Why none could be read, or that the ticket has no pull request.
    fn pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String>;

    /// The heads of the pull requests of `ticket` that are still open: those a merge of the
    /// ticket's work has yet to bring to main. A merged pull request is already on main.
    ///
    /// # Errors
    ///
    /// Why none could be read, or that the ticket has no pull request. A ticket whose pull requests
    /// are all merged has no open head: an empty map.
    fn open_pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String> {
        self.pull_request_heads(ticket)
    }

    /// Whether the pull requests of `ticket` say they close it, and not only refer to it: a
    /// ticket that a pull request names after `Refs` is not closed by the merge.
    ///
    /// # Errors
    ///
    /// Why it could not be read.
    fn closes_ticket(&self, _ticket: &str) -> Result<bool, String> {
        Ok(true)
    }

    /// Closes the ticket of a change in the tracker.
    ///
    /// # Errors
    ///
    /// Why it could not be closed.
    fn close_ticket(&self, _ticket: &str) -> Result<Completion, String> {
        Err("no tracker was given".to_owned())
    }

    /// Reads current provider state for recovery of an unresolved close authorization.
    ///
    /// # Errors
    ///
    /// The ticket is unavailable, cancelled, or its completion state is unknown.
    fn read_close(&self, _ticket: &str) -> Result<bool, String> {
        Err("no current tracker completion state was given".to_owned())
    }

    /// Requests a close with both tracker calls bounded by the authorization deadline.
    ///
    /// # Errors
    ///
    /// The authorization expired or the tracker did not confirm the close.
    fn close_ticket_before(&self, ticket: &str, until_ms: i64) -> Result<Completion, String> {
        close_time_left(until_ms)?;
        self.close_ticket(ticket)
    }

    /// Runs `command`, a program and its arguments, to submit a build, and returns what it
    /// printed: the build's request id.
    ///
    /// # Errors
    ///
    /// Why it could not be run, or that it failed.
    fn submit(&self, _command: &[String]) -> Result<String, String> {
        Err("no builder was given".to_owned())
    }

    /// Reads back a build that was submitted: runs the command a pack declares for it and returns
    /// what it printed.
    ///
    /// # Errors
    ///
    /// Why it could not be read.
    fn read_build(&self, _command: &[String]) -> Result<String, String> {
        Err("no builder was given".to_owned())
    }
}

fn close_time_left(until_ms: i64) -> Result<std::time::Duration, String> {
    let left = until_ms.saturating_sub(crate::work_scope::now_ms());
    u64::try_from(left)
        .ok()
        .filter(|left| *left > 0)
        .map(std::time::Duration::from_millis)
        .ok_or_else(|| "tracker close authorization expired".into())
}

/// The live sources: GitHub, the tracker and the relay, read once per run and only when asked.
pub struct Live {
    journal: Option<crate::factory::ingest::controller::Journal>,
    recording: Cell<bool>,
    program: String,
    repositories: Vec<String>,
    pack: Option<Pack>,
    plan: Plan,
    factory_events: Vec<crate::factory::event::Event>,
    merged_within: i64,
    cached_tracker_only: bool,
    /// Holds every Linear client of this controller run to one observation limit.
    _budget: Option<BudgetScope>,
    linear_source: Option<crate::LinearGraphQlSource>,
    tracker_cache_path: Option<std::path::PathBuf>,
    github: PullRequestReads,
    observed: OnceCell<Result<ObservedChanges, String>>,
    heads: RefCell<BTreeMap<String, Result<String, String>>>,
    /// What closing a ticket and submitting a command gave, so a run that is repeated in this
    /// process (the dry run, then the write, then a retry) does each only once.
    closed: RefCell<BTreeMap<String, Result<Completion, String>>>,
    submitted: RefCell<BTreeMap<Vec<String>, Result<String, String>>>,
}

impl Live {
    /// Sources for the program's `repositories`. `pack` is the pack of changes, when one was
    /// named; without it no change has facts. Pull requests merged within `merged_within`
    /// seconds are read.
    #[must_use]
    pub fn new(
        program: String,
        repositories: Vec<String>,
        pack: Option<Pack>,
        plan: Plan,
        merged_within: i64,
    ) -> Self {
        Self {
            journal: None,
            recording: Cell::new(true),
            program,
            repositories,
            pack,
            plan,
            factory_events: Vec::new(),
            merged_within,
            cached_tracker_only: false,
            _budget: None,
            linear_source: None,
            tracker_cache_path: None,
            github: PullRequestReads::live(crate::fleet::github::GITHUB_SOURCE_BUDGET),
            observed: OnceCell::new(),
            heads: RefCell::new(BTreeMap::new()),
            closed: RefCell::new(BTreeMap::new()),
            submitted: RefCell::new(BTreeMap::new()),
        }
    }

    /// Supplies the factory event prefix for plan-derived facts.
    #[must_use]
    pub(super) fn with_factory_events(mut self, events: Vec<crate::factory::event::Event>) -> Self {
        self.factory_events = events;
        self
    }

    /// Capture only facts this live controller reads, never plan previews or other commands.
    #[implements("FR-076-AC-29", "FR-076-AC-30")]
    pub(crate) fn for_controller(mut self) -> Self {
        self._budget = Some(BudgetScope::enter(ObservationBudget::new(
            CONTROLLER_OBSERVATION_LIMIT,
        )));
        self.journal = crate::factory::ingest::controller::Journal::configured();
        self.cached_tracker_only = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn with_linear_source(mut self, source: crate::LinearGraphQlSource) -> Self {
        self.linear_source = Some(source);
        self
    }

    #[cfg(test)]
    pub(crate) fn with_tracker_cache_path(mut self, path: std::path::PathBuf) -> Self {
        self.tracker_cache_path = Some(path);
        self
    }

    #[cfg(test)]
    pub(crate) fn with_github_reads(mut self, github: PullRequestReads) -> Self {
        self.github = github;
        self
    }

    /// The client that closes tickets and proves they are closed. The observation limit does not
    /// hold it back.
    #[implements("FR-076-AC-30")]
    fn closing(&self) -> Result<crate::LinearGraphQlSource, String> {
        self.linear_source
            .clone()
            .map_or_else(crate::LinearGraphQlSource::from_env, Ok)
            .map(crate::LinearGraphQlSource::for_action)
            .map_err(|error| error.to_string())
    }

    /// `command` with `{program}` replaced by the program the controller runs for.
    fn with_program(&self, command: &[String]) -> Vec<String> {
        command
            .iter()
            .map(|part| part.replace("{program}", &self.program))
            .collect()
    }

    #[implements("FR-076-AC-28")]
    pub(crate) fn observed(&self) -> &Result<ObservedChanges, String> {
        self.observed.get_or_init(|| {
            let pack = self
                .pack
                .as_ref()
                .ok_or_else(|| "no rule pack of changes was named".to_owned())?;
            crate::flow::observe_changes_with_events(
                pack,
                &self.plan,
                &self.factory_events,
                &self.repositories,
                self.merged_within,
                &self.github,
                crate::flow::sources::TrackerObservation {
                    cached_only: self.cached_tracker_only,
                    linear_source: self.linear_source.as_ref(),
                    cache_path: self.tracker_cache_path.as_deref(),
                },
            )
            .map_err(|error| error.message)
        })
    }
}

impl Observations for Live {
    fn deferred(&self) -> Option<String> {
        self.observed.get()?.as_ref().ok()?.deferred.text()
    }

    fn set_recording(&self, enabled: bool) -> bool {
        self.recording.replace(enabled)
    }
    fn main_head(&self, repository: &str) -> Result<String, String> {
        self.heads
            .borrow_mut()
            .entry(repository.to_owned())
            .or_insert_with(|| self.github.main_head(repository))
            .clone()
    }

    fn change_facts(&self, ticket: &str) -> Result<BTreeMap<String, FactValue>, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        let matching = observed
            .subjects
            .iter()
            .filter(|subject| subject.tickets.iter().any(|other| other == ticket))
            .collect::<Vec<_>>();
        if matching.is_empty() {
            return Err(format!("no pull request of {ticket} was read"));
        }
        let parts = matching
            .iter()
            .map(|subject| &subject.facts)
            .collect::<Vec<_>>();
        let mut facts = agree(&parts);
        // The facts about the ticket itself (the ones the pack closes it on, declared false) are
        // what the pull requests that say they close it see: another pull request that also
        // names other tickets sees those tickets' state too, and must not decide this one.
        if let Some(pack) = &self.pack {
            let closing = observed
                .subjects
                .iter()
                .filter(|subject| subject.tickets.iter().any(|other| other == ticket))
                .filter(|subject| {
                    observed
                        .bodies
                        .get(&subject.subject)
                        .is_some_and(|body| crate::flow::observe::closes(body, ticket))
                })
                .map(|subject| &subject.facts)
                .collect::<Vec<_>>();
            if !closing.is_empty() {
                let view = agree(&closing);
                for (name, wanted) in &pack.closes_ticket {
                    if !wanted {
                        match view.get(name) {
                            Some(value) => facts.insert(name.clone(), *value),
                            None => facts.remove(name),
                        };
                    }
                }
            }
        }
        if self.recording.get()
            && let Some(journal) = &self.journal
        {
            journal.observe(&self.program, ticket, observed);
        }
        Ok(facts)
    }

    fn has_observed_pull_request(&self, ticket: &str) -> Result<bool, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        if observed
            .subjects
            .iter()
            .any(|subject| subject.tickets.iter().any(|other| other == ticket))
        {
            return Ok(true);
        }
        observed.completed.as_ref().map_err(Clone::clone)?;
        Ok(false)
    }

    fn guarded_change_facts(
        &self,
        ticket: &str,
        required: &[String],
    ) -> Result<BTreeMap<String, FactValue>, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        let matching = observed
            .subjects
            .iter()
            .filter(|subject| subject.tickets.iter().any(|other| other == ticket))
            .collect::<Vec<_>>();
        let facts = self.change_facts(ticket)?;
        let mut missing = Vec::new();
        for fact in required {
            if facts.contains_key(fact) {
                continue;
            }
            for subject in &matching {
                if let Some(reason) = subject.missing.get(fact) {
                    missing.push(format!("{fact}: {reason}"));
                }
            }
        }
        if !missing.is_empty() {
            return Err(format!(
                "guarded GitHub facts for {ticket} are unavailable: {}",
                missing.join("; ")
            ));
        }
        Ok(facts)
    }

    fn pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        let heads = observed
            .subjects
            .iter()
            .filter(|subject| subject.tickets.iter().any(|other| other == ticket))
            .filter_map(|subject| {
                observed
                    .heads
                    .get(&subject.subject)
                    .map(|head| (subject.subject.clone(), head.clone()))
            })
            .collect::<BTreeMap<_, _>>();
        if heads.is_empty() {
            Err(format!("no pull request of {ticket} was read"))
        } else {
            Ok(heads)
        }
    }

    fn open_pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        let mut heads = self.pull_request_heads(ticket)?;
        heads.retain(|subject, _| !observed.merged.contains(subject));
        Ok(heads)
    }

    fn closes_ticket(&self, ticket: &str) -> Result<bool, String> {
        let observed = self.observed().as_ref().map_err(Clone::clone)?;
        let pull_requests = observed
            .subjects
            .iter()
            .filter(|subject| subject.tickets.iter().any(|other| other == ticket))
            .filter_map(|subject| observed.bodies.get(&subject.subject))
            .collect::<Vec<_>>();
        if pull_requests.is_empty() {
            return Err(format!("no pull request of {ticket} was read"));
        }
        Ok(pull_requests
            .iter()
            .any(|body| crate::flow::observe::closes(body, ticket)))
    }

    fn close_ticket(&self, ticket: &str) -> Result<Completion, String> {
        self.closed
            .borrow_mut()
            .entry(ticket.to_owned())
            .or_insert_with(|| {
                let (result, completed_at) =
                    crate::tracker::LinearTracker(self.closing()?).complete_with_date(ticket)?;
                if let Some(journal) = &self.journal {
                    journal.closed(&self.program, ticket, completed_at.as_deref());
                }
                Ok(result)
            })
            .clone()
    }

    fn read_close(&self, ticket: &str) -> Result<bool, String> {
        crate::tracker::LinearTracker(self.closing()?).read_completion(ticket)
    }

    fn close_ticket_before(&self, ticket: &str, until_ms: i64) -> Result<Completion, String> {
        let source = self.closing()?;
        let deadline =
            crate::read_bound::Deadline::start(&crate::SystemClock, close_time_left(until_ms)?);
        let tracker =
            crate::tracker::LinearTracker(crate::tracker::BoundedLinear(source, &deadline));
        let (result, completed_at) = tracker.complete_with_date(ticket)?;
        if let Some(journal) = &self.journal {
            journal.closed(&self.program, ticket, completed_at.as_deref());
        }
        Ok(result)
    }

    /// Not memoised: a build that was queued a minute ago may have failed since.
    fn read_build(&self, command: &[String]) -> Result<String, String> {
        run_command(command)
    }

    fn submit(&self, command: &[String]) -> Result<String, String> {
        self.submitted
            .borrow_mut()
            .entry(command.to_vec())
            .or_insert_with(|| run_command(&self.with_program(command)))
            .clone()
    }
}

/// Runs `command`, a program and its arguments, without a shell, and returns what it printed.
pub(crate) fn run_command(command: &[String]) -> Result<String, String> {
    let (program, arguments) = command
        .split_first()
        .ok_or_else(|| "the pack declares an empty command".to_owned())?;
    let output = std::process::Command::new(program)
        .args(arguments)
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
/// The facts of one ticket from the facts of each of its pull requests: a fact is the ticket's
/// when every pull request gives the same value, and is left out when they differ.
pub(super) fn agree(parts: &[&BTreeMap<String, Observed>]) -> BTreeMap<String, FactValue> {
    let Some((first, rest)) = parts.split_first() else {
        return BTreeMap::new();
    };
    first
        .iter()
        .filter(|(name, fact)| {
            rest.iter()
                .all(|other| other.get(*name).is_some_and(|o| o.value == fact.value))
        })
        .map(|(name, fact)| (name.clone(), fact.value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Live, Observations, run_command};
    use crate::plan::document::Plan;
    use ix_trace_rs::trace;

    fn command(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn a_command_gives_what_it_printed_and_a_failure_gives_its_reason() {
        assert_eq!(run_command(&command(&["echo", "r-12"])).unwrap(), "r-12");
        let failed = run_command(&command(&["sh", "-c", "echo no queue >&2; exit 3"]));
        assert!(failed.unwrap_err().contains("no queue"));
        let missing = run_command(&command(&["no-such-program-ix-board"]));
        assert!(missing.unwrap_err().contains("no-such-program-ix-board"));
        assert!(run_command(&[]).is_err());
    }

    #[test]
    #[trace("FR-076-AC-18")]
    fn the_program_the_controller_runs_for_replaces_its_placeholder_in_a_submitted_command() {
        let live = Live::new("FPC".to_owned(), Vec::new(), None, Plan::default(), 0);
        let printed = live.submit(&command(&["echo", "{program}"])).unwrap();
        assert_eq!(printed, "FPC");
    }

    fn subject(id: &str, tickets: &[&str], closed: bool) -> crate::flow::evaluate::Subject {
        use crate::flow::evaluate::Observed;
        use crate::flow::pack::FactValue;
        let mut facts = std::collections::BTreeMap::new();
        for (name, value) in [("checked", true), ("closed", closed)] {
            facts.insert(
                name.to_owned(),
                Observed {
                    value: FactValue::Boolean(value),
                    source: "test".to_owned(),
                    read_at: "2026-12-24T00:00:00Z".to_owned(),
                    detail: None,
                },
            );
        }
        crate::flow::evaluate::Subject {
            subject: id.to_owned(),
            tickets: tickets.iter().map(|t| (*t).to_owned()).collect(),
            facts,
            ..Default::default()
        }
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn the_ticket_state_is_what_the_pull_request_that_closes_the_ticket_sees() {
        // #276 closes SWM-1061 and sees it closed; #278 only names it, with SWM-1024, which is
        // still open, so it sees `closed` false. The other pull request does not decide.
        let pack =
            crate::flow::pack::Pack::load(std::path::Path::new("tests/fixtures/plan-packs/change"))
                .unwrap();
        let live = Live::new("FPC".to_owned(), Vec::new(), Some(pack), Plan::default(), 0);
        let observed = crate::flow::ObservedChanges {
            deferred: Default::default(),
            completed: Ok(Default::default()),
            subjects: vec![
                subject("o/r#276", &["SWM-1061"], true),
                subject("o/r#278", &["SWM-1024", "SWM-1061"], false),
            ],
            heads: Default::default(),
            bodies: [
                ("o/r#276".to_owned(), "Closes SWM-1061".to_owned()),
                ("o/r#278".to_owned(), "Refs SWM-1024, SWM-1061".to_owned()),
            ]
            .into(),
            merged: Default::default(),
        };
        live.observed.set(Ok(observed)).ok().unwrap();
        let facts = live.change_facts("SWM-1061").unwrap();
        assert_eq!(
            facts.get("closed"),
            Some(&crate::flow::pack::FactValue::Boolean(true))
        );
        // The facts that are not about the ticket still need every pull request to agree.
        assert_eq!(
            facts.get("checked"),
            Some(&crate::flow::pack::FactValue::Boolean(true))
        );
    }

    fn live_with(
        pack: Option<crate::flow::pack::Pack>,
        subjects: Vec<crate::flow::evaluate::Subject>,
        bodies: &[(&str, &str)],
    ) -> Live {
        let live = Live::new("FPC".to_owned(), Vec::new(), pack, Plan::default(), 0);
        let observed = crate::flow::ObservedChanges {
            deferred: Default::default(),
            completed: Ok(Default::default()),
            subjects,
            heads: Default::default(),
            bodies: bodies
                .iter()
                .map(|(id, body)| ((*id).to_owned(), (*body).to_owned()))
                .collect(),
            merged: Default::default(),
        };
        live.observed.set(Ok(observed)).ok().unwrap();
        live
    }

    #[test]
    #[trace("FR-076-AC-28")]
    fn guarded_reads_for_multiple_items_share_one_observation_snapshot() {
        let live = live_with(
            Some(change_pack()),
            vec![
                subject("o/r#1", &["EX-1"], true),
                subject("o/r#2", &["EX-2"], true),
            ],
            &[("o/r#1", "Closes EX-1"), ("o/r#2", "Closes EX-2")],
        );
        let observed = live.observed.get().unwrap().as_ref().unwrap();
        assert_eq!(observed.subjects.len(), 2);

        assert_eq!(
            live.change_facts("EX-1").unwrap().get("closed"),
            Some(&crate::flow::pack::FactValue::Boolean(true))
        );
        assert_eq!(
            live.change_facts("EX-2").unwrap().get("closed"),
            Some(&crate::flow::pack::FactValue::Boolean(true))
        );
        assert!(live.closes_ticket("EX-1").unwrap());
        assert!(live.closes_ticket("EX-2").unwrap());
        assert_eq!(
            live.observed
                .get()
                .unwrap()
                .as_ref()
                .unwrap()
                .subjects
                .len(),
            2
        );
    }

    #[trace("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-11")]
    #[test]
    fn live_controller_uses_each_tickets_own_date_when_a_pull_closes_several() {
        use crate::factory::ingest::{Adapter, ControllerRecords, controller::Journal};
        use crate::factory::model::{ProgramId, Subject, Ticket, Timestamp};
        use crate::flow::pack::FactValue;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("observations.jsonl");
        let tickets = ["EX-1", "EX-2", "EX-3"];
        let mut pull = subject("o/r#41", &tickets, true);
        // The pack sees the latest completion of non-cancelled tickets on this PR.
        pull.observe("closed_at", FactValue::Time(Some(99)), "tracker", 100);
        let mut live = live_with(None, vec![pull], &[]);
        live.journal = Some(Journal::for_test(path.clone()));
        let changes = live.observed.get_mut().unwrap().as_mut().unwrap();
        // Cancelled EX-3 is absent from the tracker's completed tickets.
        changes.completed = Ok([
            ("EX-1".into(), Some("1970-01-01T00:00:00.123Z".into())),
            ("EX-2".into(), Some("1970-01-01T00:01:39Z".into())),
        ]
        .into());
        for ticket in tickets {
            let facts = live.change_facts(ticket).unwrap();
            assert_eq!(facts["closed_at"], FactValue::Time(Some(99)));
        }
        let records = ControllerRecords::new(Some(path), ProgramId::new("FPC").unwrap());
        let facts = records.read(None).unwrap().facts;
        assert_eq!(facts.len(), 2);
        for (event, (ticket, ms)) in facts.iter().zip([("EX-1", 123), ("EX-2", 99_000)]) {
            assert_eq!(event.subject, Subject::Change(Ticket::new(ticket).unwrap()));
            assert_eq!(event.event_time, Some(Timestamp::from_millis(ms).unwrap()));
        }
    }

    fn change_pack() -> crate::flow::pack::Pack {
        crate::flow::pack::Pack::load(std::path::Path::new("tests/fixtures/plan-packs/change"))
            .unwrap()
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn closing_pull_requests_that_disagree_leave_the_ticket_state_out_and_without_one_all_must_agree()
     {
        use crate::flow::pack::FactValue;
        // Two pull requests say they close the ticket and see it differently: no value.
        let live = live_with(
            Some(change_pack()),
            vec![
                subject("o/r#1", &["EX-1"], true),
                subject("o/r#2", &["EX-1", "EX-2"], false),
            ],
            &[("o/r#1", "Closes EX-1"), ("o/r#2", "Closes EX-1, EX-2")],
        );
        let facts = live.change_facts("EX-1").unwrap();
        assert_eq!(facts.get("closed"), None);
        // No pull request says it closes the ticket: every pull request must agree, as before.
        let live = live_with(
            Some(change_pack()),
            vec![
                subject("o/r#1", &["EX-1"], true),
                subject("o/r#2", &["EX-1", "EX-2"], false),
            ],
            &[("o/r#1", "Refs EX-1"), ("o/r#2", "Refs EX-1, EX-2")],
        );
        assert_eq!(live.change_facts("EX-1").unwrap().get("closed"), None);
        let live = live_with(
            Some(change_pack()),
            vec![
                subject("o/r#1", &["EX-1"], false),
                subject("o/r#2", &["EX-1"], false),
            ],
            &[("o/r#1", "Refs EX-1"), ("o/r#2", "Refs EX-1")],
        );
        assert_eq!(
            live.change_facts("EX-1").unwrap().get("closed"),
            Some(&FactValue::Boolean(false))
        );
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn a_close_the_dry_run_made_is_still_a_close_when_the_write_asks_again() {
        use crate::tracker::Completion;
        // The dry run and the write share one Live: the first answer is kept, so the written
        // history says the controller closed the ticket, not that it found it closed.
        let live = live_with(None, Vec::new(), &[]);
        live.closed
            .borrow_mut()
            .insert("EX-1".to_owned(), Ok(Completion::Now));
        assert_eq!(live.close_ticket("EX-1"), Ok(Completion::Now));
        assert_eq!(live.close_ticket("EX-1"), Ok(Completion::Now));
    }
}
