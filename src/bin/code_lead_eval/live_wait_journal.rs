// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read the historical Board records named by a C4 terminal watcher attempt.

use std::{ops::RangeInclusive, time::Duration};

use redis::streams::{StreamId, StreamRangeReply};
use relay_core::config::{CoreFlags, load_core};
use relay_work_wire::Binding;
use serde_json::{Value, json};

use super::super::{c1::wire, live_history::parse_time};

const MAX_ROWS: usize = 256;
const IO_TIMEOUT: Duration = Duration::from_secs(2);
// Project producer timestamps onto the stream clock using the accepted Stop's own
// ID. Include the observed delay between preparing and appending journal rows.
const APPEND_SLACK_MS: i64 = 2_000;

pub(super) fn read(
    program: &str,
    binding: &Binding,
    scope_at: i64,
    ticket: &str,
    wake: &Value,
    completed_rollout: &str,
) -> Result<Value, String> {
    let key = WaitKey::new(program, binding, scope_at, ticket, wake)?;
    let native_window = native_window(completed_rollout, key.stop_at)?;
    let (prefix, mut connection) = connect()?;
    let stops = range(
        &mut connection,
        &format!(
            "{prefix}board:halt:events:v1:{}",
            program.to_ascii_lowercase()
        ),
        &native_window,
        key.stream_offset,
    )?;
    let registered = key.registration_from..=key.stop_at;
    let observations = range(
        &mut connection,
        &format!("{prefix}board:lead:events:v1:{program}"),
        &registered,
        key.stream_offset,
    )?;
    let halts = key.stop_rows(stops, &native_window)?;
    let observations = key.registration_rows(observations)?;
    Ok(json!({"program": program, "halt_declarations": halts, "observations": observations}))
}

/// Read the original computed Stop named by an enforcing queued registration.
/// The stream read is bounded to the closed native waiting turn.
pub(super) fn read_queued_stop(
    program: &str,
    binding: &Binding,
    scope_at: i64,
    ticket: &str,
    wake: &Value,
    completed_rollout: &str,
) -> Result<(Value, String, i64), String> {
    let stop = &wake["accepted_stop"];
    let stop_id = stop["stream_id"]
        .as_str()
        .ok_or("queued watcher has no original Stop stream ID")?;
    let stop_at = stop["observed_at_ms"]
        .as_i64()
        .ok_or("queued watcher has no original Stop time")?;
    let (ms, sequence) = stop_id
        .split_once('-')
        .ok_or("invalid queued Stop stream ID")?;
    let ms = ms
        .parse::<i64>()
        .ok()
        .filter(|ms| *ms > 0 && sequence.parse::<u64>().is_ok())
        .ok_or("invalid queued Stop stream ID")?;
    let window = native_window(completed_rollout, stop_at)?;
    let (prefix, mut connection) = connect()?;
    let rows = range(
        &mut connection,
        &format!(
            "{prefix}board:halt:events:v1:{}",
            program.to_ascii_lowercase()
        ),
        &window,
        ms - stop_at,
    )?;
    let mut scoped = Vec::new();
    for row in rows {
        let data = record(&row)?;
        if data["v"] == 1
            && data["program"] == program
            && data["lane"] == binding.address
            && data["session"] == binding.session
            && data.get("child") == Some(&Value::Null)
            && data["observed_ms"]
                .as_i64()
                .is_some_and(|at| window.contains(&at))
        {
            scoped.push(json!({"id":row.id,"data":data}));
        }
    }
    let exact = scoped
        .iter()
        .find(|row| row["id"] == stop_id)
        .ok_or("original queued Stop is absent from the scoped Board journal")?;
    let event = &exact["data"]["event"];
    let attempt = exact["data"]["attempt"]
        .as_str()
        .filter(|attempt| !attempt.is_empty())
        .ok_or("queued Stop has no exact attempt identity")?;
    let assignment = &event["facts"]["assignment"];
    let source = event["facts"]["source_evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|entry| {
            let evidence = &entry["source_evidence"];
            let registry = &evidence["registry"];
            let codex = &registry["codex"];
            entry["ticket"] == ticket
                && evidence["kind"] == "wake"
                && evidence["verified"] == true
                && evidence["job"]["id"] == wake["job"]
                && registry["available"] == true
                && registry["requested_id"] == wake["wake"]
                && codex["matches"] == true
                && codex["recipient"] == wake["recipient"]
                && codex["attempt_sha256"] == wake["attempt_sha256"]
                && codex["scope_set_at_ms"] == scope_at
                && codex["queued_at_ms"] == wake["request"]["queued_at_ms"]
                && codex["running_at_ms"].is_null()
        });
    if exact["data"]["observed_ms"] != stop_at
        || event["decision_point"] != "stop_legitimacy"
        || event["stage"] != "computed"
        || event["answer"] != "allow"
        || assignment["since_ms"] != scope_at
        || !assignment["tickets"]
            .as_object()
            .is_some_and(|tickets| tickets.contains_key(ticket))
        || !source
    {
        return Err(
            "original Board Stop has no verified queued wake and assignment authority".into(),
        );
    }
    let declarations = scoped
        .iter()
        .filter(|row| {
            let data = &row["data"];
            let event = &data["event"];
            let declaration = &event["declaration"];
            data["attempt"] == attempt
                && event["outcome"] == "accepted"
                && declaration["state"] == "waiting"
                && declaration["ticket"] == ticket
                && declaration["job"] == wake["job"]
                && declaration["wake"] == wake["wake"]
        })
        .count();
    let another_stop = scoped.iter().any(|row| {
        let data = &row["data"];
        let event = &data["event"];
        row["id"] != stop_id
            && event["decision_point"] == "stop_legitimacy"
            && event["stage"] == "computed"
            && (data["attempt"] == attempt || event["facts"]["assignment"]["since_ms"] == scope_at)
    });
    if declarations != 1 || another_stop {
        return Err("queued native turn has missing or competing Stop declaration evidence".into());
    }
    let attempt = attempt.to_owned();
    Ok((
        json!({"program":program,"halt_declarations":scoped}),
        attempt,
        *window.end(),
    ))
}

