// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded Stop projections independent of the rolling audit log.

use std::collections::HashMap;

use ix_trace_rs::implements;
use redis::streams::StreamId;
use serde::Deserialize;

use super::{Context, StopRecord, latest_stop};

// Longer than the wake lease. Active watchers refresh it independently of audit history.
const RETENTION_MS: u32 = 300_000;
const APPEND: &str = r#"
local refresh = false
local replace = false
if #KEYS == 3 then
    local prior = redis.call('GET', KEYS[3])
    if prior then
        local entry = cjson.decode(prior)
        refresh = entry.lease == ARGV[3]
        replace = not refresh and entry.expires_at_ms < tonumber(ARGV[4])
    else
        replace = true
    end
end
local id = redis.call('XADD', KEYS[1], 'MAXLEN', '~', 10000, '*', 'data', ARGV[1])
redis.call('SET', KEYS[2], cjson.encode({id = id, data = ARGV[1]}), 'PX', ARGV[2])
if replace then
    redis.call('SET', KEYS[3], cjson.encode({id = id, data = ARGV[1],
        lease = ARGV[3], expires_at_ms = tonumber(ARGV[4])}), 'PX', ARGV[2])
elseif refresh then
    redis.call('PEXPIRE', KEYS[3], ARGV[2])
end
return id
"#;

fn key(prefix: &str, context: &Context<'_>) -> String {
    format!(
        "{prefix}board:halt:latest-main:v1:{}:{}:{}",
        context.program.to_ascii_lowercase(),
        context.lane.to_ascii_lowercase(),
        context.session,
    )
}

fn declared_key(prefix: &str, context: &Context<'_>, scope_set_at_ms: i64) -> String {
    format!(
        "{prefix}board:halt:declared-wait:v1:{}:{}:{}:{scope_set_at_ms}",
        context.program.to_ascii_lowercase(),
        context.lane.to_ascii_lowercase(),
        context.session,
    )
}

#[implements("FR-058-AC-2")]
pub(super) fn append(
    pipe: &mut redis::Pipeline,
    stream: &str,
    prefix: &str,
    context: &Context<'_>,
    payload: &str,
    declared: Option<(i64, &str, i64)>,
) {
    pipe.cmd("EVAL")
        .arg(APPEND)
        .arg(if declared.is_some() { 3 } else { 2 })
        .arg(stream)
        .arg(key(prefix, context));
    if let Some((scope, _, _)) = declared {
        pipe.arg(declared_key(prefix, context, scope));
    }
    pipe.arg(payload).arg(RETENTION_MS);
    if let Some((_, id, expires)) = declared {
        pipe.arg(id).arg(expires);
    }
    pipe.ignore();
}

#[derive(Deserialize)]
struct Latest {
    id: String,
    data: String,
}

/// Reserve the protected index for the original accepted request Stop.
#[implements("FR-057-AC-18", "FR-058-AC-5")]
pub(super) fn fence_request_index(
    connection: &mut redis::Connection,
    prefix: &str,
    context: &Context<'_>,
    (scope, lease, expires): (i64, &str, i64),
) -> Result<(), &'static str> {
    #[derive(Deserialize)]
    struct Prior {
        lease: String,
        expires_at_ms: i64,
    }
    let key = declared_key(prefix, context, scope);
    redis::cmd("WATCH")
        .arg(&key)
        .exec(connection)
        .map_err(|_| "declared request Stop index fence unavailable")?;
    let prior: Option<String> = redis::cmd("GET")
        .arg(&key)
        .query(connection)
        .map_err(|_| "declared request Stop index fence unavailable")?;
    let Some(raw) = prior else { return Ok(()) };
    let prior: Prior =
        serde_json::from_str(&raw).map_err(|_| "existing declared wait index is inconsistent")?;
    if prior.lease == lease {
        let stop = decode_stop(Some(raw), context)?
            .ok_or("original accepted request Stop is unavailable")?;
        let (id, _) = crate::lead::codex_wake::request::accepted_evidence(&stop.decision, scope)
            .ok_or("original accepted request Stop does not match the index")?;
        if id == lease {
            return Ok(());
        }
    } else if prior.expires_at_ms < expires {
        return Ok(());
    }
    Err("the protected Stop index belongs to a different live wait")
}

