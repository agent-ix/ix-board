// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded text GET used for Prometheus reads (FR-048-AC-19).
//!
//! On macOS a user LaunchAgent running an unbundled, ad-hoc-signed executable is blocked by
//! Local Network privacy, while Apple platform binaries are exempt, so the request runs through
//! `/usr/bin/curl` as a child process. Other platforms use the in-process HTTP client. Only a 2xx
//! response is accepted on both transports; redirects are never followed.

use ix_trace_rs::implements;
use std::fmt;
use std::time::Duration;

/// Largest response body accepted, in bytes.
pub const MAX_BODY_BYTES: u64 = 8 * 1024 * 1024;

/// Why a text GET failed.
#[derive(Debug, Eq, PartialEq)]
pub enum FetchError {
    /// The server answered with a non-2xx status, including an unfollowed redirect.
    Status(u16),
    /// The request could not be made or its body could not be read.
    Other(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status(status) => write!(formatter, "metrics response failed: HTTP {status}"),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

/// Refuses a URL that is unparsable or carries userinfo (credentials in the URL).
///
/// # Errors
///
/// A message naming the problem, without echoing the URL.
#[implements("FR-048-AC-19")]
pub fn reject_userinfo(url: &str) -> Result<(), String> {
    let parsed =
        reqwest::Url::parse(url).map_err(|_| "metrics url is not a valid URL".to_owned())?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("metrics url must not carry credentials (userinfo)".to_owned());
    }
    Ok(())
}

/// Builds the `curl` argument list for one bounded GET, without a shell.
///
/// `-q` comes first so no `.curlrc` applies; `-w` appends the status code on its own line.
#[implements("FR-048-AC-19")]
pub fn curl_args(url: &str, timeout: Duration) -> Vec<String> {
    [
        "-q",
        "-sS",
        "--max-time",
        &timeout.as_secs().max(1).to_string(),
        "--max-redirs",
        "0",
        "--proto",
        "=http,https",
        "--max-filesize",
        &MAX_BODY_BYTES.to_string(),
        "-w",
        "\n%{http_code}",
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

/// Splits `curl -w "\n%{http_code}"` output into the body and the status code.
#[implements("FR-048-AC-19")]
pub fn split_curl_status(output: &[u8]) -> Result<(&[u8], u16), FetchError> {
    let malformed = || FetchError::Other("metrics request failed: curl status missing".to_owned());
    let split = output
        .iter()
        .rposition(|byte| *byte == b'\n')
        .ok_or_else(malformed)?;
    let status = std::str::from_utf8(&output[split + 1..])
        .ok()
        .and_then(|text| text.trim().parse::<u16>().ok())
        .ok_or_else(malformed)?;
    Ok((&output[..split], status))
}

/// Fetches `url` as UTF-8 text, bounded by `timeout` and [`MAX_BODY_BYTES`].
///
/// # Errors
///
/// The failed step; a non-2xx status is [`FetchError::Status`].
#[implements("FR-048-AC-19")]
pub fn fetch_text(url: &str, timeout: Duration) -> Result<String, FetchError> {
    reject_userinfo(url).map_err(FetchError::Other)?;
    #[cfg(target_os = "macos")]
    let bytes = fetch_with_curl(url, timeout)?;
    #[cfg(not(target_os = "macos"))]
    let bytes = fetch_with_client(url, timeout)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_BODY_BYTES {
        return Err(FetchError::Other(
            "metrics exposition exceeds 8 MiB".to_owned(),
        ));
    }
    String::from_utf8(bytes)
        .map_err(|error| FetchError::Other(format!("metrics exposition is not UTF-8: {error}")))
}

/// Output of a child whose stdout was read under a byte cap.
#[cfg(any(target_os = "macos", test))]
struct Drained {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    status: std::process::ExitStatus,
}

/// Reads a child's stdout up to `cap` bytes, then waits for it.
///
/// The child is killed and reaped when the cap is exceeded or the read fails.
#[cfg(any(target_os = "macos", test))]
#[implements("FR-048-AC-19")]
fn drain_capped(mut child: std::process::Child, cap: u64) -> Result<Drained, FetchError> {
    use std::io::Read;
    let mut stdout = Vec::new();
    let read = child
        .stdout
        .take()
        .map(|pipe| pipe.take(cap.saturating_add(1)).read_to_end(&mut stdout));
    let failure = match read {
        Some(Err(error)) => Some(format!("cannot read metrics exposition: {error}")),
        _ if u64::try_from(stdout.len()).unwrap_or(u64::MAX) > cap => {
            Some("metrics exposition exceeds 8 MiB".to_owned())
        }
        _ => None,
    };
    if let Some(message) = failure {
        let _ = child.kill();
        let _ = child.wait();
        return Err(FetchError::Other(message));
    }
    let mut stderr = Vec::new();
    if let Some(pipe) = child.stderr.take() {
        let _ = pipe.take(4096).read_to_end(&mut stderr);
    }
    let status = child
        .wait()
        .map_err(|error| FetchError::Other(format!("metrics request failed: {error}")))?;
    Ok(Drained {
        stdout,
        stderr,
        status,
    })
}

#[cfg(target_os = "macos")]
#[implements("FR-048-AC-19")]
fn fetch_with_curl(url: &str, timeout: Duration) -> Result<Vec<u8>, FetchError> {
    use std::process::{Command, Stdio};
    let child = Command::new("/usr/bin/curl")
        .args(curl_args(url, timeout))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            FetchError::Other(format!("metrics request failed: cannot run curl: {error}"))
        })?;
    let drained = drain_capped(child, MAX_BODY_BYTES + 16)?;
    if !drained.status.success() {
        return Err(FetchError::Other(curl_failure_message(
            drained.status.code(),
            &drained.stderr,
        )));
    }
    let (body, status) = split_curl_status(&drained.stdout)?;
    if !(200..300).contains(&status) {
        return Err(FetchError::Status(status));
    }
    Ok(body.to_vec())
}

#[cfg(not(target_os = "macos"))]
#[implements("FR-048-AC-19")]
fn fetch_with_client(url: &str, timeout: Duration) -> Result<Vec<u8>, FetchError> {
    use std::io::Read;
    let request_failed = |error: reqwest::Error| {
        FetchError::Other(format!("metrics request failed: {}", error.without_url()))
    };
    let mut response = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(request_failed)?
        .get(url)
        .send()
        .map_err(request_failed)?;
    if !response.status().is_success() {
        return Err(FetchError::Status(response.status().as_u16()));
    }
    let mut bytes = Vec::new();
    response
        .by_ref()
        .take(MAX_BODY_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| FetchError::Other(format!("cannot read metrics exposition: {error}")))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-048-AC-19")]
    fn curl_runs_without_rc_or_shell_with_bounded_flags_and_the_url_after_the_separator() {
        let args = curl_args("http://example.test/federate?x=1", Duration::from_secs(15));
        assert_eq!(
            args,
            [
                "-q",
                "-sS",
                "--max-time",
                "15",
                "--max-redirs",
                "0",
                "--proto",
                "=http,https",
                "--max-filesize",
                "8388608",
                "-w",
                "\n%{http_code}",
                "--",
                "http://example.test/federate?x=1",
            ]
        );
        assert_eq!(curl_args("u", Duration::ZERO)[3], "1");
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

    #[test]
    #[trace("FR-048-AC-19")]
    fn status_line_splits_body_and_rejects_redirects_as_status_errors() {
        assert_eq!(
            split_curl_status(b"a\nb\n200").unwrap(),
            (&b"a\nb"[..], 200)
        );
        let (_, redirect) = split_curl_status(b"\n302").unwrap();
        assert!(!(200..300).contains(&redirect));
        assert_eq!(
            FetchError::Status(302).to_string(),
            "metrics response failed: HTTP 302"
        );
        assert!(split_curl_status(b"no status").is_err());
    }

    #[test]
    #[trace("FR-048-AC-19")]
    fn urls_with_userinfo_or_garbage_are_refused() {
        assert!(reject_userinfo("http://example.test/p").is_ok());
        assert!(
            reject_userinfo("http://user:secret@example.test/p")
                .unwrap_err()
                .contains("credentials")
        );
        assert!(reject_userinfo("http://user@example.test/p").is_err());
        assert!(
            !reject_userinfo("http://user:secret@example.test")
                .unwrap_err()
                .contains("secret")
        );
        assert!(reject_userinfo("not a url").is_err());
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-048-AC-19")]
    fn output_over_the_cap_kills_and_reaps_the_child_and_small_output_is_kept() {
        use std::process::{Command, Stdio};
        let spawn = |script: &str| {
            Command::new("/bin/sh")
                .args(["-c", script])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        };
        let error = drain_capped(spawn("yes"), 1024).err().unwrap();
        assert_eq!(
            error,
            FetchError::Other("metrics exposition exceeds 8 MiB".to_owned())
        );
        let drained = drain_capped(spawn("printf body; echo oops >&2"), 1024).unwrap();
        assert_eq!(drained.stdout, b"body");
        assert_eq!(drained.stderr, b"oops\n");
        assert!(drained.status.success());
    }
}