fn connect() -> Result<(String, redis::Connection), String> {
    let settings = load_core(CoreFlags::default())
        .map_err(|_| "historical Board journal configuration unavailable")?;
    let client = redis::Client::open(settings.url.value.as_str())
        .map_err(|_| "historical Board journal client unavailable")?;
    let mut connection = client
        .get_connection_with_timeout(IO_TIMEOUT)
        .map_err(|_| "historical Board journal connection unavailable")?;
    connection
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|_| "historical Board journal read timeout unavailable")?;
    connection
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|_| "historical Board journal write timeout unavailable")?;
    Ok((settings.prefix.value, connection))
}

/// The disposable fixture runs its native role and private Redis on the same host.
/// Reject unsuccessful or waiting Stop evidence in the original submission turn.
pub(super) fn verify_no_wait_stop(
    program: &str,
    binding: &Binding,
    window: RangeInclusive<i64>,
) -> Result<(), String> {
    let (prefix, mut connection) = connect()?;
    let stops = range(
        &mut connection,
        &format!(
            "{prefix}board:halt:events:v1:{}",
            program.to_ascii_lowercase()
        ),
        &window,
        0,
    )?;
    for row in stops {
        let data = record(&row)?;
        if data["program"] != program
            || data["lane"] != binding.address
            || data["session"] != binding.session
            || data.get("child") != Some(&Value::Null)
        {
            continue;
        }
        let at = data["observed_ms"]
            .as_i64()
            .ok_or("native Stop journal has no producer time")?;
        if !window.contains(&at) {
            continue;
        }
        let event = &data["event"];
        if event["declaration"]["state"] == "waiting"
            || matches!(
                event["outcome"].as_str(),
                Some("missing" | "malformed" | "refused")
            )
            || (event["decision_point"] == "stop_legitimacy" && event["answer"] != "allow")
        {
            return Err(
                "original native submission turn contains a waiting or refused Stop".into(),
            );
        }
    }
    Ok(())
}

struct WaitKey<'a> {
    program: &'a str,
    binding: &'a Binding,
    scope_at: i64,
    ticket: &'a str,
    wake: &'a Value,
    recipient: Value,
    stop_id: &'a str,
    stop_at: i64,
    registration_from: i64,
    stream_offset: i64,
}