#[implements("FR-058-AC-2")]
pub(super) fn read(
    connection: &mut redis::Connection,
    prefix: &str,
    context: &Context<'_>,
) -> Result<Option<StopRecord>, &'static str> {
    let value: Option<String> = redis::cmd("GETEX")
        .arg(key(prefix, context))
        .arg("PX")
        .arg(RETENTION_MS)
        .query(connection)
        .map_err(|_| "latest halt decision unavailable")?;
    decode_stop(value, context)
}

#[implements("FR-058-AC-5")]
pub(super) fn read_declared(
    connection: &mut redis::Connection,
    prefix: &str,
    context: &Context<'_>,
    scope_set_at_ms: i64,
) -> Result<Option<StopRecord>, &'static str> {
    let value: Option<String> = redis::cmd("GET")
        .arg(declared_key(prefix, context, scope_set_at_ms))
        .query(connection)
        .map_err(|_| "declared build acceptance unavailable")?;
    if value.is_some() {
        return decode_stop(value, context);
    }
    let latest: Option<String> = redis::cmd("GET")
        .arg(key(prefix, context))
        .query(connection)
        .map_err(|_| "latest halt decision unavailable")?;
    decode_stop(latest, context)
}

pub(super) fn retain_declared(
    connection: &mut redis::Connection,
    prefix: &str,
    context: &Context<'_>,
    scope_set_at_ms: i64,
) -> Result<(), &'static str> {
    redis::cmd("PEXPIRE")
        .arg(declared_key(prefix, context, scope_set_at_ms))
        .arg(RETENTION_MS)
        .query::<bool>(connection)
        .map(|_| ())
        .map_err(|_| "declared build acceptance retention unavailable")
}

fn decode_stop(
    value: Option<String>,
    context: &Context<'_>,
) -> Result<Option<StopRecord>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    latest_stop(vec![decode(&value)?], context)
}

