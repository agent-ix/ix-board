// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde_json::Value;

/// Check archived assignment authority using only the retained Board Stop and
/// the caller's offline capture, when supplied.
pub(crate) fn validate_archived(
    lane: &str,
    ticket: &str,
    running_at_ms: i64,
    assignment: &Value,
    capture: Option<&Value>,
) -> Result<(), String> {
    let epoch = if assignment.is_null() {
        None
    } else {
        if !assignment["tickets"]
            .as_object()
            .is_some_and(|tickets| tickets.contains_key(ticket))
        {
            return Err("accepted Stop assignment does not contain the exact ticket".into());
        }
        Some(
            assignment["since_ms"]
                .as_i64()
                .filter(|epoch| (1..=running_at_ms).contains(epoch))
                .ok_or("accepted Stop has no assignment epoch for the exact build")?,
        )
    };
    if let Some(capture) = capture {
        if capture["submitted_at_ms"].as_i64() != Some(running_at_ms) {
            return Err("scope capture time does not match the exact build submission".into());
        }
        let lane_scope = &capture["lane_scope"];
        validate(
            lane,
            ticket,
            running_at_ms,
            lane_scope,
            &capture["program_scope"],
            &capture["expanded_program"],
        )?;
        if epoch.is_some_and(|epoch| lane_scope["scope"]["set_at_ms"].as_i64() != Some(epoch)) {
            return Err("scope capture and accepted Stop name different assignment epochs".into());
        }
    } else if epoch.is_none() {
        return Err("archived wait needs a saved scope capture or recorded Stop assignment".into());
    }
    Ok(())
}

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

    #[test]
    #[trace("FR-057-AC-18", "FR-062-AC-2")]
    fn archived_wait_checks_an_explicit_offline_capture_against_its_stop() {
        let assignment = json!({"since_ms":100,"tickets":{(TICKET):{}}});
        let capture = json!({
            "submitted_at_ms":1000,
            "lane_scope":lane_scope(),
            "program_scope":program_scope(),
            "expanded_program":expanded()
        });
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, Some(&capture)).is_ok());
        assert!(validate_archived(LANE, TICKET, 1000, &Value::Null, Some(&capture)).is_ok());

        let mut unrelated = capture.clone();
        unrelated["lane_scope"]["owner"]["id"] = json!("other:workspace:lead");
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, Some(&unrelated)).is_err());

        let mut mismatched = capture.clone();
        mismatched["submitted_at_ms"] = json!(999);
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, Some(&mismatched)).is_err());

        let mut superseded = capture;
        superseded["lane_scope"]["scope"]["set_at_ms"] = json!(99);
        assert!(
            validate_archived(LANE, TICKET, 1000, &assignment, Some(&superseded))
                .unwrap_err()
                .contains("different assignment epochs")
        );
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-062-AC-2")]
    fn archived_wait_without_capture_requires_the_exact_recorded_assignment() {
        assert!(validate_archived(LANE, TICKET, 1000, &Value::Null, None).is_err());
        let mut assignment = json!({"since_ms":100,"tickets":{"SWM-OTHER":{}}});
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, None).is_err());
        assignment["tickets"] = json!({(TICKET):{}});
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, None).is_ok());
        assignment["since_ms"] = json!(1001);
        assert!(validate_archived(LANE, TICKET, 1000, &assignment, None).is_err());
    }
}
