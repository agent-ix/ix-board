// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde_json::Value;

/// Require the exact candidate ticket to be assigned to the lane and present in
/// the expanded program's active scope at the native submission time.
pub(crate) fn validate(
    lane: &str,
    ticket: &str,
    submitted_at_ms: i64,
    lane_scope: &Value,
    program_scope: &Value,
    expanded: &Value,
) -> Result<(), String> {
    if lane_scope["owner"]["kind"].as_str() != Some("lane")
        || lane_scope["owner"]["id"].as_str() != Some(lane)
    {
        return Err("lane scope belongs to a different owner".into());
    }
    if !refs_contain(&lane_scope["scope"]["refs"], ticket) {
        return Err(format!("ticket {ticket} is not assigned in the lane scope"));
    }
    let lane_set = lane_scope["scope"]["set_at_ms"]
        .as_i64()
        .ok_or("lane scope has no revision timestamp")?;
    if lane_set > submitted_at_ms {
        return Err("lane assignment changed after the native build submission".into());
    }
    if program_scope["revision"].as_u64().is_none() {
        return Err("program scope revision is missing".into());
    }
    let program_set = program_scope["scope"]["set_at_ms"]
        .as_i64()
        .ok_or("program scope has no revision timestamp")?;
    if program_set > submitted_at_ms {
        return Err("program scope changed after the native build submission".into());
    }
    let expanded_at_ms = expanded["fetched_at"]
        .as_i64()
        .and_then(|seconds| seconds.checked_mul(1000))
        .or_else(|| {
            expanded["fetched_at"]
                .as_str()
                .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
                .map(|time| time.timestamp_millis())
        })
        .ok_or("expanded program scope has no fetch timestamp")?;
    if expanded_at_ms < submitted_at_ms {
        return Err("expanded program scope predates the native build submission".into());
    }
    let active_scope = expanded["scope_issues"].as_array().ok_or(
        "expanded program scope has no active issue list; blockers are not scope membership",
    )?;
    if !active_scope
        .iter()
        .any(|row| row["identifier"].as_str() == Some(ticket) || row["id"].as_str() == Some(ticket))
    {
        return Err(format!(
            "ticket {ticket} is absent from expanded program scope_issues; blocker layers do not establish assignment"
        ));
    }
    Ok(())
}

fn refs_contain(refs: &Value, ticket: &str) -> bool {
    refs.as_array().is_some_and(|rows| {
        rows.iter().any(|row| {
            row.as_str() == Some(ticket)
                || row["id"].as_str() == Some(ticket)
                || row["identifier"].as_str() == Some(ticket)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    const LANE: &str = "test:workspace:lead";
    const TICKET: &str = "SWM-TEST";

    fn lane_scope() -> Value {
        json!({
            "owner":{"kind":"lane","id":LANE},
            "scope":{"refs":[{"id":TICKET,"kind":"ticket"}],"set_at_ms":100,"set_by":"coordinator"}
        })
    }
    fn program_scope() -> Value {
        json!({"revision":7,"scope":{"refs":[{"id":TICKET,"kind":"ticket"}],"set_at_ms":90}})
    }
    fn expanded() -> Value {
        json!({"fetched_at":2,"scope_issues":[{"identifier":TICKET}],"blocker_layers":[]})
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-062-AC-2")]
    fn exact_lane_and_expanded_program_scope_are_required_at_submission_time() {
        assert!(
            validate(
                LANE,
                TICKET,
                1000,
                &lane_scope(),
                &program_scope(),
                &expanded()
            )
            .is_ok()
        );
        let mut excluded = expanded();
        excluded["scope_issues"] = json!([]);
        excluded["blocker_layers"] = json!([{"identifier":TICKET}]);
        assert!(
            validate(
                LANE,
                TICKET,
                1000,
                &lane_scope(),
                &program_scope(),
                &excluded
            )
            .unwrap_err()
            .contains("blocker layers do not establish assignment")
        );
        let mut foreign_lane = lane_scope();
        foreign_lane["owner"]["id"] = json!("other:workspace:lead");
        assert!(
            validate(
                LANE,
                TICKET,
                1000,
                &foreign_lane,
                &program_scope(),
                &expanded()
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-062-AC-2")]
    fn a_scope_revision_after_submission_is_not_backdated() {
        let mut program = program_scope();
        program["scope"]["set_at_ms"] = json!(1001);
        assert!(
            validate(LANE, TICKET, 1000, &lane_scope(), &program, &expanded())
                .unwrap_err()
                .contains("program scope changed after")
        );
    }
}
