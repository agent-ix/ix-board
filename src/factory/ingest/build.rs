// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Adapters for ix-build's durable build records and per-host capacity samples (FR-023, FR-024).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::super::error::{FactoryError, FactoryErrorCode};
use super::super::event::{
    BuildOutcome, BuildSubject, BuildSubjectKind, CapacitySampled, Ended, NewEvent, Payload,
};
use super::super::model::{
    BuildRef, HostName, ItemId, RequestId, Source, StoreId, Subject, TimeQuality, Timestamp,
};
use super::{Adapter, Facts, Unreadable};

/// One completed request from ix-build's `builds.jsonl` projection.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildRecordLine {
    store_id: String,
    request_id: String,
    ticket: String,
    owner: String,
    host: HostName,
    class: String,
    queued_at_ms: u64,
    queue_wait_seconds: f64,
    run_seconds: f64,
    outcome: BuildOutcome,
    #[serde(default)]
    started_at_ms: Option<u64>,
    #[serde(default)]
    ended_at_ms: Option<u64>,
    #[serde(default)]
    failure_code: Option<String>,
    #[serde(default)]
    wait_cause: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    supervision_detail: Option<String>,
    #[serde(default)]
    failure_class: Option<FailureClass>,
    #[serde(default)]
    exit_code: Option<i32>,
    #[serde(default)]
    signal: Option<i32>,
    #[serde(default)]
    worker: Option<ProcessIdentityLine>,
    #[serde(default)]
    watchdog: Option<ProcessIdentityLine>,
    #[serde(default)]
    command: Option<ProcessIdentityLine>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum FailureClass {
    Test,
    Compile,
    Lint,
    Setup,
    Tooling,
    Other,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProcessIdentityLine {
    pid: u32,
    started_seconds: u64,
}

impl BuildRecordLine {
    #[implements("FR-088-AC-14", "FR-088-AC-17")]
    fn into_event(self) -> Result<NewEvent, FactoryError> {
        let at_ms = self.ended_at_ms.unwrap_or(self.queued_at_ms);
        let ran = self.command.is_some();
        let at = Timestamp::from_millis(i64::try_from(at_ms).map_err(|_| {
            FactoryError::new(
                FactoryErrorCode::Payload,
                "build record time is out of range",
            )
            .from_source(Source::Build)
        })?)?;
        let subject = BuildSubject {
            kind: BuildSubjectKind::Ticket,
            id: ItemId::new(self.ticket)?,
            head: None,
            base: None,
        };
        let subjects = vec![subject];
        let mut event = NewEvent::exact(
            &format!("{}:{}:ended", self.store_id, self.request_id),
            at,
            Subject::Build(BuildRef {
                store_id: StoreId::new(self.store_id)?,
                request_id: RequestId::new(self.request_id)?,
            }),
            Payload::BuildEnded(Ended {
                subjects: subjects.clone(),
                outcome: self.outcome,
                ran,
                failure_code: self.failure_code,
            }),
        )?;
        event.host = Some(self.host);
        event.related = subjects.iter().map(related).collect::<Result<_, _>>()?;
        let _ = (
            self.owner,
            self.class,
            self.queue_wait_seconds,
            self.run_seconds,
            self.started_at_ms,
            self.wait_cause,
            self.reason,
            self.supervision_detail,
            self.failure_class,
            self.exit_code,
            self.signal,
            self.worker
                .map(|worker| (worker.pid, worker.started_seconds)),
            self.watchdog
                .map(|watchdog| (watchdog.pid, watchdog.started_seconds)),
            self.command
                .map(|command| (command.pid, command.started_seconds)),
        );
        Ok(event)
    }
}

/// Reads ix-build's durable request completion records.
pub struct BuildRecords {
    path: PathBuf,
    canonical_ended: BTreeSet<String>,
    required: bool,
}

impl BuildRecords {
    /// Reads `path` as newline separated ix-build `builds.jsonl` records.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            canonical_ended: BTreeSet::new(),
            required: false,
        }
    }

    /// Excludes requests with an exact ended event from the canonical event feed.
    #[must_use]
    pub fn excluding_ended(mut self, event_ids: BTreeSet<String>) -> Self {
        self.canonical_ended = event_ids;
        self
    }

    /// Marks the path as an explicit input that must be readable.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Default location in the ix-build state directory.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            let home = Path::new(&home);
            let current = home.join(".ix/ix-build/state/builds.jsonl");
            if current.exists() {
                current
            } else {
                home.join(".ix/locked-build/state/builds.jsonl")
            }
        })
    }
}