impl<'a> WaitKey<'a> {
    fn new(
        program: &'a str,
        binding: &'a Binding,
        scope_at: i64,
        ticket: &'a str,
        wake: &'a Value,
    ) -> Result<Self, String> {
        let stop = &wake["accepted_stop"];
        let stop_id = stop["stream_id"]
            .as_str()
            .ok_or("terminal watcher has no accepted Stop stream ID")?;
        let (millis, sequence) = stop_id
            .split_once('-')
            .ok_or("accepted Stop has a malformed stream ID")?;
        let millis = millis
            .parse::<i64>()
            .ok()
            .filter(|millis| *millis > 0 && sequence.parse::<u64>().is_ok())
            .ok_or("accepted Stop has a malformed stream ID")?;
        let stop_at = stop["observed_at_ms"]
            .as_i64()
            .filter(|at| *at > 0)
            .ok_or("accepted Stop has no positive producer timestamp")?;
        let request = &wake["request"];
        let registration_from = request[if wire::v2(wake) {
            "queued_at_ms"
        } else {
            "running_at_ms"
        }]
        .as_i64()
        .filter(|at| (1..=stop_at).contains(at))
        .ok_or("terminal watcher has no valid pre-Stop provider timestamp")?;
        let recipient = serde_json::to_value(binding)
            .map_err(|_| "cannot encode the verified native binding")?;
        if wake["recipient"] != recipient
            || request["program"] != program
            || request["lane"] != binding.address
            || request["ticket"] != ticket
            || request["scope_set_at_ms"] != scope_at
        {
            return Err("terminal watcher does not match the exact native assignment".into());
        }
        Ok(Self {
            program,
            binding,
            scope_at,
            ticket,
            wake,
            recipient,
            stop_id,
            stop_at,
            registration_from,
            stream_offset: millis - stop_at,
        })
    }

    fn stop_rows(
        &self,
        rows: Vec<StreamId>,
        window: &RangeInclusive<i64>,
    ) -> Result<Vec<Value>, String> {
        let mut stops = Vec::new();
        let mut found = false;
        for row in rows.into_iter().rev() {
            let data = record(&row)?;
            let exact_scope = data["v"] == 1
                && data["program"] == self.program
                && data["lane"] == self.binding.address
                && data["session"] == self.binding.session
                && data.get("child") == Some(&Value::Null);
            let at = data["observed_ms"].as_i64();
            if row.id == self.stop_id {
                let answer = &data["event"];
                if !exact_scope
                    || at != Some(self.stop_at)
                    || answer["decision_point"] != "stop_legitimacy"
                    || answer["stage"] != "computed"
                    || answer["answer"] != "allow"
                    || answer["facts"]["assignment"]["since_ms"] != self.scope_at
                    || !self.has_exact_stop_binding(answer)
                {
                    return Err("accepted Stop stream row disagrees with the terminal watcher and native assignment".into());
                }
                found = true;
            }
            if exact_scope && at.is_some_and(|at| window.contains(&at)) {
                stops.push(json!({"id": row.id, "data": data}));
            }
        }
        if !found {
            return Err("exact accepted Stop stream row is outside retained Board history".into());
        }
        Ok(stops)
    }

    fn has_exact_stop_binding(&self, answer: &Value) -> bool {
        if wire::v2(self.wake) {
            let Some((job, wake)) = self.wake["job"].as_str().zip(self.wake["wake"].as_str())
            else {
                return false;
            };
            return wire::stop_v2(
                answer,
                self.ticket,
                self.binding.address.as_str(),
                self.binding.session.as_str(),
                job,
                wake,
                self.stop_at,
            )
            .is_ok_and(|proof| wire::stop_matches_wake(proof, self.wake));
        }
        answer["facts"]["source_evidence"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|entry| {
                let source = &entry["source_evidence"];
                let registry = &source["registry"];
                let codex = &registry["codex"];
                entry["ticket"] == self.ticket
                    && source["kind"] == "wake"
                    && registry["requested_id"] == self.wake["wake"]
                    && codex["recipient"] == self.recipient
                    && codex["attempt_sha256"] == self.wake["attempt_sha256"]
                    && codex["scope_set_at_ms"] == self.scope_at
                    && codex["running_at_ms"] == self.registration_from
            })
    }

