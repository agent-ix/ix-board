// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Recorded hook and rollout streams with hand-written expected counters.

use super::{
    collector, emitter,
    model::{Kind, normalize},
};
use ix_trace_rs::trace;
use std::fs::{self, OpenOptions};
use std::io::Write;

#[test]
#[trace("FR-052-AC-1")]
fn lane_event_payload_fixtures_cover_all_hook_kinds_and_codex_notify() {
    let fixtures = [
        (
            r#"{"hook_event_name":"UserPromptSubmit","session_id":"s"}"#,
            Kind::UserPromptSubmit,
        ),
        (
            r#"{"hook_event_name":"PreToolUse","session_id":"s","tool_name":"Bash"}"#,
            Kind::PreToolUse,
        ),
        (
            r#"{"hook_event_name":"PostToolUse","session_id":"s"}"#,
            Kind::PostToolUse,
        ),
        (
            r#"{"hook_event_name":"SubagentStop","session_id":"s"}"#,
            Kind::SubagentStop,
        ),
        (r#"{"hook_event_name":"Stop","session_id":"s"}"#, Kind::Stop),
        (
            r#"{"hook_event_name":"Notification","session_id":"s"}"#,
            Kind::Notification,
        ),
        (
            r#"{"type":"agent-turn-complete","thread-id":"s","turn-id":"t"}"#,
            Kind::Stop,
        ),
        (
            r#"{"type":"turn-started","thread-id":"s","turn-id":"t"}"#,
            Kind::UserPromptSubmit,
        ),
        ("broken{", Kind::Unparsed),
        (r#"{"hook_event_name":"future"}"#, Kind::Unparsed),
        (r#"{"hook_event_name":42}"#, Kind::Unparsed),
    ];
    for (payload, kind) in fixtures {
        let event = normalize(
            payload.as_bytes(),
            "test:workspace:worker",
            "test-host",
            12.0,
        );
        assert_eq!(event.kind, kind, "{payload}");
        assert_eq!(event.schema_version, 1);
        assert_eq!(event.ts, 12.0);
        assert_eq!(event.lane, "test:workspace:worker");
        if kind != Kind::Unparsed {
            assert_eq!(event.session, "s");
        }
    }
}

fn hook(spool: &std::path::Path, kind: &str, ts: f64) {
    let payload = format!(r#"{{"hook_event_name":"{kind}","session_id":"session-a"}}"#);
    let event = normalize(payload.as_bytes(), "test:workspace:worker", "test-host", ts);
    emitter::append(spool, &event, emitter::MAX_SPOOL).unwrap();
}

#[test]
#[trace("FR-052-AC-2", "FR-052-AC-3", "FR-052-AC-4")]
fn lane_event_exact_metrics_checkpoint_resume_partial_garbled_and_rotation() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    hook(&spool, "UserPromptSubmit", 1.0);
    hook(&spool, "PreToolUse", 2.0);
    let path = fs::read_dir(&spool)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|p| p.extension().is_some_and(|s| s == "jsonl"))
        .unwrap();
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(b"garbled\n{\"schema_version\":").unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    let expected = concat!(
        "ix_lane_last_event_timestamp_seconds{lane=\"test:workspace:worker\",host=\"test-host\"} 2\n",
        "ix_lane_events_total{lane=\"test:workspace:worker\",host=\"test-host\",kind=\"user_prompt_submit\"} 1\n",
        "ix_lane_events_total{lane=\"test:workspace:worker\",host=\"test-host\",kind=\"pre_tool_use\"} 1\n",
        "ix_lane_tokens_total{lane=\"test:workspace:worker\",host=\"test-host\",direction=\"input\"} 0\n",
        "ix_lane_tokens_total{lane=\"test:workspace:worker\",host=\"test-host\",direction=\"output\"} 0\n",
        "ix_lane_turns_total{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n",
        "ix_lane_tool_calls_total{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n",
        "ix_lane_open_turn{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n",
    );
    assert_eq!(fs::read_to_string(&output).unwrap(), expected);
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), expected);
    file.write_all(b"1,\"lane\":\"test:workspace:worker\",\"host\":\"test-host\",\"session\":\"session-a\",\"ts\":3,\"kind\":\"stop\",\"tool\":null,\"turn\":null}\n").unwrap();
    // Force a rotation after the partial line has become complete.
    let event = normalize(
        br#"{"hook_event_name":"Notification","session_id":"session-a"}"#,
        "test:workspace:worker",
        "test-host",
        4.0,
    );
    emitter::append(&spool, &event, 1).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    let result = fs::read_to_string(&output).unwrap();
    assert!(result.contains("kind=\"stop\"} 1\n"));
    assert!(result.contains("kind=\"notification\"} 1\n"));
    assert!(
        result.contains("ix_lane_open_turn{lane=\"test:workspace:worker\",host=\"test-host\"} 0\n")
    );
    assert!(result.contains("kind=\"pre_tool_use\"} 1\n"));
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), result);
}