impl Adapter for BuildRecords {
    fn source(&self) -> Source {
        Source::Build
    }

    fn required(&self) -> bool {
        self.required
    }

    fn fallback(&self) -> bool {
        true
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let lines = complete_lines(&self.path)?;
        let mut facts = Facts::default();
        for (line_number, line) in lines {
            match serde_json::from_str::<BuildRecordLine>(&line)
                .map_err(|error| {
                    parse_error(
                        &line,
                        error.to_string(),
                        &BUILD_RECORD_FIELDS,
                        Source::Build,
                    )
                })
                .and_then(BuildRecordLine::into_event)
            {
                Ok(event) if self.canonical_ended.contains(event.id.as_str()) => {}
                Ok(event) if since.is_none_or(|since| event.event_time >= Some(since)) => {
                    facts.facts.push(event)
                }
                Ok(_) => {}
                Err(error) => facts.refused.push(super::super::log::Refused {
                    line: line_number,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(facts)
    }
}

const BUILD_RECORD_FIELDS: [&str; 22] = [
    "store_id",
    "request_id",
    "ticket",
    "owner",
    "host",
    "class",
    "queued_at_ms",
    "queue_wait_seconds",
    "run_seconds",
    "outcome",
    "started_at_ms",
    "ended_at_ms",
    "failure_code",
    "wait_cause",
    "reason",
    "supervision_detail",
    "failure_class",
    "exit_code",
    "signal",
    "worker",
    "watchdog",
    "command",
];

/// One `host-capacity/1` sample.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapacityLine {
    format: String,
    event_id: String,
    host: HostName,
    at_ms: u64,
    units_max: u32,
    units_free: u32,
    #[serde(default)]
    memory_total_bytes: Option<u64>,
    #[serde(default)]
    memory_free_bytes: Option<u64>,
    #[serde(default)]
    memory_reserve_bytes: Option<u64>,
    #[serde(default)]
    queued: Option<u32>,
    #[serde(default)]
    running: Option<u32>,
    #[serde(default)]
    reserved_for_priority: Option<u32>,
}

/// Reads the capacity samples for this host.
pub struct HostCapacity {
    path: PathBuf,
    required: bool,
}

impl HostCapacity {
    /// Reads `path` as newline separated `host-capacity/1` samples.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            required: false,
        }
    }

    /// Marks the path as an explicit input that must be readable.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Default location in the ix-build state directory.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".ix/ix-build/state/host-capacity.jsonl"))
    }

    pub(crate) fn exists(&self) -> bool {
        self.path.exists()
    }
}

impl Adapter for HostCapacity {
    fn source(&self) -> Source {
        Source::Build
    }

