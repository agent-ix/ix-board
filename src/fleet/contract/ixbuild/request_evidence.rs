// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exact queued-wait evidence, decoded before compatibility normalization.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RequestPhase {
    Queued,
    Admitted,
    Running,
    Terminal {
        state: String,
        finished_at_ms: i64,
        event_sequence: Option<u64>,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RequestObservation {
    pub(crate) host: String,
    pub(crate) store_id: String,
    pub(crate) owner: String,
    pub(crate) ticket: String,
    pub(crate) request_id: String,
    pub(crate) observed_at_ms: i64,
    pub(crate) next_event_sequence: u64,
    pub(crate) queued_at_ms: i64,
    pub(crate) admitted_at_ms: Option<i64>,
    pub(crate) running_at_ms: Option<i64>,
    pub(crate) phase: RequestPhase,
}

struct StatusCut<'a> {
    host: &'a str,
    store_id: &'a str,
    observed_at_ms: i64,
    next_event_sequence: u64,
}

pub(super) fn observations(value: &Value) -> Option<Vec<Option<RequestObservation>>> {
    let cut = StatusCut {
        host: word(&value["host"])?,
        store_id: word(&value["store_id"])?,
        observed_at_ms: positive_time(&value["observed_at_ms"])?,
        next_event_sequence: value["next_event_sequence"].as_u64().filter(|n| *n > 0)?,
    };
    if value["schema_version"].as_u64() != Some(1) {
        return None;
    }
    let rows = value["requests"].as_array()?;
    let mut counts = BTreeMap::new();
    for id in rows.iter().filter_map(|row| word(&row["request_id"])) {
        *counts.entry(id).or_insert(0usize) += 1;
    }
    let mut terminal_events: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for event in value["events"].as_array().into_iter().flatten() {
        if terminal_state(&event["lifecycle_state"]).is_some()
            && let Some(id) = word(&event["request_id"])
        {
            terminal_events.entry(id).or_default().push(event);
        }
    }
    Some(
        rows.iter()
            .map(|row| {
                let id = word(&row["request_id"])?;
                if counts.get(id) != Some(&1) {
                    return None;
                }
                observe(
                    row,
                    &cut,
                    terminal_events.get(id).map_or(&[], Vec::as_slice),
                )
            })
            .collect(),
    )
}

fn word(value: &Value) -> Option<&str> {
    value.as_str().filter(|value| {
        !value.is_empty() && !value.chars().any(|c| c.is_whitespace() || c.is_control())
    })
}

fn positive_time(value: &Value) -> Option<i64> {
    value.as_i64().filter(|timestamp| *timestamp > 0)
}

fn explicit_time(row: &Value, key: &str) -> Option<Option<i64>> {
    let value = row.get(key)?;
    if value.is_null() {
        return Some(None);
    }
    positive_time(value).map(Some)
}

fn terminal_state(value: &Value) -> Option<&str> {
    value.as_str().filter(|state| {
        matches!(
            *state,
            "succeeded" | "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost"
        )
    })
}

fn observe(row: &Value, cut: &StatusCut<'_>, events: &[&Value]) -> Option<RequestObservation> {
    let request_id = word(&row["request_id"])?;
    let owner = word(&row["owner"])?;
    let ticket =
        word(&row["ticket"]).filter(|ticket| crate::work_scope::is_ticket_identifier(ticket))?;
    let queued = positive_time(&row["queued_at_ms"])?;
    let admitted = explicit_time(row, "admitted_at_ms")?;
    let running = explicit_time(row, "running_at_ms")?;
    let finished = explicit_time(row, "finished_at_ms")?;
    let times = [
        Some(queued),
        admitted,
        running,
        finished,
        Some(cut.observed_at_ms),
    ]
    .into_iter()
    .flatten();
    if !times.is_sorted() {
        return None;
    }
    let phase = match (
        row["lifecycle_state"].as_str()?,
        admitted,
        running,
        finished,
    ) {
        ("queued", None, None, None) => RequestPhase::Queued,
        ("admitted", Some(_), None, None) => RequestPhase::Admitted,
        ("running", _, Some(_), None) => RequestPhase::Running,
        (_, _, running, Some(finished_at_ms)) => {
            let state = terminal_state(&row["lifecycle_state"])?;
            if state == "succeeded" && running.is_none() {
                return None;
            }
            let event_sequence = terminal_event(row, cut, events, finished_at_ms);
            RequestPhase::Terminal {
                state: state.into(),
                finished_at_ms,
                event_sequence,
            }
        }
        _ => return None,
    };
    Some(RequestObservation {
        host: cut.host.into(),
        store_id: cut.store_id.into(),
        owner: owner.into(),
        ticket: ticket.into(),
        request_id: request_id.into(),
        observed_at_ms: cut.observed_at_ms,
        next_event_sequence: cut.next_event_sequence,
        queued_at_ms: queued,
        admitted_at_ms: admitted,
        running_at_ms: running,
        phase,
    })
}

