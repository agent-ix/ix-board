// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Shared observations from an opted-in plan controller. This is a source record, not
//! a second writer of the factory stream. Ingest never runs the controller (FR-088).

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::super::error::{FactoryError, FactoryErrorCode};
use super::super::event::{CloseObserved, MergeObserved, NewEvent, Payload};
use super::super::log::Refused;
use super::super::model::{
    CommitId, ProgramId, PullRequestRef, Repository, Source, Subject, Ticket, Timestamp,
};
use super::{Adapter, Facts, Unreadable};
use crate::flow::ObservedChanges;

/// Set on the controller and any ingest host that reads its shared file.
pub const RECORDS_ENV: &str = "IX_BOARD_FACTORY_CONTROLLER_RECORDS";
const FORMAT: &str = "controller-observation/1";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    format: String,
    program: ProgramId,
    ticket: Ticket,
    at: Timestamp,
    fact: Fact,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Fact {
    MergeObserved {
        pull_request: PullRequestRef,
        merge_commit: CommitId,
    },
    CloseObserved {},
}

impl Observation {
    #[implements("FR-089-AC-1", "FR-089-AC-3")]
    fn invalid_code(line: &str) -> FactoryErrorCode {
        use serde_json::Value;
        let Ok(data) = serde_json::from_str::<Value>(line) else {
            return FactoryErrorCode::Payload;
        };
        let extra = |value: &Value, fields: &[&str]| {
            value
                .as_object()
                .is_some_and(|map| map.keys().any(|key| !fields.contains(&key.as_str())))
        };
        let fact = &data["fact"];
        let fields: &[&str] = match fact["kind"].as_str() {
            Some("merge_observed") => &["kind", "pull_request", "merge_commit"],
            Some("close_observed") => &["kind"],
            _ => return FactoryErrorCode::UnknownKind,
        };
        if extra(&data, &["format", "program", "ticket", "at", "fact"])
            || extra(fact, fields)
            || extra(&fact["pull_request"], &["repository", "number"])
        {
            FactoryErrorCode::UnknownField
        } else {
            FactoryErrorCode::Payload
        }
    }

    #[implements("FR-089-AC-1", "FR-089-AC-3")]
    fn parse(line: &str) -> Result<Self, FactoryError> {
        let record: Self = serde_json::from_str(line).map_err(|error| {
            let code = Self::invalid_code(line);
            FactoryError::new(code, error.to_string()).from_source(Source::Controller)
        })?;
        if record.format != FORMAT {
            return Err(
                FactoryError::new(FactoryErrorCode::Format, format!("expected {FORMAT}"))
                    .from_source(Source::Controller),
            );
        }
        Ok(record)
    }

    #[implements("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-19")]
    fn event(self) -> Result<NewEvent, FactoryError> {
        let change = Subject::Change(self.ticket.clone());
        match self.fact {
            Fact::MergeObserved {
                pull_request,
                merge_commit,
            } => {
                if pull_request.number == 0 {
                    return Err(FactoryError::new(
                        FactoryErrorCode::Payload,
                        "invalid pull request number",
                    ));
                }
                let id = format!(
                    "{}#{}:merge_observed:{}:{}",
                    pull_request.repository, pull_request.number, merge_commit, self.ticket
                );
                let mut event = NewEvent::exact(
                    &id,
                    self.at,
                    Subject::PullRequest(pull_request.clone()),
                    Payload::ControllerMergeObserved(MergeObserved {
                        pull_request,
                        merge_commit,
                    }),
                )?;
                event.related.push(change);
                Ok(event)
            }
            Fact::CloseObserved {} => NewEvent::exact(
                &format!("{}:close_observed:{}", self.ticket, self.at),
                self.at,
                change,
                Payload::ControllerCloseObserved(CloseObserved {
                    ticket: self.ticket,
                }),
            ),
        }
    }
}

/// The file the controller writes, read from any host for one program.
pub struct ControllerRecords {
    path: Option<PathBuf>,
    program: ProgramId,
}