#[test]
#[trace("FR-052-AC-3", "FR-052-AC-4")]
fn lane_event_codex_rollout_kinds_cumulative_tokens_and_session_binding() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    fs::create_dir_all(&sessions).unwrap();
    let path = sessions.join("rollout-test.jsonl");
    fs::write(&path, concat!(
        "{\"type\":\"session_meta\",\"payload\":{\"id\":\"session-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:10Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"task_started\",\"turn_id\":\"turn-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:11Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"user_message\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:12Z\",\"type\":\"response_item\",\"payload\":{\"type\":\"function_call\",\"name\":\"exec_command\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:13Z\",\"type\":\"response_item\",\"payload\":{\"type\":\"function_call_output\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:14Z\",\"type\":\"response_item\",\"payload\":{\"type\":\"custom_tool_call\",\"name\":\"apply_patch\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:15Z\",\"type\":\"response_item\",\"payload\":{\"type\":\"custom_tool_call_output\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:16Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\",\"info\":{\"total_token_usage\":{\"input_tokens\":100,\"output_tokens\":20}}}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:17Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\",\"info\":{\"total_token_usage\":{\"input_tokens\":140,\"output_tokens\":30}}}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:18Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\",\"turn_id\":\"turn-a\"}}\n",
    )).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), "");
    // A Stop notify binds the session without adding a turn or tool call.
    hook(&spool, "Stop", 19.0);
    collector::collect(&spool, &sessions, &output).unwrap();
    let result = fs::read_to_string(&output).unwrap();
    assert!(result.contains("direction=\"input\"} 140\n"));
    assert!(result.contains("direction=\"output\"} 30\n"));
    assert!(
        result
            .contains("ix_lane_turns_total{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n")
    );
    assert!(result.contains(
        "ix_lane_tool_calls_total{lane=\"test:workspace:worker\",host=\"test-host\"} 2\n"
    ));
    assert!(result.contains("kind=\"post_tool_use\"} 2\n"));
    assert!(result.contains("kind=\"token_count\"} 2\n"));
    assert_eq!(
        result,
        include_str!("../../tests/fixtures/lane-events/codex.prom")
    );
    assert!(
        result.contains("ix_lane_open_turn{lane=\"test:workspace:worker\",host=\"test-host\"} 0\n")
    );
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), result);
}

#[test]
#[trace("FR-052-AC-4")]
fn lane_event_copy_truncate_resets_offset_and_bad_checkpoint_refuses() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    hook(&spool, "UserPromptSubmit", 1.0);
    collector::collect(&spool, &sessions, &output).unwrap();
    let path = fs::read_dir(&spool)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .unwrap();
    let event = normalize(
        br#"{"hook_event_name":"Stop","session_id":"session-a"}"#,
        "test:workspace:worker",
        "test-host",
        2.0,
    );
    let mut bytes = serde_json::to_vec(&event).unwrap();
    bytes.push(b'\n');
    fs::write(path, bytes).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .contains("kind=\"stop\"} 1\n")
    );
    fs::write(spool.join("checkpoint.json"), "broken").unwrap();
    assert!(collector::collect(&spool, &sessions, &output).is_err());
}

