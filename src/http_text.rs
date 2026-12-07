// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded text GET used for Prometheus reads (FR-048-AC-19).
//!
//! On macOS a user LaunchAgent running an unbundled, ad-hoc-signed executable is blocked by
//! Local Network privacy, while Apple platform binaries are exempt, so the request runs through
//! `/usr/bin/curl` as a child process. Other platforms use the in-process HTTP client.

use ix_trace_rs::implements;
use std::time::Duration;

/// Largest response body accepted, in bytes.
pub const MAX_BODY_BYTES: u64 = 8 * 1024 * 1024;

/// Builds the `curl` argument list for one bounded GET, without a shell.
#[implements("FR-048-AC-19")]
pub fn curl_args(url: &str, timeout: Duration) -> Vec<String> {
    [
        "-fsS",
        "--max-time",
        &timeout.as_secs().max(1).to_string(),
        "--max-redirs",
        "0",
        "--proto",
        "=http,https",
        "--max-filesize",
        &MAX_BODY_BYTES.to_string(),
        "--",
        url,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// Renders a failed `curl` run as the request-failure message.
#[implements("FR-048-AC-19")]
pub fn curl_failure_message(code: Option<i32>, stderr: &[u8]) -> String {
    let detail = String::from_utf8_lossy(stderr);
    let detail = detail.lines().next().unwrap_or_default().trim();
    let code = code.map_or_else(|| "signal".to_owned(), |code| code.to_string());
    if detail.is_empty() {
        format!("metrics request failed: curl exit {code}")
    } else {
        format!("metrics request failed: curl exit {code}: {detail}")
    }
}

/// Fetches `url` as UTF-8 text, bounded by `timeout` and [`MAX_BODY_BYTES`].
///
/// # Errors
///
/// A message naming the failed step.
#[implements("FR-048-AC-19")]
pub fn fetch_text(url: &str, timeout: Duration) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    let bytes = fetch_with_curl(url, timeout)?;
    #[cfg(not(target_os = "macos"))]
    let bytes = fetch_with_client(url, timeout)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_BODY_BYTES {
        return Err("metrics exposition exceeds 8 MiB".to_owned());
    }
    String::from_utf8(bytes).map_err(|error| format!("metrics exposition is not UTF-8: {error}"))
}

#[cfg(target_os = "macos")]
fn fetch_with_curl(url: &str, timeout: Duration) -> Result<Vec<u8>, String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut child = Command::new("/usr/bin/curl")
        .args(curl_args(url, timeout))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("metrics request failed: cannot run curl: {error}"))?;
    let mut bytes = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        stdout
            .take(MAX_BODY_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("cannot read metrics exposition: {error}"))?;
    }
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_BODY_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return Err("metrics exposition exceeds 8 MiB".to_owned());
    }
    let mut stderr = Vec::new();
    if let Some(pipe) = child.stderr.take() {
        let _ = pipe.take(4096).read_to_end(&mut stderr);
    }
    let status = child
        .wait()
        .map_err(|error| format!("metrics request failed: {error}"))?;
    if status.success() {
        Ok(bytes)
    } else {
        Err(curl_failure_message(status.code(), &stderr))
    }
}

#[cfg(not(target_os = "macos"))]
fn fetch_with_client(url: &str, timeout: Duration) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut response = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("metrics request failed: {}", error.without_url()))?
        .get(url)
        .send()
        .map_err(|error| format!("metrics request failed: {}", error.without_url()))?
        .error_for_status()
        .map_err(|error| format!("metrics response failed: {}", error.without_url()))?;
    let mut bytes = Vec::new();
    response
        .by_ref()
        .take(MAX_BODY_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read metrics exposition: {error}"))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-048-AC-19")]
    fn curl_runs_without_a_shell_with_bounded_flags_and_the_url_after_the_separator() {
        let args = curl_args("http://example.test/federate?x=1", Duration::from_secs(15));
        assert_eq!(
            args,
            [
                "-fsS",
                "--max-time",
                "15",
                "--max-redirs",
                "0",
                "--proto",
                "=http,https",
                "--max-filesize",
                "8388608",
                "--",
                "http://example.test/federate?x=1",
            ]
        );
        assert_eq!(curl_args("u", Duration::ZERO)[2], "1");
    }

    #[test]
    #[trace("FR-048-AC-19")]
    fn curl_failures_render_exit_code_and_first_stderr_line() {
        assert_eq!(
            curl_failure_message(Some(7), b"curl: (7) Failed to connect\nmore\n"),
            "metrics request failed: curl exit 7: curl: (7) Failed to connect"
        );
        assert_eq!(
            curl_failure_message(None, b""),
            "metrics request failed: curl exit signal"
        );
    }
}