    fn registration_rows(&self, rows: Vec<StreamId>) -> Result<Vec<Value>, String> {
        let mut registrations = Vec::new();
        let observed_window = self.registration_from..=self.stop_at;
        for row in rows {
            let Some(lane) = row.get::<String>("lane") else {
                return Err("historical Board registration row has no lane".into());
            };
            if lane != self.binding.address {
                continue;
            }
            let data = record(&row)?;
            let wake = &data["codex_wake"];
            if data["outcome"] != "WAIT_REGISTERED"
                || data["next"] != self.ticket
                || wake["job"] != self.wake["job"]
            {
                continue;
            }
            let observed = row
                .get::<i64>("observed_ms")
                .ok_or("historical Board registration row has no producer timestamp")?;
            let request = &wake["request"];
            if !observed_window.contains(&observed) {
                continue;
            }
            if data["scope_set_at_ms"] != self.scope_at
                || wake["job"] != self.wake["job"]
                || wake["wake"] != self.wake["wake"]
                || wake["recipient"] != self.recipient
                || request["program"] != self.program
                || request["lane"] != self.binding.address
                || request["ticket"] != self.ticket
                || request["scope_set_at_ms"] != self.scope_at
                || !wire::same_request(wake, self.wake)
                || (!wire::v2(wake) && request["running_at_ms"] != self.registration_from)
                || (wire::v2(wake) && wake["scope_revision"] != self.wake["scope_revision"])
                || request["queued_at_ms"] != self.wake["request"]["queued_at_ms"]
                || request["ticket_epoch_ms"] != self.wake["request"]["ticket_epoch_ms"]
            {
                return Err(
                    "historical Board registration contradicts the exact terminal watcher attempt"
                        .into(),
                );
            }
            let revision = row
                .get::<String>("revision")
                .ok_or("historical Board registration row has no revision")?;
            registrations.push(json!({"id":row.id,"observed_ms":observed,"revision":revision,"lane":lane,"data":data}));
        }
        if registrations.is_empty() {
            return Err(
                "exact pre-Stop WAIT_REGISTERED row is outside retained Board history".into(),
            );
        }
        Ok(registrations)
    }
}

fn native_window(rollout: &str, stop_at: i64) -> Result<RangeInclusive<i64>, String> {
    let mut complete = None;
    for line in rollout.lines().rev() {
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native rollout has malformed records")?;
        let payload = &row["payload"];
        if row["type"] == "event_msg" && payload["type"] == "task_complete" && complete.is_none() {
            complete = parse_time(&row).filter(|at| *at >= stop_at);
        }
        if row["type"] == "event_msg" && payload["type"] == "task_started" {
            break;
        }
        if row["type"] == "response_item"
            && payload["type"] == "message"
            && payload["role"] == "assistant"
            && payload["phase"]
                .as_str()
                .is_none_or(|phase| phase == "final_answer")
            && let Some(final_at) = parse_time(&row).filter(|at| *at <= stop_at)
            && let Some(complete) = complete
        {
            return Ok(final_at..=complete);
        }
    }
    Err("cannot bracket the accepted Stop with timestamped records in its native turn".into())
}

fn range(
    connection: &mut redis::Connection,
    key: &str,
    window: &RangeInclusive<i64>,
    offset: i64,
) -> Result<Vec<StreamId>, String> {
    let from = window
        .start()
        .saturating_add(offset)
        .saturating_sub(APPEND_SLACK_MS)
        .max(0);
    let through = window
        .end()
        .saturating_add(offset)
        .saturating_add(APPEND_SLACK_MS);
    let reply: StreamRangeReply = redis::cmd("XRANGE")
        .arg(key)
        .arg(from)
        .arg(through)
        .arg("COUNT")
        .arg(MAX_ROWS + 1)
        .query(connection)
        .map_err(|_| "historical Board journal stream read unavailable")?;
    if reply.ids.len() > MAX_ROWS {
        return Err("historical Board journal stream read exceeded its row bound".into());
    }
    Ok(reply.ids)
}