fn terminal_event(
    row: &Value,
    cut: &StatusCut<'_>,
    events: &[&Value],
    finished_at_ms: i64,
) -> Option<u64> {
    let prefix = format!("{}:e", cut.store_id);
    let candidates: Option<BTreeMap<_, _>> = events
        .iter()
        .map(|event| {
            let suffix = event["event_id"].as_str()?.strip_prefix(&prefix)?;
            let sequence = suffix.parse::<u64>().ok().filter(|sequence| {
                (1..cut.next_event_sequence).contains(sequence) && sequence.to_string() == suffix
            })?;
            Some((sequence, *event))
        })
        .collect();
    let candidates = candidates?;
    if candidates.len() != events.len() {
        return None;
    }
    let (sequence, event) = candidates.last_key_value()?;
    let kind_matches = match row["lifecycle_state"].as_str()? {
        "refused" => event["kind"] == "refused" && event["correction"] == false,
        _ => event["kind"] == "transition",
    };
    let same_projection = [
        "owner",
        "ticket",
        "request_id",
        "lifecycle_state",
        "queued_at_ms",
        "admitted_at_ms",
        "running_at_ms",
        "finished_at_ms",
    ]
    .into_iter()
    .all(|field| event.get(field) == row.get(field));
    (kind_matches
        && same_projection
        && event["schema_version"].as_u64() == Some(1)
        && event["host"] == cut.host
        && event["observed_at_ms"].as_i64() == Some(finished_at_ms)
        && event["correction"].is_boolean())
    .then_some(*sequence)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(phase: &str) -> Value {
        json!({
            "request_id":"opaque-request", "owner":"titan:scope:lead", "ticket":"SWM-1389",
            "queued_at_ms":10, "admitted_at_ms":null, "running_at_ms":null, "finished_at_ms":null,
            "lifecycle_state":phase,
        })
    }

    fn status(row: &Value, event: Option<&Value>) -> Value {
        json!({
            "schema_version":1, "host":"titan", "store_id":"source-a", "observed_at_ms":30,
            "next_event_sequence":5, "requests":[row], "events":event.into_iter().collect::<Vec<_>>()
        })
    }

    fn terminal(row: &Value) -> Value {
        let mut event = row.clone();
        event["kind"] = if row["lifecycle_state"] == "refused" {
            json!("refused")
        } else {
            json!("transition")
        };
        event["host"] = json!("titan");
        event["schema_version"] = json!(1);
        event["event_id"] = json!("source-a:e4");
        event["observed_at_ms"] = row["finished_at_ms"].clone();
        event["correction"] = json!(false);
        event
    }

    fn read(snapshot: &Value) -> Option<RequestObservation> {
        observations(snapshot)?.into_iter().next().flatten()
    }

    #[test]
    fn request_wait_accepts_exact_queued_admitted_and_running_snapshots() {
        let mut row = request("queued");
        let queued = read(&status(&row, None)).unwrap();
        assert_eq!(queued.phase, RequestPhase::Queued);
        assert_eq!(queued.request_id, "opaque-request");
        assert_eq!(queued.next_event_sequence, 5);
        assert_eq!((queued.admitted_at_ms, queued.running_at_ms), (None, None));

        row["lifecycle_state"] = json!("admitted");
        row["admitted_at_ms"] = json!(20);
        let admitted = read(&status(&row, None)).unwrap();
        assert_eq!(admitted.phase, RequestPhase::Admitted);
        assert_eq!(
            (admitted.admitted_at_ms, admitted.running_at_ms),
            (Some(20), None)
        );

        row["lifecycle_state"] = json!("running");
        row["running_at_ms"] = json!(22);
        let running = read(&status(&row, None)).unwrap();
        assert_eq!(running.phase, RequestPhase::Running);
        assert_eq!(
            (running.admitted_at_ms, running.running_at_ms),
            (Some(20), Some(22))
        );
    }

    #[test]
    fn request_wait_denies_compatibility_coercion_and_ambiguous_raw_identity() {
        let row = request("queued");
        let mut repeated = status(&row, None);
        let mut other_owner = row.clone();
        other_owner["owner"] = json!("titan:foreign:lead");
        repeated["requests"]
            .as_array_mut()
            .unwrap()
            .push(other_owner);
        assert!(read(&repeated).is_none());
        for (field, value) in [
            ("request_id", json!(42)),
            ("admitted_at_ms", json!("20")),
            ("running_at_ms", json!(15)),
            ("queued_at_ms", json!("10")),
            ("finished_at_ms", json!(15)),
        ] {
            let mut malformed = row.clone();
            malformed[field] = value;
            assert!(read(&status(&malformed, None)).is_none(), "{field}");
        }
        let mut incomplete = row;
        incomplete.as_object_mut().unwrap().remove("admitted_at_ms");
        incomplete["started_at_ms"] = json!(20);
        assert!(read(&status(&incomplete, None)).is_none());
    }

    #[test]
    fn request_wait_requires_exact_terminal_event_even_when_never_admitted() {
        let mut row = request("refused");
        row["finished_at_ms"] = json!(25);
        let event = terminal(&row);
        let finished = read(&status(&row, Some(&event))).unwrap();
        assert_eq!(finished.admitted_at_ms, None);
        assert_eq!(finished.running_at_ms, None);
        assert_eq!(
            finished.phase,
            RequestPhase::Terminal {
                state: "refused".into(),
                finished_at_ms: 25,
                event_sequence: Some(4),
            }
        );
        for (field, value) in [
            ("event_id", json!("source-b:e4")),
            ("ticket", json!("SWM-1388")),
            ("owner", json!("titan:foreign:lead")),
            ("host", json!("foreign")),
            ("observed_at_ms", json!(26)),
        ] {
            let mut foreign = event.clone();
            foreign[field] = value;
            assert!(
                matches!(
                    read(&status(&row, Some(&foreign))).unwrap().phase,
                    RequestPhase::Terminal {
                        event_sequence: None,
                        ..
                    }
                ),
                "{field}"
            );
        }
        assert!(matches!(
            read(&status(&row, None)).unwrap().phase,
            RequestPhase::Terminal {
                event_sequence: None,
                ..
            }
        ));
    }

    #[test]
    fn request_wait_accepts_producer_refusals_only_for_an_exact_accepted_row() {
        let mut row = request("refused");
        row["state"] = json!("failed");
        row["finished_at_ms"] = json!(25);
        for admitted in [Value::Null, json!(22)] {
            row["admitted_at_ms"] = admitted;
            let refused = terminal(&row);
            assert_eq!(refused["kind"], "refused");
            assert!(matches!(
                read(&status(&row, Some(&refused))).unwrap().phase,
                RequestPhase::Terminal {
                    event_sequence: Some(4),
                    ..
                }
            ));
            let mut pre_acceptance = status(&row, Some(&refused));
            pre_acceptance["requests"] = json!([]);
            pre_acceptance["events"][0]["queued_at_ms"] = Value::Null;
            assert!(read(&pre_acceptance).is_none());
            pre_acceptance["requests"] = json!([row]);
            assert!(matches!(
                read(&pre_acceptance).unwrap().phase,
                RequestPhase::Terminal {
                    event_sequence: None,
                    ..
                }
            ));

            let mut conflicting = status(&row, Some(&refused));
            let mut later = refused;
            later["event_id"] = json!("source-a:e5");
            later["kind"] = json!("transition");
            conflicting["next_event_sequence"] = json!(6);
            conflicting["events"].as_array_mut().unwrap().push(later);
            assert!(matches!(
                read(&conflicting).unwrap().phase,
                RequestPhase::Terminal {
                    event_sequence: None,
                    ..
                }
            ));
        }
        row["lifecycle_state"] = json!("failed");
        let mut conflicting = terminal(&row);
        conflicting["kind"] = json!("refused");
        assert!(matches!(
            read(&status(&row, Some(&conflicting))).unwrap().phase,
            RequestPhase::Terminal {
                event_sequence: None,
                ..
            }
        ));
    }
}
