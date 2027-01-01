// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Adapter for finalized `token-record/2` series (FR-065-AC-17).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::session_cost::{SeriesKey, TokenRecord};
use ix_trace_rs::implements;

use super::super::error::{FactoryError, FactoryErrorCode};
use super::super::event::{NewEvent, Payload, UsageRecorded};
use super::super::log::Refused;
use super::super::model::{HostName, Source, Subject, Ticket, TimeQuality, Timestamp, TokenSeries};
use super::{Adapter, Facts, Unreadable};

/// Reads this host's finalized collector records.
pub struct TokenRecords {
    state_path: PathBuf,
}

impl TokenRecords {
    /// Reads the adjacent `<state stem>.records.jsonl` file; `state_path` identifies the collector.
    #[must_use]
    pub fn new(state_path: PathBuf) -> Self {
        Self { state_path }
    }

    /// Default state file for the team exporter session-cost collector.
    #[must_use]
    pub fn default_state_path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            std::path::Path::new(&home).join(".local/state/ix-team-exporter/session-cost.json")
        })
    }
}

impl Adapter for TokenRecords {
    fn source(&self) -> Source {
        Source::Token
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let records_path = self.state_path.with_extension("records.jsonl");
        if !self.state_path.exists() && !records_path.exists() {
            return Err(Unreadable(format!(
                "neither token state {} nor records {} exists",
                self.state_path.display(),
                records_path.display()
            )));
        }
        let (durable, refused) = read_records(&self.state_path)?;
        let mut records = BTreeMap::new();
        let mut facts = Facts {
            gap: None,
            facts: Vec::new(),
            refused,
        };
        for record in durable {
            match token_event(record.clone()) {
                Ok(_) => insert_latest(&mut records, record),
                Err(error) => facts.refused.push(Refused {
                    line: facts.refused.len() + 1,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        for record in records.into_values() {
            match token_event(record) {
                Ok(event) if since.is_none_or(|since| event.event_time >= Some(since)) => {
                    facts.facts.push(event);
                }
                Ok(_) => {}
                Err(error) => facts.refused.push(super::super::log::Refused {
                    line: facts.facts.len() + facts.refused.len() + 1,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(facts)
    }
}

fn insert_latest(
    records: &mut BTreeMap<(String, SeriesKey, i64), TokenRecord>,
    record: TokenRecord,
) {
    let key = (record.host.clone(), record.series.clone(), record.born);
    if records
        .get(&key)
        .is_none_or(|existing| existing.last_grew < record.last_grew)
    {
        records.insert(key, record);
    }
}

fn read_records(path: &std::path::Path) -> Result<(Vec<TokenRecord>, Vec<Refused>), Unreadable> {
    let records_path = path.with_extension("records.jsonl");
    let text = match std::fs::read_to_string(&records_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()));
        }
        Err(error) => {
            return Err(Unreadable(format!("{}: {error}", records_path.display())));
        }
    };
    let mut records: BTreeMap<(String, SeriesKey, i64), TokenRecord> = BTreeMap::new();
    let mut refused = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let terminated = text.ends_with('\n');
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<TokenRecord>(line) {
            Ok(record) => {
                if let Err(error) = token_event(record.clone()) {
                    refused.push(Refused {
                        line: index + 1,
                        error: error.code,
                        message: error.message,
                    });
                    continue;
                }
                let key = (record.host.clone(), record.series.clone(), record.born);
                if records
                    .get(&key)
                    .is_none_or(|existing| existing.last_grew < record.last_grew)
                {
                    records.insert(key, record);
                }
            }
            Err(error) => {
                if !terminated
                    && index + 1 == lines.len()
                    && serde_json::from_str::<serde_json::Value>(line).is_err()
                {
                    continue;
                }
                let unknown = unknown_token_fields(line);
                refused.push(Refused {
                    line: index + 1,
                    error: if unknown {
                        FactoryErrorCode::UnknownField
                    } else {
                        FactoryErrorCode::Payload
                    },
                    message: error.to_string(),
                });
            }
        }
    }
    Ok((records.into_values().collect(), refused))
}

fn unknown_token_fields(line: &str) -> bool {
    let Some(object) = serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|value| value.as_object().cloned())
    else {
        return false;
    };
    if object
        .keys()
        .any(|field| !TokenRecord::FIELDS.contains(&field.as_str()))
    {
        return true;
    }
    let has_unknown = |value: Option<&serde_json::Value>, fields: &[&str]| {
        value
            .and_then(serde_json::Value::as_object)
            .is_some_and(|object| object.keys().any(|field| !fields.contains(&field.as_str())))
    };
    if has_unknown(
        object.get("series"),
        &["key", "ticket", "role", "model", "harness"],
    ) || has_unknown(
        object.get("counts"),
        &["usage", "calls", "dispatches", "first_call_input"],
    ) {
        return true;
    }
    object
        .get("counts")
        .and_then(|counts| counts.get("usage"))
        .and_then(serde_json::Value::as_object)
        .is_some_and(|usage| {
            usage.keys().any(|field| {
                !["input", "cache_write", "cache_read", "output"].contains(&field.as_str())
            })
        })
}

#[implements("FR-065-AC-17")]
fn token_event(record: TokenRecord) -> Result<NewEvent, FactoryError> {
    if record.format != "token-record/2" {
        return Err(FactoryError::new(
            FactoryErrorCode::Format,
            format!("format {:?} is not token-record/2", record.format),
        )
        .from_source(Source::Token));
    }
    let tickets = if record.tickets.is_empty() && !record.series.ticket.is_empty() {
        vec![record.series.ticket.clone()]
    } else {
        record.tickets.clone()
    };
    if tickets.iter().any(|ticket| ticket != &record.series.ticket) {
        return Err(FactoryError::new(
            FactoryErrorCode::Payload,
            "token record tickets must name the series ticket",
        )
        .from_source(Source::Token));
    }
    let at_ms = record.last_grew.checked_mul(1000).ok_or_else(|| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            "token record time is out of range",
        )
        .from_source(Source::Token)
    })?;
    let at = Timestamp::from_millis(at_ms)?;
    let series = TokenSeries::new(format!(
        "{}:{}:{}:{}:{}:{}",
        record.series.key,
        record.series.ticket,
        record.series.role.as_str(),
        record.series.model,
        record.series.harness.as_str(),
        record.host
    ))?;
    let tickets = tickets
        .iter()
        .map(|ticket| Ticket::new(ticket.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut event = NewEvent::exact(
        &format!("{}:{}:{}", series.as_str(), record.born, record.last_grew),
        at,
        Subject::Host(HostName::new(record.host.clone())?),
        Payload::TokenUsageRecorded(UsageRecorded {
            series,
            role: record.series.role.as_str().to_owned(),
            model: record.series.model,
            input_tokens: record.counts.usage.input,
            output_tokens: record.counts.usage.output,
            tickets: tickets.clone(),
        }),
    )?;
    event.host = Some(HostName::new(record.host)?);
    event.related = tickets.into_iter().map(Subject::Change).collect();
    event.time_quality = TimeQuality::Exact;
    Ok(event)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_cost::{Counts, Harness, Role, SeriesKey, Usage};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-065-AC-17")]
    fn a_token_record_uses_its_series_lifetime_and_host() {
        let event = token_event(TokenRecord {
            format: "token-record/2".to_owned(),
            host: "host-a".to_owned(),
            tickets: vec!["SWM-1".to_owned()],
            series: SeriesKey {
                key: "swm".to_owned(),
                ticket: "SWM-1".to_owned(),
                role: Role::Coder,
                model: "model-x".to_owned(),
                harness: Harness::Codex,
            },
            counts: Counts {
                usage: Usage {
                    input: 11,
                    output: 7,
                    ..Usage::default()
                },
                calls: 3,
                dispatches: 1,
                first_call_input: 11,
            },
            born: 100,
            last_grew: 130,
        })
        .unwrap();

        assert_eq!(
            event.id.as_str(),
            "token:swm:SWM-1:coder:model-x:codex:host-a:100:130"
        );
        assert_eq!(event.host.as_ref().map(HostName::as_str), Some("host-a"));
        assert_eq!(
            event.event_time,
            Some(Timestamp::from_millis(130_000).unwrap())
        );
        assert_eq!(
            event.related,
            [Subject::Change(Ticket::new("SWM-1").unwrap())]
        );

        let other = token_event(TokenRecord {
            format: "token-record/2".to_owned(),
            host: "host-b".to_owned(),
            tickets: vec!["SWM-2".to_owned()],
            series: SeriesKey {
                key: "swm".to_owned(),
                ticket: "SWM-2".to_owned(),
                role: Role::Coder,
                model: "model-x".to_owned(),
                harness: Harness::Codex,
            },
            counts: Counts::default(),
            born: 100,
            last_grew: 130,
        })
        .unwrap();
        assert_ne!(event.id, other.id);
    }

    #[test]
    #[trace("FR-089-AC-1")]
    fn token_record_refuses_an_unknown_field() {
        let line = r#"{"format":"token-record/2","host":"h","tickets":[],"series":{"key":"k","ticket":"","role":"unknown","model":"m","harness":"codex"},"counts":{"usage":{"input":0,"cache_write":0,"cache_read":0,"output":0},"calls":0,"dispatches":0,"first_call_input":0},"born":1,"last_grew":1,"surprise":true}"#;
        assert!(serde_json::from_str::<TokenRecord>(line).is_err());
    }

    #[test]
    #[trace("FR-089-AC-1")]
    fn token_ingest_reports_an_unknown_field_as_a_refusal() {
        let directory = tempfile::tempdir().unwrap();
        let state = directory.path().join("session-cost.json");
        let records_path = state.with_extension("records.jsonl");
        let line = r#"{"format":"token-record/2","host":"h","tickets":[],"series":{"key":"k","ticket":"","role":"unknown","model":"m","harness":"codex"},"counts":{"usage":{"input":0,"cache_write":0,"cache_read":0,"output":0},"calls":0,"dispatches":0,"first_call_input":0},"born":1,"last_grew":1,"surprise":true}"#;
        std::fs::write(records_path, format!("{line}\n")).unwrap();

        let facts = TokenRecords::new(state).read(None).unwrap();
        assert!(facts.facts.is_empty());
        assert_eq!(facts.refused.len(), 1);
        assert_eq!(facts.refused[0].error, FactoryErrorCode::UnknownField);
    }
}
