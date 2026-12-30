// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::c2::verify_native_resume;

/// Check that wake receipt delivery starts the next native turn with no model work between.
pub(crate) fn evaluate(
    rollout: &str,
    session: &str,
    completed_turn_id: &str,
    completed_at_ms: i64,
    delivered_at_ms: i64,
    authenticated_rendered_wake: &str,
) -> Result<(), String> {
    verify_native_resume(
        rollout,
        session,
        completed_turn_id,
        completed_at_ms,
        delivered_at_ms,
        authenticated_rendered_wake,
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    fn row(ordinal: usize, kind: &str, turn: &str, timestamp: &str) -> String {
        let payload = match kind {
            "task_complete" | "task_started" => json!({"type":kind,"turn_id":turn}),
            "token_usage_record" => json!({"turn_id":turn}),
            _ => {
                json!({"type":"message","role":"user","content":[{"type":"input_text","text":"wake"}],"internal_chat_message_metadata_passthrough":{"turn_id":turn}})
            }
        };
        json!({
            "ordinal":ordinal,
            "timestamp":timestamp,
            "type":if kind == "token_usage_record" { kind } else if kind == "user" { "response_item" } else { "event_msg" },
            "payload":payload
        }).to_string()
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn immediate_same_session_wake_continuation_passes() {
        let rollout = [
            json!({"type":"session_meta","payload":{"id":"s"}}).to_string(),
            row(1, "task_complete", "old", "2026-01-01T00:00:01Z"),
            row(2, "task_started", "new", "2026-01-01T00:00:02Z"),
            row(3, "user", "new", "2026-01-01T00:00:03Z"),
        ]
        .join("\n");
        assert!(
            evaluate(
                &rollout,
                "s",
                "old",
                1_767_225_601_000,
                1_767_225_601_500,
                "wake"
            )
            .is_ok()
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn an_intermediate_record_or_token_usage_fails_closed() {
        let base = [
            json!({"type":"session_meta","payload":{"id":"s"}}).to_string(),
            row(1, "task_complete", "old", "2026-01-01T00:00:01Z"),
        ];
        for middle in [
            row(2, "token_usage_record", "old", "2026-01-01T00:00:02Z"),
            row(2, "user", "old", "2026-01-01T00:00:02Z"),
        ] {
            let rollout = [
                base[0].clone(),
                base[1].clone(),
                middle,
                row(3, "task_started", "new", "2026-01-01T00:00:03Z"),
                row(4, "user", "new", "2026-01-01T00:00:04Z"),
            ]
            .join("\n");
            assert!(
                evaluate(
                    &rollout,
                    "s",
                    "old",
                    1_767_225_601_000,
                    1_767_225_601_500,
                    "wake"
                )
                .is_err()
            );
        }
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn missing_native_ordinal_between_adjacent_supplied_rows_fails_closed() {
        let rollout = [
            json!({"type":"session_meta","payload":{"id":"s"}}).to_string(),
            row(73645, "task_complete", "old", "2026-01-01T00:00:01Z"),
            row(73647, "task_started", "new", "2026-01-01T00:00:02Z"),
            row(73648, "user", "new", "2026-01-01T00:00:03Z"),
        ]
        .join("\n");
        assert!(
            evaluate(
                &rollout,
                "s",
                "old",
                1_767_225_601_000,
                1_767_225_601_500,
                "wake"
            )
            .unwrap_err()
            .contains("records between wait completion and wake start are missing")
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn later_matching_input_does_not_replace_the_first_wake_turn_input() {
        let rollout = [
            json!({"type":"session_meta","payload":{"id":"s"}}).to_string(),
            row(1, "task_complete", "old", "2026-01-01T00:00:01Z"),
            row(2, "task_started", "new", "2026-01-01T00:00:02Z"),
            row(3, "user", "other", "2026-01-01T00:00:03Z"),
            row(4, "user", "new", "2026-01-01T00:00:04Z"),
        ]
        .join("\n");
        assert!(
            evaluate(
                &rollout,
                "s",
                "old",
                1_767_225_601_000,
                1_767_225_601_500,
                "wake"
            )
            .unwrap_err()
            .contains("first native continuation input belongs to a different turn")
        );
    }
}