impl ControllerRecords {
    /// No configured file for an explicitly requested controller is a source gap.
    #[must_use]
    pub fn new(path: Option<PathBuf>, program: ProgramId) -> Self {
        Self { path, program }
    }
}

impl Adapter for ControllerRecords {
    fn source(&self) -> Source {
        Source::Controller
    }

    #[implements("FR-088-AC-1", "FR-088-AC-6", "FR-088-AC-11")]
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| Unreadable(format!("set {RECORDS_ENV} or --controller-records")))?;
        let file =
            File::open(path).map_err(|error| Unreadable(format!("{}: {error}", path.display())))?;
        file.lock_shared()
            .map_err(|error| Unreadable(error.to_string()))?;
        let mut read = Facts::default();
        for (index, line) in BufReader::new(file).lines().enumerate() {
            let line = line.map_err(|error| Unreadable(error.to_string()))?;
            let result = Observation::parse(&line).and_then(|record| {
                if record.program != self.program || since.is_some_and(|cut| record.at < cut) {
                    return Ok(None);
                }
                record.event().map(Some)
            });
            match result {
                Ok(Some(event)) => read.facts.push(event),
                Ok(None) => {}
                Err(error) => read.refused.push(Refused {
                    line: index + 1,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(read)
    }
}

/// The controller's optional journal. Cache repeated reads of the same facts during
/// one invocation (dry run, write and revision retries).
pub(crate) struct Journal {
    path: PathBuf,
    lookup: fn(&PullRequestRef) -> Result<(Timestamp, CommitId), String>,
    recorded: std::cell::RefCell<BTreeSet<(String, String)>>,
}

impl Journal {
    #[cfg(test)]
    pub(crate) fn for_test(path: PathBuf) -> Self {
        Self {
            path,
            lookup: |_| panic!("this fixture has no merged pull requests"),
            recorded: Default::default(),
        }
    }

    pub(crate) fn configured() -> Option<Self> {
        std::env::var_os(RECORDS_ENV)
            .filter(|path| !path.is_empty())
            .map(|path| Self {
                path: path.into(),
                lookup: merge_commit,
                recorded: Default::default(),
            })
    }

    #[implements("FR-088-AC-2", "FR-088-AC-3")]
    pub(crate) fn observe(&self, program: &str, ticket: &str, changes: &ObservedChanges) {
        match &changes.completed {
            Ok(dates) => {
                if let Some(at) = dates.get(ticket) {
                    self.closed(program, ticket, at.as_deref());
                }
            }
            Err(reason) => self.once(ticket, "tracker read", || Err(reason.clone())),
        }
        for subject in changes.subjects.iter().filter(|s| {
            s.tickets.iter().any(|id| id == ticket) && changes.merged.contains(&s.subject)
        }) {
            self.once(ticket, &subject.subject, || {
                let (repo, number) = subject
                    .subject
                    .rsplit_once('#')
                    .ok_or("missing pull request number")?;
                let number = number.parse::<u64>().map_err(|error| error.to_string())?;
                let pull_request = PullRequestRef {
                    repository: Repository::new(repo).map_err(|e| e.to_string())?,
                    number,
                };
                let (at, merge_commit) = (self.lookup)(&pull_request)?;
                self.append(
                    program,
                    ticket,
                    at.millis(),
                    Fact::MergeObserved {
                        pull_request,
                        merge_commit,
                    },
                )
            });
        }
    }

    pub(crate) fn closed(&self, program: &str, ticket: &str, completed_at: Option<&str>) {
        self.once(ticket, "closed", || {
            let at = Timestamp::parse(completed_at.ok_or("tracker supplied no completion date")?)
                .map_err(|err| err.to_string())?;
            self.append(program, ticket, at.millis(), Fact::CloseObserved {})
        });
    }

    fn once(&self, ticket: &str, id: &str, write: impl FnOnce() -> Result<(), String>) {
        if self
            .recorded
            .borrow_mut()
            .insert((ticket.to_owned(), id.to_owned()))
            && let Err(error) = write()
        {
            eprintln!("plan controller: failed to record {ticket} {id}: {error}");
        }
    }

    #[implements("FR-088-AC-3", "FR-088-AC-13")]
    fn append(&self, program: &str, ticket: &str, at_ms: i64, fact: Fact) -> Result<(), String> {
        let record = Observation {
            format: FORMAT.to_owned(),
            program: ProgramId::new(program).map_err(|e| e.to_string())?,
            ticket: Ticket::new(ticket).map_err(|e| e.to_string())?,
            at: Timestamp::from_millis(at_ms).map_err(|e| e.to_string())?,
            fact,
        };
        let mut line = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
        line.push(b'\n');
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| e.to_string())?;
        file.lock().map_err(|e| e.to_string())?;
        file.write_all(&line).map_err(|e| e.to_string())
    }
}

/// A merged PR's head may be a different commit. The controller's usual
/// observations omit the merge SHA, so resolve it only for opted-in writers.
fn merge_commit(pull: &PullRequestRef) -> Result<(Timestamp, CommitId), String> {
    let output = Command::new("gh")
        .args([
            "api",
            &format!("repos/{}/pulls/{}", pull.repository, pull.number),
            "--jq",
            "select(.merged == true) | {merged_at,merge_commit_sha}",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "GitHub merge read failed for {}#{}",
            pull.repository, pull.number
        ));
    }
    decode_merge(&output.stdout)
}