fn decode(value: &str) -> Result<StreamId, &'static str> {
    let latest: Latest = serde_json::from_str(value).map_err(|_| "invalid latest halt decision")?;
    Ok(StreamId {
        id: latest.id,
        map: HashMap::from([(
            "data".into(),
            redis::Value::BulkString(latest.data.into_bytes()),
        )]),
        delivered_count: None,
        milliseconds_elapsed_from_delivery: None,
    })
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;
    use serde_json::{Value, json};

    use super::*;

    #[test]
    #[trace("FR-058-AC-2")]
    fn long_build_wake_survives_audit_trim_and_is_superseded_by_the_next_stop() {
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            return;
        };
        let prefix = format!(
            "test:wait:{}:{}:",
            std::process::id(),
            crate::work_scope::now_ms()
        );
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:swm1389-wait-nwrojaj",
            session: "01a2c3b2-2b55-7583-813a-72189606510d",
            child: None,
        };
        let accepted = include_str!("../../tests/fixtures/codex-wait/long-build-stop.json");
        let client = redis::Client::open(url).unwrap();
        let mut connection = client.get_connection().unwrap();
        let stream = format!("{prefix}board:halt:events:v1:aidlc");
        let observed = |connection: &mut redis::Connection| {
            read(connection, &prefix, &context).unwrap().unwrap()
        };
        let mut pipe = redis::pipe();
        append(
            pipe.atomic(),
            &stream,
            &prefix,
            &context,
            accepted.trim(),
            None,
        );
        pipe.query::<()>(&mut connection).unwrap();
        let original = observed(&mut connection);
        assert_eq!(original.observed_at_ms, 1798579803025);
        assert_eq!(original.decision["outcome"], "allowed");
        assert_eq!(1798579932325_i64 - original.observed_at_ms, 129_300);
        let mut later: Value = serde_json::from_str(accepted).unwrap();
        later["observed_ms"] = json!(1798579932325_i64);
        later["event"]["action"] = json!("refuse");
        later["event"]["outcome"] = json!("blocked");
        let retired = Context {
            session: "retired-native-codex",
            ..context
        };
        let mut stale = later.clone();
        stale["session"] = json!(retired.session);
        let mut pipe = redis::pipe();
        append(
            pipe.atomic(),
            &stream,
            &prefix,
            &retired,
            &stale.to_string(),
            None,
        );
        pipe.query::<()>(&mut connection).unwrap();
        redis::cmd("DEL")
            .arg(&stream)
            .query::<usize>(&mut connection)
            .unwrap();
        let restored = observed(&mut client.get_connection().unwrap());
        assert_eq!(restored.stream_id, original.stream_id);
        assert_eq!(restored.decision, original.decision);

        let mut pipe = redis::pipe();
        append(
            pipe.atomic(),
            &stream,
            &prefix,
            &context,
            &later.to_string(),
            None,
        );
        pipe.query::<()>(&mut connection).unwrap();
        assert_eq!(observed(&mut connection).decision["outcome"], "blocked");
        redis::cmd("DEL")
            .arg(&stream)
            .arg(key(&prefix, &context))
            .arg(key(&prefix, &retired))
            .query::<usize>(&mut connection)
            .unwrap();
    }

    #[test]
    #[trace("FR-058-AC-5")]
    fn declared_build_receipt_keeps_the_first_exact_stop_after_refusal_and_expires() {
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            return;
        };
        let prefix = format!(
            "test:declared-wait:{}:{}:",
            std::process::id(),
            crate::work_scope::now_ms()
        );
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:swm1389-wait-nwrojaj",
            session: "01a2c3b2-2b55-7583-813a-72189606510d",
            child: None,
        };
        let mut connection = redis::Client::open(url).unwrap().get_connection().unwrap();
        let stream = format!("{prefix}board:halt:events:v1:aidlc");
        let mut accepted: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/codex-wait/long-build-stop.json"
        ))
        .unwrap();
        accepted["event"]["facts"]["source_evidence"][0]["source_evidence"]["registry"]["codex"]
            ["declared_case"] = json!({"case_id": "case", "assignment_generation": "1"});
        accepted["event"]["facts"]["source_evidence"][0]["source_evidence"]["registry"]["requested_id"] =
            json!(format!("codex-wake-v2:{}", "a".repeat(64)));
        let write = |connection: &mut redis::Connection, row: &Value| {
            let declared = crate::lead::codex_wake::declared_stop_index(
                &row["event"],
                &context,
                row["observed_ms"].as_i64().unwrap(),
            );
            let mut pipe = redis::pipe();
            append(
                pipe.atomic(),
                &stream,
                &prefix,
                &context,
                &row.to_string(),
                declared,
            );
            pipe.query::<()>(connection).unwrap();
        };
        let scope = accepted["event"]["facts"]["assignment"]["since_ms"]
            .as_i64()
            .unwrap();
        let observed = accepted["observed_ms"].as_i64().unwrap();
        assert!(
            crate::lead::codex_wake::declared_stop_index(&accepted["event"], &context, observed)
                .is_some()
        );
        write(&mut connection, &accepted);
        let original = read_declared(&mut connection, &prefix, &context, scope)
            .unwrap()
            .unwrap();
        accepted["observed_ms"] = json!(observed + 1);
        write(&mut connection, &accepted);
        assert_eq!(
            read_declared(&mut connection, &prefix, &context, scope)
                .unwrap()
                .unwrap()
                .stream_id,
            original.stream_id
        );
        let mut refused = accepted;
        refused["event"]["action"] = json!("refuse");
        refused["event"]["outcome"] = json!("blocked");
        write(&mut connection, &refused);
        redis::cmd("DEL")
            .arg(&stream)
            .query::<usize>(&mut connection)
            .unwrap();
        let after_refusal = read_declared(&mut connection, &prefix, &context, scope)
            .unwrap()
            .unwrap();
        assert_eq!(after_refusal.stream_id, original.stream_id);
        assert_eq!(after_refusal.decision["outcome"], "allowed");
        assert_eq!(
            read(&mut connection, &prefix, &context)
                .unwrap()
                .unwrap()
                .decision["outcome"],
            "blocked"
        );
        // Trigger a real Redis expiry without waiting for the full retention window.
        let index = declared_key(&prefix, &context, scope);
        redis::cmd("PEXPIREAT")
            .arg(&index)
            .arg(1)
            .query::<bool>(&mut connection)
            .unwrap();
        assert!(
            read_declared(&mut connection, &prefix, &context, scope)
                .unwrap()
                .is_none_or(|record| record.decision["outcome"] != "allowed")
        );
        redis::cmd("DEL")
            .arg(key(&prefix, &context))
            .query::<usize>(&mut connection)
            .unwrap();
    }
}
