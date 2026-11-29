// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Rollout compatibility gate for recorded and installed ix-build output.
use std::collections::BTreeSet;
use std::path::Path;

use ix_build::wire::{Code, StatusProjection};
use ix_trace_rs::trace;
use serde_json::Value;

const STATUS: &str = include_str!("fixtures/build-compat/ix-build-0.2.0-status.json");
const CODES: &str = include_str!("fixtures/build-compat/ix-build-0.2.0-codes.json");

// Audit the complete envelope, including fields the additive monitoring projection
// deliberately does not use. A rollout adding any field needs an explicit fixture
// update; shared typed projections alone would silently ignore it.
fn fields(value: &Value, path: &str, out: &mut BTreeSet<String>) {
    let kind = match value {
        Value::Object(_) => "object",
        Value::Array(_) => "array",
        Value::String(_) => "string",
        Value::Number(_) => "number",
        Value::Bool(_) => "boolean",
        Value::Null => "null",
    };
    out.insert(format!("{path}:{kind}"));
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                let key = if path == "/queued_by_owner" { "*" } else { key };
                let next = format!("{path}/{key}");
                fields(value, &next, out);
            }
        }
        Value::Array(array) => {
            for value in array {
                fields(value, &format!("{path}/*"), out);
            }
        }
        _ => {}
    }
}

fn compatibility(status: &str, codes: &str) -> Result<(), String> {
    let baseline: Value = serde_json::from_str(STATUS).map_err(|e| e.to_string())?;
    let candidate: Value = serde_json::from_str(status).map_err(|e| e.to_string())?;
    let mut expected = BTreeSet::new();
    let mut actual = BTreeSet::new();
    fields(&baseline, "", &mut expected);
    fields(&candidate, "", &mut actual);
    let unparsed: Vec<_> = actual.difference(&expected).collect();
    if !unparsed.is_empty() {
        return Err(format!("unparsed producer fields: {unparsed:?}"));
    }
    // Use the producer's declared reader for every retained request/event and metric.
    let decoded: StatusProjection =
        serde_json::from_value(candidate.clone()).map_err(|e| e.to_string())?;
    if decoded.requests.len()
        != candidate["requests"]
            .as_array()
            .ok_or("missing requests")?
            .len()
        || decoded.events.len()
            != candidate["events"]
                .as_array()
                .ok_or("missing events")?
                .len()
    {
        return Err("unparsed producer records".into());
    }
    let codes: Vec<String> = serde_json::from_str(codes).map_err(|e| e.to_string())?;
    if codes.is_empty() {
        return Err("empty failure-code sample".into());
    }
    for code in codes {
        serde_json::from_value::<Code>(Value::String(code)).map_err(|e| e.to_string())?;
    }
    let now = decoded.observed_at_ms.ok_or("missing observation")?;
    // Retention is operational availability, not wire compatibility. Clear only
    // this condition in a validation copy so it cannot bypass record validation.
    let mut validation = candidate;
    validation["pruned_events"] = Value::from(0);
    // System ledger events have been typed above, but are not build attempts:
    // they have no enqueue/lifecycle timestamps to validate as requests.
    validation["events"]
        .as_array_mut()
        .ok_or("missing events")?
        .retain(|event| {
            !event["request_id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":system"))
        });
    let report = ix_board::build_stability::from_status(
        &validation.to_string(),
        &decoded.host.to_lowercase(),
        now,
    );
    if report.reason.is_some()
        || report.last_1h.is_none()
        || report.last_24h.is_none()
        || report.invalid_requests != 0
        || report.invalid_events != 0
        || !report.unknown_code.is_empty()
    {
        return Err(format!(
            "unparsed stability evidence: reason={:?} invalid_requests={} invalid_events={} unknown_code={:?}",
            report.reason, report.invalid_requests, report.invalid_events, report.unknown_code
        ));
    }
    Ok(())
}

#[test]
#[trace("FR-051-AC-1", "FR-051-AC-5")]
fn recorded_ix_build_status_and_codes_are_compatible() {
    compatibility(STATUS, CODES).unwrap();
}

#[test]
#[trace("FR-051-AC-5")]
fn compatibility_gate_rejects_unparsed_fields_and_failure_codes() {
    let mut value: Value = serde_json::from_str(STATUS).unwrap();
    value["requests"][0]["unparsed_future_field"] = Value::Bool(true);
    assert!(
        compatibility(&value.to_string(), CODES)
            .unwrap_err()
            .contains("unparsed_future_field")
    );
    assert!(compatibility(STATUS, r#"["IB_UNKNOWN_FUTURE"]"#).is_err());
    value = serde_json::from_str(STATUS).unwrap();
    value["requests"][0]["queued_at_ms"] = Value::String("invalid".into());
    assert!(compatibility(&value.to_string(), CODES).is_err());
    value = serde_json::from_str(STATUS).unwrap();
    value["schema_version"] = Value::from(0);
    assert!(compatibility(&value.to_string(), CODES).is_err());
    value = serde_json::from_str(STATUS).unwrap();
    value["requests"][0]["finished_at_ms"] = Value::from(u64::MAX);
    assert!(compatibility(&value.to_string(), CODES).is_err());
    value = serde_json::from_str(STATUS).unwrap();
    value["capacity_units"] = Value::String("invalid".into());
    assert!(
        compatibility(&value.to_string(), CODES)
            .unwrap_err()
            .contains("capacity_units:string")
    );
    value = serde_json::from_str(STATUS).unwrap();
    value["requests"][0]["lifecycle_state"] = Value::String("invalid".into());
    assert!(compatibility(&value.to_string(), CODES).is_err());
}

#[test]
#[ignore = "rollout gate: set IX_BOARD_BUILD_STATUS and IX_BOARD_BUILD_CODES to captured installed output"]
#[trace("FR-051-AC-1", "FR-051-AC-5")]
fn installed_ix_build_status_and_codes_are_compatible() {
    let read = |name| {
        let path = std::env::var_os(name).expect("set the documented capture path");
        std::fs::read_to_string(Path::new(&path)).expect("read installed output")
    };
    compatibility(
        &read("IX_BOARD_BUILD_STATUS"),
        &read("IX_BOARD_BUILD_CODES"),
    )
    .unwrap();
}