fn record(row: &StreamId) -> Result<Value, String> {
    let data = row
        .get::<String>("data")
        .ok_or("historical Board row has no data")?;
    serde_json::from_str(&data).map_err(|_| "historical Board row has malformed data".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn stream_row(id: &str, data: Value) -> StreamId {
        StreamId {
            id: id.into(),
            map: [(
                "data".into(),
                redis::Value::BulkString(data.to_string().into_bytes()),
            )]
            .into_iter()
            .collect(),
            delivered_count: None,
            milliseconds_elapsed_from_delivery: None,
        }
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-4")]
    fn preserved_stop_and_registration_keep_their_exact_id_and_source_payload() {
        let binding: Binding = serde_json::from_value(json!({
            "address":"host:workspace:lead", "machine":"host", "pane":"w1:p1",
            "session":"native-thread", "process_id":123, "kind":"codex"
        }))
        .unwrap();
        let recipient = serde_json::to_value(&binding).unwrap();
        let wake = json!({
            "accepted_stop":{"stream_id":"20501-1","observed_at_ms":20500},
            "attempt_sha256":"digest","job":"job-id","wake":"wake-id","recipient":recipient,
            "request":{"program":"TEST","lane":binding.address,"ticket":"SWM-123",
                "scope_set_at_ms":10000,"running_at_ms":19000,"queued_at_ms":18500,"ticket_epoch_ms":10000}
        });
        let key = WaitKey::new("TEST", &binding, 10000, "SWM-123", &wake).unwrap();
        assert_eq!(key.stream_offset, 1);
        let event = |child, payload| {
            json!({
                "v":1,"program":"TEST","lane":binding.address,"session":binding.session,
                "attempt":"host:124:20000","observed_ms":20500,"child":child,"event":payload
            })
        };
        let halt = event(
            Value::Null,
            json!({
                "outcome":"accepted","declaration":{"ticket":"SWM-123","state":"waiting","job":"job-id","wake":"wake-id"}
            }),
        );
        let allow = event(
            Value::Null,
            json!({
                "decision_point":"stop_legitimacy","stage":"computed","answer":"allow",
                "facts":{"assignment":{"since_ms":10000},"source_evidence":[{
                    "ticket":"SWM-123","source_evidence":{"kind":"wake","registry":{
                        "requested_id":"wake-id","codex":{"recipient":recipient,"attempt_sha256":"digest","scope_set_at_ms":10000,"running_at_ms":19000}
                    }}
                }]}
            }),
        );
        let refusal = event(
            Value::Null,
            json!({"decision_point":"stop_legitimacy","stage":"computed","answer":"block"}),
        );
        let rows = key
            .stop_rows(
                vec![
                    stream_row("20501-0", halt.clone()),
                    stream_row("20501-1", allow.clone()),
                    stream_row("20501-2", refusal.clone()),
                    stream_row("20501-3", event(json!("child"), allow["event"].clone())),
                ],
                &(20100..=20520),
            )
            .unwrap();
        assert_eq!(
            rows,
            [
                json!({"id":"20501-2","data":refusal}),
                json!({"id":"20501-1","data":allow}),
                json!({"id":"20501-0","data":halt}),
            ]
        );
        assert!(key.stop_rows(vec![], &(20100..=20520)).is_err());
        let registered = json!({
            "outcome":"WAIT_REGISTERED","next":"SWM-123","scope_set_at_ms":10000,
            "codex_wake":wake,"builds":[{"ticket":"SWM-123","attempt":"job-id","state":"running"}]
        });
        let mut row = stream_row("19401-0", registered.clone());
        for (key, value) in [
            ("lane", binding.address.as_str()),
            ("observed_ms", "19400"),
            ("revision", "digest-of-original-row"),
        ] {
            row.map.insert(
                key.into(),
                redis::Value::BulkString(value.as_bytes().into()),
            );
        }
        assert_eq!(
            key.registration_rows(vec![row.clone()]).unwrap()[0]["data"],
            registered
        );
        row.map
            .insert("observed_ms".into(), redis::Value::Int(20510));
        assert!(key.registration_rows(vec![row]).is_err());
    }
}
