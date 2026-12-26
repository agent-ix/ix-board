// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Adapters for ix-build's build records and per-host capacity samples (FR-023, FR-024).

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

/// One `build-record/1` request completion.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildRecordLine {
    format: String,
    event_id: String,
    store_id: String,
    request_id: String,
    at_ms: u64,
    host: HostName,
    subjects: Vec<BuildSubject>,
    outcome: BuildOutcome,
    ran: bool,
    #[serde(default)]
    failure_code: Option<String>,
}

impl BuildRecordLine {
    #[implements("FR-088-AC-14", "FR-088-AC-17")]
    fn into_event(self) -> Result<NewEvent, FactoryError> {
        if self.format != "build-record/1" {
            return Err(FactoryError::new(
                FactoryErrorCode::Format,
                format!("format {:?} is not build-record/1", self.format),
            )
            .from_source(Source::Build));
        }
        let at = Timestamp::from_millis(i64::try_from(self.at_ms).map_err(|_| {
            FactoryError::new(
                FactoryErrorCode::Payload,
                "build record time is out of range",
            )
            .from_source(Source::Build)
        })?)?;
        let mut event = NewEvent::exact(
            &self.event_id,
            at,
            Subject::Build(BuildRef {
                store_id: StoreId::new(self.store_id)?,
                request_id: RequestId::new(self.request_id)?,
            }),
            Payload::BuildEnded(Ended {
                subjects: self.subjects.clone(),
                outcome: self.outcome,
                ran: self.ran,
                failure_code: self.failure_code,
            }),
        )?;
        event.host = Some(self.host);
        event.related = self
            .subjects
            .iter()
            .map(related)
            .collect::<Result<_, _>>()?;
        Ok(event)
    }
}

/// Reads ix-build's durable request completion records.
pub struct BuildRecords {
    path: PathBuf,
}

impl BuildRecords {
    /// Reads `path` as newline separated `build-record/1` records.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Default location in the ix-build state directory.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".ix/ix-build/state/build-records.jsonl"))
    }
}

impl Adapter for BuildRecords {
    fn source(&self) -> Source {
        Source::Build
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

const BUILD_RECORD_FIELDS: [&str; 10] = [
    "format",
    "event_id",
    "store_id",
    "request_id",
    "at_ms",
    "host",
    "subjects",
    "outcome",
    "ran",
    "failure_code",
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
}

impl HostCapacity {
    /// Reads `path` as newline separated `host-capacity/1` samples.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Default location in the ix-build state directory.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".ix/ix-build/state/host-capacity.jsonl"))
    }
}

impl Adapter for HostCapacity {
    fn source(&self) -> Source {
        Source::Build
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
    fn a_build_record_becomes_an_ended_event_with_head_subjects() {
        let record: BuildRecordLine = serde_json::from_value(serde_json::json!({
            "format": "build-record/1",
            "event_id": "store:request:ended",
            "store_id": "store",
            "request_id": "request",
            "at_ms": 25,
            "host": "host-a",
            "subjects": [{"kind":"ticket","id":"SWM-1","head":"head-a","base":"base-a"}],
            "outcome": "succeeded",
            "ran": true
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
    fn nested_build_subject_fields_are_reported_as_unknown() {
        let line = r#"{"format":"build-record/1","event_id":"s:r:ended","store_id":"s","request_id":"r","at_ms":1,"host":"h","subjects":[{"kind":"ticket","id":"T-1","surprise":true}],"outcome":"succeeded","ran":true}"#;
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