fn decode_merge(bytes: &[u8]) -> Result<(Timestamp, CommitId), String> {
    #[derive(Deserialize)]
    struct Merge {
        merged_at: Timestamp,
        merge_commit_sha: CommitId,
    }
    let merge: Merge = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    Ok((merge.merged_at, merge.merge_commit_sha))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow::evaluate::Subject as Change;
    use ix_trace_rs::trace;

    fn writer(path: PathBuf) -> Journal {
        Journal {
            path,
            lookup: |pull| {
                assert_eq!(pull.repository.as_str(), "o/r");
                assert_eq!(pull.number, 42);
                decode_merge(br#"{"merged_at":"2026-01-03T12:00:00Z","merge_commit_sha":"merged"}"#)
            },
            recorded: Default::default(),
        }
    }

    #[trace("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-11", "FR-088-AC-19")]
    #[test]
    fn controller_facts_keep_their_dates_across_retries_and_ingest_hosts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("observations.jsonl");
        let records = ControllerRecords::new(Some(path.clone()), ProgramId::new("FPC").unwrap());
        let change = |id: &str, ticket: &str| Change {
            subject: id.into(),
            tickets: vec![ticket.into()],
            ..Change::default()
        };
        let date = "2026-01-03T12:00:01.123Z";
        let changes = ObservedChanges {
            deferred: Default::default(),
            completed: Ok([("SWM-1".to_owned(), Some(date.to_owned()))].into()),
            subjects: vec![
                change("o/r#42", "SWM-1"),
                change("o/r#43", "SWM-1"),
                change("o/r#44", "REG-1"),
            ],
            merged: ["o/r#42".to_owned(), "o/r#44".to_owned()].into(),
            heads: Default::default(),
            bodies: Default::default(),
        };
        let at = Timestamp::parse("2026-01-03T12:00:00Z").unwrap();
        let closed = Timestamp::parse(date).unwrap();
        let first = writer(path.clone());
        first.closed("FPC", "SWM-1", Some(date));
        first.observe("FPC", "SWM-1", &changes);
        first.observe("FPC", "SWM-1", &changes);
        first.closed("REG", "REG-1", Some(date));
        let events = records.read(None).unwrap().facts;
        assert_eq!(events.len(), 2);
        assert!(
            events
                .iter()
                .all(|e| e.host.is_none() && e.source() == Source::Controller)
        );
        assert_eq!(events[0].event_time, Some(closed));
        assert_eq!(events[1].event_time, Some(at));
        assert!(
            matches!(&events[0].payload, Payload::ControllerCloseObserved(close) if close.ticket.as_str()=="SWM-1")
        );
        assert!(
            matches!(&events[1].payload, Payload::ControllerMergeObserved(merge) if merge.merge_commit.as_str()=="merged")
        );
        assert_eq!(
            events[1].related,
            [Subject::Change(Ticket::new("SWM-1").unwrap())]
        );
        assert_eq!(records.read(Some(closed)).unwrap().facts, events[..1]);
        assert_eq!(records.read(Some(at)).unwrap().facts, events);
        writer(path).observe("FPC", "SWM-1", &changes);
        let reread = records.read(None).unwrap().facts;
        assert_eq!(reread[0].id, reread[2].id);
        assert_eq!(reread[2].event_time, Some(closed));
        assert_eq!(reread[..2], reread[2..]);
    }

    #[trace("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-11")]
    #[test]
    fn one_pull_does_not_give_its_aggregate_closed_time_to_each_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("observations.jsonl");
        let records = ControllerRecords::new(Some(path.clone()), ProgramId::new("FPC").unwrap());
        let mut change = Change {
            subject: "o/r#1".into(),
            tickets: vec!["SWM-1".into(), "SWM-2".into(), "SWM-3".into()],
            ..Change::default()
        };
        use crate::flow::pack::FactValue;
        change.observe("closed", FactValue::Boolean(true), "tracker", 100);
        change.observe("closed_at", FactValue::Time(Some(99)), "tracker", 100);
        let changes = ObservedChanges {
            deferred: Default::default(),
            completed: Ok([
                ("SWM-1".into(), Some("1970-01-01T00:00:00.123Z".into())),
                ("SWM-2".into(), Some("1970-01-01T00:01:39Z".into())),
            ]
            .into()),
            subjects: vec![change],
            heads: Default::default(),
            bodies: Default::default(),
            merged: Default::default(),
        };
        let journal = writer(path);
        for ticket in ["SWM-1", "SWM-2", "SWM-3"] {
            journal.observe("FPC", ticket, &changes);
        }
        journal.closed("FPC", "SWM-4", None);
        let facts = records.read(None).unwrap().facts;
        assert_eq!(facts.len(), 2);
        assert_eq!(
            facts[0].event_time,
            Some(Timestamp::from_millis(123).unwrap())
        );
        assert_eq!(
            facts[1].event_time,
            Some(Timestamp::from_millis(99_000).unwrap())
        );
    }

    #[trace("FR-088-AC-1", "FR-088-AC-6", "FR-089-AC-1", "FR-089-AC-3")]
    #[test]
    fn unreadable_controller_and_invalid_observations_do_not_create_progress() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("observations.jsonl");
        let records = ControllerRecords::new(Some(path.clone()), ProgramId::new("FPC").unwrap());
        assert!(records.read(None).is_err());
        assert!(
            ControllerRecords::new(None, ProgramId::new("FPC").unwrap())
                .read(None)
                .is_err()
        );
        let mut record = serde_json::json!({
            "format":FORMAT,
            "at":"2026-01-02T15:00:00Z",
            "program":"FPC",
            "ticket":"SWM-1",
            "fact":{"kind":"close_observed","invented":true}
        });
        let mut source = format!("{record}\n");
        record["fact"] = serde_json::json!({"kind":"merge_observed","pull_request":{"repository":"o/r","number":17,"unknown":true},"merge_commit":"merge"});
        source.push_str(&format!("{record}\n"));
        record["fact"] = serde_json::json!({"kind":"close_observed"});
        record["format"] = "controller-observation/2".into();
        source.push_str(&format!("{record}\n"));
        record["format"] = FORMAT.into();
        record["fact"] = serde_json::json!({"kind":"unknown field"});
        source.push_str(&format!("{record}\n"));
        std::fs::write(path, source).unwrap();
        let read = records.read(None).unwrap();
        assert!(read.facts.is_empty());
        assert_eq!(read.refused[0].line, 1);
        assert_eq!(read.refused[0].error, FactoryErrorCode::UnknownField);
        assert_eq!(read.refused[1].error, FactoryErrorCode::UnknownField);
        assert_eq!(read.refused[2].error, FactoryErrorCode::Format);
        assert_eq!(read.refused[3].error, FactoryErrorCode::UnknownKind);
        assert!(decode_merge(br#"{"merged_at":null,"merge_commit_sha":"head"}"#).is_err());
    }
}
