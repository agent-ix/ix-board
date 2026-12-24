// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `plan build-state`: what became of a build the controller submitted, read from `ix-build
//! status`. The landing pack declares it as the `reads` command of the operation that asks for a
//! build, and the controller reports a build whose line starts with `failed`.

use ix_trace_rs::implements;

use crate::fleet::contract::ixbuild;

/// The request's state as one line: its lifecycle state, and for a build that ended without
/// passing `failed` first, then the state and why.
///
/// # Errors
///
/// The status is not readable or has no such request.
#[implements("FR-076-AC-22")]
pub(super) fn describe(status: &str, request: &str) -> Result<String, String> {
    // `ix-build submit` prints `request=<id>`.
    let request = request.strip_prefix("request=").unwrap_or(request);
    let status = ixbuild::status(status).map_err(|error| error.to_string())?;
    let row = status
        .rows
        .iter()
        .find(|row| row.request.request_id == request)
        .ok_or_else(|| format!("ix-build status has no request {request}"))?;
    let state = row.request.trace.lifecycle_state.as_str();
    Ok(match state {
        "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost" => {
            let mut line = format!("failed {state}");
            if let Some(code) = row.request.exit_code {
                line.push_str(&format!(", exit code {code}"));
            }
            if let Some(signal) = row.request.signal {
                line.push_str(&format!(", signal {signal}"));
            }
            if let Some(message) = &row.request.trace.diagnostic.message {
                line.push_str(&format!(": {message}"));
            }
            line
        }
        other => other.to_owned(),
    })
}

/// Reads `ix-build status` and describes `request`.
///
/// # Errors
///
/// `ix-build` cannot be run, or [`describe`] fails.
pub(super) fn read(request: &str) -> Result<String, String> {
    let status = super::observe::run_command(&["ix-build".to_owned(), "status".to_owned()])?;
    describe(&status, request)
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::describe;

    fn status(state: &str, extra: &str) -> String {
        format!(
            r#"{{"requests":[{{"request_id":"r1","owner":"peter@terra:lane","class":"periodic",
            "priority":0,"state":"{state}","lifecycle_state":"{state}"{extra}}}]}}"#
        )
    }

    #[test]
    #[trace("FR-076-AC-22")]
    fn a_build_that_ended_without_passing_reads_as_failed_with_its_cause() {
        let failed = describe(&status("failed", r#","exit_code":101"#), "r1").unwrap();
        assert_eq!(failed, "failed failed, exit code 101");
        let killed = describe(&status("supervisor_lost", ""), "r1").unwrap();
        assert!(killed.starts_with("failed supervisor_lost"), "{killed}");
        // A build that is queued, running or passed is not a failure.
        assert_eq!(describe(&status("running", ""), "r1").unwrap(), "running");
        assert_eq!(
            describe(&status("succeeded", ""), "r1").unwrap(),
            "succeeded"
        );
        // A request the status does not list cannot be read back.
        assert!(describe(&status("failed", ""), "r2").is_err());
        // The id as `ix-build submit` prints it.
        assert_eq!(
            describe(&status("running", ""), "request=r1").unwrap(),
            "running"
        );
    }
}
