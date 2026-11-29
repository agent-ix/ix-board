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

fn compatibility(status: &str, codes: &str) -> Result<Vec<String>, String> {
    let prepared = ix_board::build_input::prepare_status(status).map_err(|e| e.to_string())?;
    eprintln!(
        "unknown_fields: {} ignored={:?}",
        prepared.ignored_fields.len(),
        prepared.ignored_fields
    );
    let mut candidate = prepared.value;
    // Unknown code vocabulary remains diagnostic, just as in production.
    for name in ["requests", "events"] {
        if let Some(rows) = candidate[name].as_array_mut() {
            for row in rows {
                if let Some(raw) = row["code"].as_str()
                    && serde_json::from_value::<Code>(Value::String(raw.to_owned())).is_err()
                {
                    eprintln!("unknown_code: {raw}");
                    row.as_object_mut().ok_or("invalid record")?.remove("code");
                }
            }
        }
    }

    // Use the producer's declared reader for retained requests and events.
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
        if serde_json::from_value::<Code>(Value::String(code.clone())).is_err() {
            eprintln!("unknown_code: {code}");
        }
    }
    let now = decoded.observed_at_ms.ok_or("missing observation")?;
    if decoded.host.is_empty() {
        return Err("missing host".into());
    }
    let policy = ix_board::fleet::activity::Policy::default();
    // Even an empty/nonmatching owner selection decodes every attributed record.
    ix_board::fleet::activity::parse_builds(status, "", &policy, now / 1000)?;
    let mut owners = BTreeSet::new();
    for request in candidate["requests"].as_array().ok_or("missing requests")? {
        let owner = request["owner"].as_str().ok_or("missing owner")?;
        if request["class"].as_str().is_none_or(str::is_empty) {
            return Err("missing class".into());
        }

        owners.insert(owner);
    }
    for owner in owners {
        ix_board::fleet::activity::parse_builds(status, owner, &policy, now / 1000)?;
    }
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
    Ok(prepared.ignored_fields)
}

#[test]
#[trace("FR-051-AC-1", "FR-051-AC-5")]
fn recorded_ix_build_status_and_codes_are_compatible() {
    compatibility(STATUS, CODES).unwrap();
}

#[test]
#[trace("FR-051-AC-5")]
fn compatibility_gate_reports_ignored_fields_and_rejects_invalid_consumed_fields() {
    let mut value: Value = serde_json::from_str(STATUS).unwrap();
    value["requests"][0]["unparsed_future_field"] = Value::Bool(true);
    assert!(
        compatibility(&value.to_string(), CODES)
            .unwrap()
            .contains(&"/requests/0/unparsed_future_field".to_owned())
    );
    assert!(compatibility(STATUS, r#"["IB_UNKNOWN_FUTURE"]"#).is_ok());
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
    value["observed_at_ms"] = Value::String("invalid".into());
    assert!(
        compatibility(&value.to_string(), CODES)
            .unwrap_err()
            .contains("invalid type")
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

#[test]
#[trace("FR-051-AC-1", "FR-051-AC-5")]
fn released_v0311_status_and_queue_hold_are_compatible() {
    for status in [
        include_str!("fixtures/build-compat/ix-build-v0.3.11-status.json"),
        include_str!("fixtures/build-compat/ix-build-v0.3.11-hold.json"),
    ] {
        let ignored = compatibility(status, CODES).unwrap();
        assert!(ignored.contains(&"/policy_file/path".to_owned()));
        assert!(ignored.contains(&"/queue_hold_age_ms".to_owned()));
    }
}

#[test]
#[trace("FR-051-AC-5", "FR-034-AC-25")]
fn numeric_strings_and_opaque_future_records_do_not_change_evidence() {
    compatibility(STATUS, CODES).unwrap();
    let mut value: Value = serde_json::from_str(STATUS).unwrap();
    for row in value["requests"].as_array_mut().unwrap() {
        for key in [
            "position",
            "queued_at_ms",
            "priority",
            "queue_depth_at_enqueue",
        ] {
            if row[key].is_number() {
                row[key] = Value::String(row[key].to_string());
            }
        }
        row["lease_record"] = serde_json::json!({"future": {"anything": [true, "x"]}});
    }
    value["queue_hold"] = serde_json::json!({"id": 123, "age_ms": "42", "future": true});
    value["policy_file"] = serde_json::json!({"future": true});
    let ignored = compatibility(&value.to_string(), CODES).unwrap();
    assert!(!ignored.is_empty());
    assert!(ignored.contains(&"/requests/0/lease_record/future/anything".to_owned()));
}

#[test]
#[trace("FR-051-AC-5")]
fn consumed_identity_and_observation_cannot_disappear_or_change_type() {
    for key in [
        "host",
        "observed_at_ms",
        "requests",
        "events",
        "schema_version",
    ] {
        let mut value: Value = serde_json::from_str(STATUS).unwrap();
        value.as_object_mut().unwrap().remove(key);
        assert!(
            compatibility(&value.to_string(), CODES).is_err(),
            "missing {key}"
        );
        value = serde_json::from_str(STATUS).unwrap();
        value[key] = Value::Bool(true);
        assert!(
            compatibility(&value.to_string(), CODES).is_err(),
            "wrong type {key}"
        );
    }
    for key in ["request_id", "owner", "class", "lifecycle_state"] {
        for replacement in [None, Some(Value::Bool(true))] {
            let mut value: Value = serde_json::from_str(STATUS).unwrap();
            let row = value["requests"][0].as_object_mut().unwrap();
            row.remove(key);
            if let Some(replacement) = replacement {
                row.insert(key.into(), replacement);
            }
            assert!(compatibility(&value.to_string(), CODES).is_err());
        }
    }
}