    fn required(&self) -> bool {
        self.required
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let lines = complete_lines(&self.path)?;
        let mut facts = Facts::default();
        for (line_number, line) in lines {
            let result = serde_json::from_str::<CapacityLine>(&line)
                .map_err(|error| {
                    parse_error(&line, error.to_string(), &CAPACITY_FIELDS, Source::Build)
                })
                .and_then(capacity_event);
            match result {
                Ok(event) if since.is_none_or(|since| event.event_time >= Some(since)) => {
                    facts.facts.push(event)
                }
                Ok(_) => {}
                Err(error) => facts.refused.push(super::super::log::Refused {
                    line: line_number,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(facts)
    }
}

#[implements("FR-024-AC-1", "FR-024-AC-3")]
fn capacity_event(line: CapacityLine) -> Result<NewEvent, FactoryError> {
    if line.format != "host-capacity/1" {
        return Err(FactoryError::new(
            FactoryErrorCode::Format,
            format!("format {:?} is not host-capacity/1", line.format),
        )
        .from_source(Source::Build));
    }
    let units_used = line.units_max.checked_sub(line.units_free).ok_or_else(|| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            "capacity units_free exceeds units_max",
        )
        .from_source(Source::Build)
    })?;
    let memory_used = line
        .memory_total_bytes
        .zip(line.memory_free_bytes)
        .map(|(total, free)| {
            total.checked_sub(free).ok_or_else(|| {
                FactoryError::new(
                    FactoryErrorCode::Payload,
                    "capacity memory_free exceeds total",
                )
                .from_source(Source::Build)
            })
        })
        .transpose()?;
    let at = Timestamp::from_millis(i64::try_from(line.at_ms).map_err(|_| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            "capacity sample time is out of range",
        )
        .from_source(Source::Build)
    })?)?;
    let mut event = NewEvent::exact(
        &line.event_id,
        at,
        Subject::Host(line.host.clone()),
        Payload::BuildCapacitySampled(CapacitySampled {
            units_total: line.units_max,
            units_used,
            memory_total: line.memory_total_bytes,
            memory_used,
        }),
    )?;
    event.host = Some(line.host);
    event.time_quality = TimeQuality::Exact;
    let _ = (
        line.memory_reserve_bytes,
        line.queued,
        line.running,
        line.reserved_for_priority,
    );
    Ok(event)
}

fn related(subject: &BuildSubject) -> Result<Subject, FactoryError> {
    let id: &ItemId = &subject.id;
    Ok(match subject.kind {
        BuildSubjectKind::Ticket => Subject::Change(id.to_ticket()?),
        BuildSubjectKind::Batch => Subject::Batch(id.to_batch()?),
        BuildSubjectKind::LandingGroup => Subject::LandingGroup(id.to_group()?),
    })
}

pub(super) fn complete_lines(path: &Path) -> Result<Vec<(usize, String)>, Unreadable> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| Unreadable(format!("{}: {error}", path.display())))?;
    let Some(end) = text.rfind('\n') else {
        return Ok(Vec::new());
    };
    Ok(text[..end]
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.is_empty())
        .map(|(index, line)| (index + 1, line.to_owned()))
        .collect())
}

pub(super) fn parse_error(
    line: &str,
    message: String,
    fields: &[&str],
    source: Source,
) -> FactoryError {
    let unknown = line_has_unknown_fields(line, fields);
    FactoryError::new(
        if unknown {
            FactoryErrorCode::UnknownField
        } else {
            FactoryErrorCode::Payload
        },
        message,
    )
    .from_source(source)
}

pub(super) fn line_has_unknown_fields(line: &str, fields: &[&str]) -> bool {
    let Some(object) = serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|value| value.as_object().cloned())
    else {
        return false;
    };
    object.keys().any(|key| !fields.contains(&key.as_str()))
        || object
            .get("subjects")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|subjects| {
                subjects.iter().any(|subject| {
                    subject.as_object().is_some_and(|subject| {
                        subject
                            .keys()
                            .any(|key| !BUILD_SUBJECT_FIELDS.contains(&key.as_str()))
                    })
                })
            })
        || ["worker", "watchdog", "command"].iter().any(|field| {
            object.get(*field).is_some_and(|identity| {
                identity.as_object().is_some_and(|identity| {
                    identity
                        .keys()
                        .any(|key| !["pid", "started_seconds"].contains(&key.as_str()))
                })
            })
        })
}

const BUILD_SUBJECT_FIELDS: [&str; 4] = ["kind", "id", "head", "base"];

