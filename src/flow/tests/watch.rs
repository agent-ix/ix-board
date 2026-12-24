// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow watch` (FR-074) on a source whose answers the test changes between passes.

use std::sync::mpsc::channel;

use super::*;
use crate::flow::FlowError;
use crate::flow::log::last_readings;
use crate::flow::watch::{Appended, Source, Watch, repeat, stop_signals, turns_ended};

/// The answers of the sources, shared between a test and its [`Watch`].
#[derive(Clone, Default)]
struct Fake(std::rc::Rc<RefCell<Answers>>);

#[derive(Default)]
struct Answers {
    prs: Vec<ChangePullRequest>,
    turns: BTreeMap<String, i64>,
    relay_down: bool,
    linear_down: bool,
    /// The repository cannot be listed.
    repository_down: bool,
    /// The numbers of the pull requests of each full read.
    reads: Vec<Vec<u64>>,
}

impl Source for Fake {
    fn list(
        &mut self,
        _: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Result<Vec<(i64, ChangePullRequest)>, FlowError> {
        let answers = self.0.borrow();
        if answers.repository_down {
            unavailable.push(Unavailable {
                source: "GitHub pull requests of example-org/example-repo".into(),
                reason: "github down".into(),
            });
            return Ok(Vec::new());
        }
        Ok(answers.prs.iter().map(|pr| (DAY, pr.clone())).collect())
    }

    fn turns_ended(&mut self) -> Result<BTreeMap<String, i64>, String> {
        let answers = self.0.borrow();
        if answers.relay_down {
            return Err("relay down".into());
        }
        Ok(answers.turns.clone())
    }

    fn read(
        &mut self,
        listed: Vec<(i64, ChangePullRequest)>,
        checked_at: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Evidence {
        let mut answers = self.0.borrow_mut();
        answers
            .reads
            .push(listed.iter().map(|(_, pr)| pr.number).collect());
        let mut read = evidence(pull_request(1), vec![ticket("PROG-1", &[])]);
        read.checked_at = checked_at;
        read.pull_requests = listed
            .into_iter()
            .map(|(at, pr)| PullRequestRead {
                at,
                pr,
                last_push: source(DAY + 60),
            })
            .collect();
        if answers.linear_down {
            read.snapshot = Err("linear down".into());
            unavailable.extend(sources::unread(&read));
        }
        read
    }
}

/// States over a merge and the ticket, without rules, so no `fsl` run is needed.
fn quiet() -> (Pack, Evaluator) {
    let mut pack = pull_request_states();
    pack.rules.clear();
    pack.states.insert(
        0,
        StatePattern {
            state: "Sent".into(),
            when: BTreeMap::from([("merged".to_owned(), json!(true))]),
            entered_from: vec!["merged_at".into()],
        },
    );
    let evaluator = Evaluator {
        path: "/nonexistent/fsl".into(),
        version: String::new(),
    };
    (pack, evaluator)
}

/// Two open pull requests, last changed at [`DAY`], and an empty log.
struct Setup {
    pack: Pack,
    evaluator: Evaluator,
    source: Fake,
    dir: tempfile::TempDir,
}

impl Setup {
    fn new((pack, evaluator): (Pack, Evaluator)) -> Self {
        let source = Fake::default();
        let mut other = pull_request(43);
        other.head_ref = "dev/other".into();
        source.0.borrow_mut().prs = vec![pull_request(42), other];
        Self {
            pack,
            evaluator,
            source,
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn log(&self) -> PathBuf {
        self.dir.path().join("log.jsonl")
    }

    fn lines(&self) -> Vec<Value> {
        std::fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn watch<'a>(&'a self, log: &'a Path) -> Watch<'a, Fake> {
        Watch::new(self.source.clone(), &self.pack, &self.evaluator, log, 60)
    }

    /// One pass of a new process, as `--once` makes it, `at` seconds after [`DAY`].
    fn once(&self, at: i64) -> crate::flow::watch::Pass {
        self.watch(&self.log()).pass(DAY + at).unwrap()
    }

    fn reads(&self) -> Vec<Vec<u64>> {
        std::mem::take(&mut self.source.0.borrow_mut().reads)
    }

    fn merge(&self, at: i64) {
        let pr = &mut self.source.0.borrow_mut().prs[0];
        pr.merged_at = Some(DAY + at);
        pr.updated_at = DAY + at;
    }
}

#[test]
#[trace("FR-074-AC-1", "FR-074-AC-2")]
fn once_appends_nothing_when_nothing_changed_and_one_reading_when_a_change_merges() {
    let setup = Setup::new(quiet());
    let first = setup.once(100);
    assert_eq!((first.listed, first.read, first.appended.len()), (2, 2, 2));
    assert_eq!(setup.lines().len(), 2);
    setup.reads();

    let second = setup.once(200);
    assert_eq!((second.read, second.appended.len()), (0, 0));
    assert!(setup.reads().is_empty());
    assert_eq!(setup.lines().len(), 2);

    setup.merge(250);
    let third = setup.once(260);
    assert_eq!(setup.reads(), [[42]]);
    assert_eq!(
        third.appended,
        [Appended {
            item: "example-org/example-repo#42".into(),
            from: Some("Asked".into()),
            to: Some("Sent".into()),
            reason: None,
        }]
    );
    let lines = setup.lines();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2]["state"], "Sent");
    assert_eq!(lines[2]["at"], "2026-01-01T00:04:20Z");
    assert_eq!(lines[2]["facts"]["merged_at"], "2026-01-01T00:04:10Z");
    assert!(setup.once(320).appended.is_empty());
}

#[test]
#[trace("FR-074-AC-1", "FR-074-AC-2", "FR-074-AC-3")]
fn a_loop_reads_what_the_list_shows_moved_and_appends_what_differs() {
    let setup = Setup::new(quiet());
    let log = setup.log();
    let mut watch = setup.watch(&log);
    watch.pass(DAY + 100).unwrap();
    setup.reads();
    assert_eq!(watch.pass(DAY + 160).unwrap().read, 0);

    // GitHub is computing the merge again: no difference.
    setup.source.0.borrow_mut().prs[0].conflicting = None;
    assert_eq!(watch.pass(DAY + 220).unwrap().read, 0);
    assert!(setup.reads().is_empty());

    // A push moves the head but not the state. A clock behind GitHub's does not hide it.
    let head = "b".repeat(40);
    setup.source.0.borrow_mut().prs[1].head = head;
    let pass = watch.pass(DAY + 280).unwrap();
    assert_eq!((pass.read, pass.appended.len()), (1, 0));
    assert_eq!(setup.reads(), [[43]]);
    assert_eq!(setup.lines().len(), 2);

    setup.merge(-10);
    let pass = watch.pass(DAY + 340).unwrap();
    assert_eq!(pass.appended[0].to.as_deref(), Some("Sent"));
    assert_eq!(setup.lines().len(), 3);
    assert_eq!(watch.pass(DAY + 400).unwrap().read, 0);
}

#[test]
#[trace("FR-074-AC-3")]
fn a_finding_that_appears_is_a_new_reading_although_the_state_is_the_same() {
    let Some(evaluator) = fsl("watched findings") else {
        return;
    };
    let mut pack = pull_request_states();
    pack.rules
        .retain(|rule| rule.clause == "ScannedWithinBound");
    let setup = Setup::new((pack, evaluator));
    setup.source.0.borrow_mut().prs.truncate(1);
    let findings = |line: &Value| line["findings"].as_array().unwrap().len();
    setup.once(100);
    let turn = BTreeMap::from([("dev/x".to_owned(), DAY + 1000)]);
    setup.source.0.borrow_mut().turns = turn;
    // Pushed at 60, and the bound is 600.
    assert_eq!(setup.once(1000).appended.len(), 1);
    let lines = setup.lines();
    assert_eq!(lines[0]["state"], lines[1]["state"]);
    assert_eq!((findings(&lines[0]), findings(&lines[1])), (0, 1));
    // Read again with the same finding.
    let pass = setup.once(1000);
    assert_eq!((pass.read, pass.appended.len()), (1, 0));
}

#[test]
#[trace("FR-074-AC-4")]
fn an_unread_source_gives_a_null_state_with_the_reason_and_another_read() {
    let setup = Setup::new(quiet());
    let log = setup.log();
    let mut watch = setup.watch(&log);
    setup.source.0.borrow_mut().linear_down = true;
    let pass = watch.pass(DAY + 100).unwrap();
    assert_eq!(pass.unavailable[0].source, "Linear tickets");
    let line = &setup.lines()[0];
    assert_eq!(line["state"], Value::Null);
    let reason = line["state_reason"].as_str().unwrap();
    assert!(
        reason.contains("blocked: ") && reason.contains("linear down"),
        "{reason}"
    );
    assert_eq!(pass.appended[0].reason.as_deref(), Some(reason));

    // Still down: read again, and nothing new to say.
    let pass = watch.pass(DAY + 160).unwrap();
    assert_eq!((pass.read, pass.appended.len()), (2, 0));
    assert_eq!(setup.once(180).read, 2);

    setup.source.0.borrow_mut().linear_down = false;
    let pass = watch.pass(DAY + 220).unwrap();
    assert_eq!(pass.appended.len(), 2);
    assert_eq!(pass.appended[0].to.as_deref(), Some("Asked"));
    assert_eq!(watch.pass(DAY + 280).unwrap().read, 0);
}

#[test]
#[trace("FR-074-AC-5")]
fn a_turn_that_ended_on_the_branch_makes_the_change_read_again() {
    let setup = Setup::new(quiet());
    let log = setup.log();
    let mut watch = setup.watch(&log);
    watch.pass(DAY + 100).unwrap();
    setup.reads();
    let ended = |at: i64| {
        let turns = BTreeMap::from([("dev/other".to_owned(), DAY + at)]);
        setup.source.0.borrow_mut().turns = turns;
    };
    ended(90);
    assert_eq!(watch.pass(DAY + 160).unwrap().read, 0);
    ended(170);
    watch.pass(DAY + 220).unwrap();
    assert_eq!(setup.reads(), [[43]]);
    // The same turn does not cause another read.
    assert_eq!(watch.pass(DAY + 280).unwrap().read, 0);

    setup.source.0.borrow_mut().relay_down = true;
    setup.merge(300);
    let pass = watch.pass(DAY + 340).unwrap();
    assert_eq!(pass.unavailable[0].source, "relay activity events");
    assert_eq!(pass.appended.len(), 1);
}

#[test]
#[trace("FR-074-AC-5")]
fn only_an_ended_turn_with_a_branch_is_a_trigger() {
    let event = |kind: &str, branch: Option<&str>, at: i64| {
        json!({ "kind": kind, "addr": "host:space:lane", "server_ms": at, "session": "s", "cwd": "/w", "branch": branch })
            .to_string()
    };
    let ended = turns_ended(&[
        event("stop", Some("dev/x"), 5_000),
        event("stop", Some("dev/x"), 9_500),
        event("post_tool", Some("dev/x"), 20_000),
        event("post_tool", Some("dev/y"), 20_000),
        event("stop", None, 20_000),
        "not json".into(),
    ]);
    assert_eq!(ended, BTreeMap::from([("dev/x".to_owned(), 9)]));
}

#[test]
#[trace("FR-074-AC-6")]
fn the_last_reading_is_the_latest_of_the_lifecycle() {
    let setup = Setup::new(quiet());
    setup.once(100);
    let log = setup.log();
    let text = std::fs::read_to_string(&log).unwrap();
    let line = text.lines().next().unwrap();
    let at = |line: &str, time: &str| line.replace("2026-01-01T00:01:40Z", time);
    let earlier = at(line, "2026-01-01T00:01:00Z").replace("\"Asked\"", "\"Draft\"");
    let foreign = at(line, "2026-01-01T09:00:00Z").replace("example lifecycle", "another");
    std::fs::write(&log, format!("{text}{earlier}\n{foreign}\n{{\"format\":")).unwrap();
    let last = last_readings(&log, "example lifecycle").unwrap();
    assert_eq!(last.len(), 2);
    let reading = &last["example-org/example-repo#42"];
    assert_eq!(reading.at, DAY + 100);
    assert_eq!(reading.observation.state.as_deref(), Some("Asked"));

    // What is read is what was written.
    assert_eq!(serde_json::to_string(&reading.observation).unwrap(), line);

    for broken in ["{}", &line.replace("observation/1", "observation/2")] {
        std::fs::write(&log, format!("{line}\n{broken}\n")).unwrap();
        let error = last_readings(&log, "example lifecycle").unwrap_err();
        assert_eq!(error.code, FlowCode::Log);
        assert!(error.message.contains("line 2"), "{error}");
    }
    let missing = setup.dir.path().join("none.jsonl");
    assert!(last_readings(&missing, "x").unwrap().is_empty());
}

#[test]
#[trace("FR-074-AC-7")]
fn a_signal_ends_the_loop_after_the_pass_in_progress() {
    let stop = stop_signals().unwrap();
    let mut finished = 0;
    repeat(&stop, Duration::from_secs(600), || {
        signal_hook::low_level::raise(signal_hook::consts::SIGTERM).unwrap();
        finished += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(finished, 1);
}

#[test]
#[trace("FR-074-AC-7")]
fn a_failed_source_does_not_end_the_loop_and_a_failed_log_does() {
    let (sender, stop) = channel();
    let mut passes = 0;
    repeat(&stop, Duration::from_millis(1), || {
        passes += 1;
        if passes == 3 {
            sender.send(()).unwrap();
        }
        Err(FlowError::new(FlowCode::Source, "github down"))
    })
    .unwrap();
    assert_eq!(passes, 3);
    let error = repeat(&stop, Duration::from_millis(1), || {
        Err(FlowError::new(FlowCode::Log, "disk full"))
    })
    .unwrap_err();
    assert_eq!(error.code, FlowCode::Log);
}

#[test]
#[trace("FR-074-AC-8")]
fn a_change_the_list_no_longer_has_ends_its_stay_unless_it_merged_or_was_not_listed() {
    let setup = Setup::new(quiet());
    setup.once(100);
    setup.merge(150);
    setup.once(160);
    assert_eq!(setup.lines().len(), 3);

    // Pull request 43 is closed without a merge and 42, merged, falls out of the window.
    setup.source.0.borrow_mut().prs.clear();
    setup.source.0.borrow_mut().repository_down = true;
    let down = setup.once(300);
    assert!(down.appended.is_empty(), "{:?}", down.appended);
    assert_eq!(setup.lines().len(), 3);

    setup.source.0.borrow_mut().repository_down = false;
    let pass = setup.once(400);
    assert_eq!(
        pass.appended,
        [Appended {
            item: "example-org/example-repo#43".into(),
            from: Some("Asked".into()),
            to: None,
            reason: Some(
                "the pull request is neither open nor merged within the watched window".into()
            ),
        }]
    );
    let lines = setup.lines();
    assert_eq!(lines.len(), 4);
    assert!(lines[3]["state"].is_null());
    assert_eq!(lines[3]["item"], "example-org/example-repo#43");

    // It is ended once, and read again when it comes back.
    assert!(setup.once(500).appended.is_empty());
    setup.source.0.borrow_mut().prs = vec![{
        let mut pr = pull_request(43);
        pr.head_ref = "dev/other".into();
        pr.updated_at = DAY + 550;
        pr
    }];
    let back = setup.once(600);
    assert_eq!(back.appended.len(), 1);
    assert_eq!(back.appended[0].from, None);
    assert_eq!(back.appended[0].to.as_deref(), Some("Asked"));
}
