// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A bounded latest Stop projection independent of the rolling audit log.

use std::collections::HashMap;

use ix_trace_rs::implements;
use redis::streams::StreamId;
use serde::Deserialize;

use super::Context;

const APPEND: &str = r#"
local id = redis.call('XADD', KEYS[1], 'MAXLEN', '~', 10000, '*', 'data', ARGV[2])
redis.call('HSET', KEYS[2], ARGV[1], cjson.encode({id = id, data = ARGV[2]}))
return id
"#;

fn key(prefix: &str, context: &Context<'_>) -> String {
    format!(
        "{prefix}board:halt:latest-main:v1:{}",
        context.program.to_ascii_lowercase()
    )
}

#[implements("FR-058-AC-2")]
pub(super) fn append(
    pipe: &mut redis::Pipeline,
    stream: &str,
    prefix: &str,
    context: &Context<'_>,
    payload: &str,
) {
    pipe.cmd("EVAL")
        .arg(APPEND)
        .arg(2)
        .arg(stream)
        .arg(key(prefix, context))
        .arg(context.lane.to_ascii_lowercase())
        .arg(payload)
        .ignore();
}

#[derive(Deserialize)]
struct Latest {
    id: String,
    data: String,
}

#[implements("FR-058-AC-2")]
pub(super) fn read(
    connection: &mut redis::Connection,
    prefix: &str,
    context: &Context<'_>,
) -> Result<Option<StreamId>, &'static str> {
    let value: Option<String> = redis::cmd("HGET")
        .arg(key(prefix, context))
        .arg(context.lane.to_ascii_lowercase())
        .query(connection)
        .map_err(|_| "latest halt decision unavailable")?;
    value.as_deref().map(decode).transpose()
}

fn decode(value: &str) -> Result<StreamId, &'static str> {
    let latest: Latest = serde_json::from_str(value).map_err(|_| "invalid latest halt decision")?;
    Ok(StreamId {
        id: latest.id,
        map: HashMap::from([(
            "data".into(),
            redis::Value::BulkString(latest.data.into_bytes()),
        )]),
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
            let stored = read(connection, &prefix, &context).unwrap().unwrap();
            super::super::latest_stop(vec![stored], &context)
                .unwrap()
                .unwrap()
        };
        let mut pipe = redis::pipe();
        append(pipe.atomic(), &stream, &prefix, &context, accepted.trim());
        pipe.query::<()>(&mut connection).unwrap();
        let original = observed(&mut connection);
        assert_eq!(original.observed_at_ms, 1798579803025);
        assert_eq!(original.decision["outcome"], "allowed");
        assert_eq!(1798579932325_i64 - original.observed_at_ms, 129_300);
        redis::cmd("DEL")
            .arg(&stream)
            .query::<usize>(&mut connection)
            .unwrap();
        let restored = observed(&mut client.get_connection().unwrap());
        assert_eq!(restored.stream_id, original.stream_id);
        assert_eq!(restored.decision, original.decision);

        let mut later: Value = serde_json::from_str(accepted).unwrap();
        later["observed_ms"] = json!(1798579932325_i64);
        later["event"]["action"] = json!("refuse");
        later["event"]["outcome"] = json!("blocked");
        let mut pipe = redis::pipe();
        append(
            pipe.atomic(),
            &stream,
            &prefix,
            &context,
            &later.to_string(),
        );
        pipe.query::<()>(&mut connection).unwrap();
        assert_eq!(observed(&mut connection).decision["outcome"], "blocked");
        redis::cmd("DEL")
            .arg(&stream)
            .arg(key(&prefix, &context))
            .query::<usize>(&mut connection)
            .unwrap();
    }
}