const CAPACITY_FIELDS: [&str; 12] = [
    "format",
    "event_id",
    "host",
    "at_ms",
    "units_max",
    "units_free",
    "memory_total_bytes",
    "memory_free_bytes",
    "memory_reserve_bytes",
    "queued",
    "running",
    "reserved_for_priority",
];

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-088-AC-14", "FR-088-AC-17")]
    fn a_build_record_becomes_an_ended_event_for_its_ticket() {
        let record: BuildRecordLine = serde_json::from_value(serde_json::json!({
            "store_id": "store",
            "request_id": "request",
            "ticket": "SWM-1",
            "owner": "owner-a",
            "host": "host-a",
            "class": "point",
            "queued_at_ms": 20,
            "queue_wait_seconds": 0.5,
            "run_seconds": 1.5,
            "outcome": "succeeded",
            "started_at_ms": 22,
            "ended_at_ms": 25,
        }))
        .unwrap();
        let event = record.into_event().unwrap();
        assert_eq!(event.kind().as_str(), "ended");
        assert_eq!(event.id.as_str(), "build:store:request:ended");
        assert_eq!(event.host.as_ref().map(HostName::as_str), Some("host-a"));
        assert_eq!(
            event.related,
            [Subject::Change(
                ItemId::new("SWM-1").unwrap().to_ticket().unwrap()
            )]
        );
    }

    #[test]
    #[trace("FR-024-AC-3")]
    fn capacity_records_use_only_known_capacity_values() {
        let line: CapacityLine = serde_json::from_value(serde_json::json!({
            "format": "host-capacity/1",
            "event_id": "host-a:25",
            "host": "host-a",
            "at_ms": 25,
            "units_max": 8,
            "units_free": 3,
            "memory_total_bytes": 100,
            "memory_free_bytes": 60,
            "memory_reserve_bytes": 10,
            "queued": 2,
            "running": 5,
            "reserved_for_priority": null
        }))
        .unwrap();
        let event = capacity_event(line).unwrap();
        assert_eq!(event.id.as_str(), "build:host-a:25");
        assert_eq!(
            event.subject,
            Subject::Host(HostName::new("host-a").unwrap())
        );
        assert!(matches!(
            event.payload,
            Payload::BuildCapacitySampled(CapacitySampled {
                units_total: 8,
                units_used: 5,
                memory_total: Some(100),
                memory_used: Some(40)
            })
        ));
    }

    #[test]
    #[trace("FR-024-AC-3")]
    fn missing_capacity_memory_stays_absent() {
        let line: CapacityLine = serde_json::from_value(serde_json::json!({
            "format": "host-capacity/1",
            "event_id": "host-a:25",
            "host": "host-a",
            "at_ms": 25,
            "units_max": 8,
            "units_free": 8,
            "memory_total_bytes": null,
            "memory_free_bytes": null
        }))
        .unwrap();
        let event = capacity_event(line).unwrap();
        assert!(matches!(
            event.payload,
            Payload::BuildCapacitySampled(CapacitySampled {
                units_total: 8,
                units_used: 0,
                memory_total: None,
                memory_used: None
            })
        ));
    }

    #[test]
    #[trace("FR-089-AC-1")]
    fn nested_build_process_fields_are_reported_as_unknown() {
        let line = r#"{"store_id":"s","request_id":"r","ticket":"T-1","owner":"o","host":"h","class":"point","queued_at_ms":1,"queue_wait_seconds":0.0,"run_seconds":0.0,"outcome":"succeeded","worker":{"pid":3,"started_seconds":1.0,"surprise":true}}"#;
        assert!(line_has_unknown_fields(line, &BUILD_RECORD_FIELDS));
    }

    #[test]
    #[trace("FR-023-AC-7")]
    fn build_events_accept_the_declared_failure_class_field() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("build-events.jsonl");
        let line = r#"{"format":"build-event/1","event_id":"s:r:ended","store_id":"s","request_id":"r","phase":"ended","at_ms":1,"host":"h","subjects":[],"class":"point","units":1,"outcome":"failed","ran":true,"failure_code":"IB_COMMAND_EXIT","failure_class":"other"}"#;
        std::fs::write(&path, format!("{line}\n")).unwrap();
        let facts = super::super::BuildEvents::new(path).read(None).unwrap();
        assert_eq!(facts.facts.len(), 1);
        assert!(facts.refused.is_empty());
    }
}