#[test]
#[trace("FR-052-AC-3", "FR-052-AC-4")]
fn lane_event_unbound_large_rollouts_cannot_starve_active_session() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    fs::create_dir_all(&sessions).unwrap();
    hook(&spool, "Stop", 1.0);
    for index in 0..8 {
        let mut bytes =
            format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"unbound-{index}\"}}}}\n")
                .into_bytes();
        bytes.extend(std::iter::repeat_n(b'x', 1024 * 1024));
        fs::write(sessions.join(format!("rollout-{index}.jsonl")), bytes).unwrap();
    }
    fs::write(sessions.join("rollout-z.jsonl"), concat!(
        "{\"type\":\"session_meta\",\"payload\":{\"id\":\"session-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:02Z\",\"type\":\"response_item\",\"payload\":{\"type\":\"function_call\",\"name\":\"exec_command\"}}\n",
    )).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert!(fs::read_to_string(output).unwrap().contains(
        "ix_lane_tool_calls_total{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n"
    ));
}

#[test]
#[trace("FR-052-AC-3")]
fn lane_event_codex_turn_context_deduplicates_start_and_abort_closes_turn() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    fs::create_dir_all(&sessions).unwrap();
    hook(&spool, "Notification", 0.0);
    fs::write(sessions.join("rollout-abort.jsonl"), concat!(
        "{\"type\":\"session_meta\",\"payload\":{\"id\":\"session-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:01Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"task_started\",\"turn_id\":\"turn-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:01Z\",\"type\":\"turn_context\",\"payload\":{\"turn_id\":\"turn-a\"}}\n",
        "{\"timestamp\":\"1970-01-01T00:00:02Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"turn_aborted\",\"turn_id\":\"turn-a\"}}\n",
    )).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    let result = fs::read_to_string(output).unwrap();
    assert!(result.contains("ix_lane_last_event_timestamp_seconds{lane=\"test:workspace:worker\",host=\"test-host\"} 2\n"));
    assert!(
        result
            .contains("ix_lane_turns_total{lane=\"test:workspace:worker\",host=\"test-host\"} 1\n")
    );
    assert!(
        result.contains("ix_lane_open_turn{lane=\"test:workspace:worker\",host=\"test-host\"} 0\n")
    );
}

#[test]
#[trace("FR-052-AC-2")]
fn lane_event_concurrent_appenders_write_complete_independent_json_lines() {
    let temp = tempfile::tempdir().unwrap();
    let event = normalize(
        br#"{"hook_event_name":"Stop","session_id":"session-a"}"#,
        "test:workspace:worker",
        "test-host",
        1.0,
    );
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for _ in 0..4 {
            let spool = temp.path();
            let event = &event;
            workers.push(scope.spawn(move || {
                for _ in 0..4 {
                    emitter::append(spool, event, emitter::MAX_SPOOL).unwrap();
                }
            }));
        }
        for worker in workers {
            worker.join().unwrap();
        }
    });
    let path = fs::read_dir(temp.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|s| s == "jsonl"))
        .unwrap();
    let stream = fs::read_to_string(path).unwrap();
    assert_eq!(stream.lines().count(), 16);
    for line in stream.lines() {
        let parsed: super::model::Event = serde_json::from_str(line).unwrap();
        assert_eq!(parsed.kind, Kind::Stop);
        assert_eq!(parsed.session, "session-a");
    }
}

#[test]
#[trace("FR-052-AC-4")]
fn lane_event_oversized_line_is_discarded_across_passes_without_losing_next_line() {
    let temp = tempfile::tempdir().unwrap();
    let spool = temp.path().join("spool");
    let sessions = temp.path().join("sessions");
    let output = temp.path().join("metrics.prom");
    fs::create_dir_all(&spool).unwrap();
    let path = spool.join("oversized.jsonl");
    fs::write(&path, vec![b'x'; 1024 * 1024 + 8]).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), "");
    let event = normalize(
        br#"{"hook_event_name":"Stop","session_id":"session-a"}"#,
        "test:workspace:worker",
        "test-host",
        3.0,
    );
    let mut file = OpenOptions::new().append(true).open(path).unwrap();
    file.write_all(b"\n").unwrap();
    serde_json::to_writer(&mut file, &event).unwrap();
    file.write_all(b"\n").unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .contains("kind=\"stop\"} 1\n")
    );
    let expected = fs::read_to_string(&output).unwrap();
    collector::collect(&spool, &sessions, &output).unwrap();
    assert_eq!(fs::read_to_string(output).unwrap(), expected);
}
