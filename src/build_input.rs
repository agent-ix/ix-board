// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Compatibility adapter before the producer-owned monitoring projections.
//!
//! This is the consumer's selection of fields, not a second wire model. Unused
//! lease, hold, policy and telemetry subtrees are opaque across producer releases.
use ix_trace_rs::implements;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const STATUS: &[&str] = &[
    "schema_version",
    "observed_at_ms",
    "pruned_events",
    "store_id",
    "host",
    "requests",
    "events",
];
const REQUEST: &[&str] = &[
    "owner",
    "request_id",
    "class",
    "priority",
    "state",
    "reason",
    "exit_code",
    "signal",
    "memory_needed_bytes",
    "memory_free_budget_bytes",
    "enqueued_at_ms",
    "started_at_ms",
    "ended_at_ms",
    "wait_ms",
    "code",
    "message",
    "limit_key",
    "limit_value",
    "measured_value",
    "measured_what",
    "killed",
    "lifecycle_state",
    "queue_depth_at_enqueue",
    "position",
    "queued_at_ms",
    "admitted_at_ms",
    "running_at_ms",
    "finished_at_ms",
    "queued_seconds",
    "admitted_seconds",
    "running_seconds",
    "blocked_reasons",
    "requested_jobs",
    "granted_jobs",
    "requested_memory_bytes",
    "granted_memory_bytes",
    "requested_memory_reservation_bytes",
    "granted_memory_reservation_bytes",
];
const EVENT: &[&str] = &["correction", "event_id", "observed_at_ms", "kind"];
const BLOCK: &[&str] = &["reason", "value", "limit", "seconds"];
const NUMERIC: &[&str] = &[
    "schema_version",
    "observed_at_ms",
    "pruned_events",
    "priority",
    "exit_code",
    "signal",
    "memory_needed_bytes",
    "memory_free_budget_bytes",
    "enqueued_at_ms",
    "started_at_ms",
    "ended_at_ms",
    "wait_ms",
    "queue_depth_at_enqueue",
    "position",
    "queued_at_ms",
    "admitted_at_ms",
    "running_at_ms",
    "finished_at_ms",
    "queued_seconds",
    "admitted_seconds",
    "running_seconds",
    "requested_jobs",
    "granted_jobs",
    "requested_memory_bytes",
    "granted_memory_bytes",
    "requested_memory_reservation_bytes",
    "granted_memory_reservation_bytes",
    "value",
    "limit",
    "seconds",
];

/// Prepared producer document plus the paths ignored by both monitoring readers.
pub struct PreparedStatus {
    /// Input for the producer-owned projections; consumed fields retain type checking.
    pub value: Value,
    /// One entry per ignored member, including nested members of opaque records.
    pub ignored_fields: Vec<String>,
}
impl PreparedStatus {
    /// Count distinct ignored field shapes per record type, independent of row count.
    #[implements("FR-034-AC-25")]
    pub fn ignored_counts(&self) -> BTreeMap<String, usize> {
        let mut records: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for path in &self.ignored_fields {
            let parts: Vec<_> = path.split('/').filter(|part| !part.is_empty()).collect();
            let record = match parts.first().copied() {
                Some("requests") if parts.len() > 2 => "request",
                Some("events") if parts.len() > 2 => "event",
                _ => "status",
            };
            let shape = parts
                .iter()
                .map(|part| {
                    if part.parse::<usize>().is_ok() {
                        "*"
                    } else {
                        part
                    }
                })
                .collect::<Vec<_>>()
                .join("/");
            records.entry(record.to_owned()).or_default().insert(shape);
        }
        records
            .into_iter()
            .map(|(record, fields)| (record, fields.len()))
            .collect()
    }
}

fn ignored(value: &Value, path: &str, paths: &mut Vec<String>) {
    paths.push(path.to_owned());
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                ignored(value, &format!("{path}/{key}"), paths);
            }
        }
        Value::Array(array) => {
            for (index, value) in array.iter().enumerate() {
                if value.is_object() || value.is_array() {
                    ignored(value, &format!("{path}/{index}"), paths);
                }
            }
        }
        _ => {}
    }
}

fn select(value: &mut Value, fields: &[&str], extra: &[&str], path: &str, paths: &mut Vec<String>) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    object.retain(|key, value| {
        if !fields.contains(&key.as_str()) && !extra.contains(&key.as_str()) {
            ignored(value, &format!("{path}/{key}"), paths);
            return false;
        }
        if NUMERIC.contains(&key.as_str()) {
            if let Value::String(text) = value
                && let Ok(Value::Number(number)) = serde_json::from_str::<Value>(text)
            {
                *value = Value::Number(number);
            }
        } else if matches!(key.as_str(), "request_id" | "event_id") && value.is_number() {
            *value = Value::String(value.to_string());
        }
        true
    });
}

/// Ignore additive producer fields and normalize numeric spellings before shared decoding.
/// Malformed consumed values remain unchanged so the typed reader rejects them.
#[implements("FR-051-AC-5", "FR-034-AC-25")]
pub fn prepare_status(text: &str) -> Result<PreparedStatus, serde_json::Error> {
    prepare(text, &[])
}

#[implements("FR-062-AC-2", "FR-034-AC-25")]
pub(crate) fn prepare(
    text: &str,
    request_fields: &[&str],
) -> Result<PreparedStatus, serde_json::Error> {
    Ok(prepare_value(serde_json::from_str(text)?, request_fields))
}

pub(crate) fn prepare_value(mut value: Value, request_fields: &[&str]) -> PreparedStatus {
    let mut ignored_fields = Vec::new();
    select(&mut value, STATUS, &[], "", &mut ignored_fields);
    for name in ["requests", "events"] {
        if let Some(rows) = value.get_mut(name).and_then(Value::as_array_mut) {
            for (index, row) in rows.iter_mut().enumerate() {
                let path = format!("/{name}/{index}");
                select(
                    row,
                    REQUEST,
                    if name == "events" {
                        EVENT
                    } else {
                        request_fields
                    },
                    &path,
                    &mut ignored_fields,
                );
                if let Some(blocks) = row.get_mut("blocked_reasons").and_then(Value::as_array_mut) {
                    for (index, block) in blocks.iter_mut().enumerate() {
                        select(
                            block,
                            BLOCK,
                            &[],
                            &format!("{path}/blocked_reasons/{index}"),
                            &mut ignored_fields,
                        );
                    }
                }
            }
        }
    }
    PreparedStatus {
        value,
        ignored_fields,
    }
}
