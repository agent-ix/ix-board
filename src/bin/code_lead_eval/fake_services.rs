// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A loopback-only HTTP server for deterministic disposable-provider fixtures.
//!
//! The config is strict JSON with this shape:
//!
//! ```json
//! {
//!   "bind": "127.0.0.1:12345",
//!   "routes": [{
//!     "method": "POST",
//!     "path": "/linear/graphql",
//!     "cases": [{
//!       "request": {
//!         "operationName": "IssueRead",
//!         "variables": {"id": "SWM-1"}
//!       },
//!       "response": {
//!         "status": 200,
//!         "content_type": "application/json",
//!         "body": "{\"data\":{\"issue\":{\"id\":\"SWM-1\"}}}"
//!       }
//!     }]
//!   }, {
//!     "method": "GET",
//!     "path": "/github/repos/example/project/pulls/7",
//!     "cases": [{
//!       "response": {
//!         "status": 200,
//!         "content_type": "application/json",
//!         "body": "{\"state\":\"open\"}"
//!       }
//!     }]
//!   }, {
//!     "method": "POST",
//!     "path": "/model/v1/responses",
//!     "cases": [{
//!       "request": {"model": "gpt-6-luna", "input": []},
//!       "response": {
//!         "status": 200,
//!         "content_type": "text/event-stream",
//!         "body": "event: response.completed\\ndata: {\"type\":\"response.completed\"}\\n\\n"
//!       }
//!     }]
//!   }]
//! }
//! ```
//!
//! Each case consumes one matching request in declaration order for that
//! method and path. A JSON `request` is a nonempty object whose named
//! top-level values must match exactly. This lets model fixtures ignore
//! explicitly unlisted volatile request fields while pinning stable fields.
//! GraphQL cases must declare both `operationName` and `variables`. A GitHub
//! GET case omits `request`, while GitHub POST and model cases require it.
//! The server also provides GET `/_fixture/status`, which reports consumed,
//! remaining and unexpected request counts. Requests outside the table or in
//! a wrong order receive an error response and increment `unexpected`.
//! `runtime_match: "workspace_updated_at_gte"` is available only for the
//! named `WorkspaceProjects`, `WorkspaceIssues`, and `SummaryInitiatives`
//! operations. It keeps every
//! declared variable exact and permits only one additional
//! `filter.updatedAt.gte` RFC3339 string; the fixture source must derive that
//! value from the same run's prior snapshot and overlap rule.

use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

const MAX_CONFIG_BYTES: u64 = 4 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_REQUEST_BODY_BYTES: usize = 1024 * 1024;
const MAX_RESPONSE_BODY_BYTES: usize = 4 * 1024 * 1024;
const MAX_CASES: usize = 10_000;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ServiceIdentity {
    pub(super) challenge: String,
    pub(super) config_sha256: String,
    pub(super) pid: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    bind: String,
    routes: Vec<RouteConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RouteConfig {
    method: String,
    path: String,
    cases: Vec<CaseConfig>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseConfig {
    request: Option<Value>,
    runtime_match: Option<RuntimeMatch>,
    response: ResponseConfig,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum RuntimeMatch {
    WorkspaceUpdatedAtGte,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResponseConfig {
    status: u16,
    content_type: String,
    body: String,
}

#[derive(Debug)]
struct Route {
    method: String,
    path: String,
    cases: Vec<CaseConfig>,
    consumed: usize,
    runtime_lower_bound: Option<String>,
}

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineHandoff {
    source: String,
    cache_path: String,
    fetched_at: i64,
    lower_bound: String,
    snapshot_sha256: String,
}

#[derive(Debug)]
enum RequestError {
    Bad(String),
    Io(std::io::Error),
}

impl From<std::io::Error> for RequestError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Serve configured loopback requests until the controller stops the process.
pub(super) fn serve(config_path: &Path) -> Result<(), String> {
    let mut challenge = String::new();
    std::io::stdin()
        .lock()
        .take(66)
        .read_to_string(&mut challenge)
        .map_err(|error| format!("read fake service challenge: {error}"))?;
    if challenge.len() != 64 || !challenge.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(
            "fake provider service needs its supervisor's private startup challenge".into(),
        );
    }
    let metadata =
        fs::metadata(config_path).map_err(|error| format!("read config metadata: {error}"))?;
    if metadata.len() > MAX_CONFIG_BYTES {
        return Err(format!("config exceeds {MAX_CONFIG_BYTES} bytes"));
    }
    let bytes = fs::read(config_path).map_err(|error| format!("read config: {error}"))?;
    let identity = ServiceIdentity {
        challenge,
        config_sha256: format!("{:x}", Sha256::digest(&bytes)),
        pid: std::process::id(),
    };
    let config: Config =
        serde_json::from_slice(&bytes).map_err(|error| format!("parse config: {error}"))?;
    let address = validate_config(&config)?;
    let listener = TcpListener::bind(address)
        .map_err(|error| format!("bind fake provider server: {error}"))?;
    let mut routes: Vec<Route> = config
        .routes
        .into_iter()
        .map(|route| Route {
            method: route.method,
            path: route.path,
            cases: route.cases,
            consumed: 0,
            runtime_lower_bound: None,
        })
        .collect();
    let mut unexpected = 0usize;

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(error) =
                    handle_connection(stream, &mut routes, &mut unexpected, &identity)
                {
                    return Err(format!("serve fake provider request: {error}"));
                }
            }
            Err(error) => return Err(format!("accept fake provider request: {error}")),
        }
    }
    Ok(())
}

fn validate_config(config: &Config) -> Result<std::net::SocketAddr, String> {
    let address: std::net::SocketAddr = config
        .bind
        .parse()
        .map_err(|error| format!("invalid bind address: {error}"))?;
    if address.ip() != std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST) || address.port() == 0 {
        return Err("bind must be a nonzero 127.0.0.1 address".into());
    }
    if config.routes.is_empty() {
        return Err("at least one provider route is required".into());
    }

    let mut total_cases = 0usize;
    for (index, route) in config.routes.iter().enumerate() {
        validate_route(route)?;
        total_cases = total_cases
            .checked_add(route.cases.len())
            .ok_or_else(|| "case count overflow".to_owned())?;
        if config.routes[..index]
            .iter()
            .any(|prior| prior.method == route.method && prior.path == route.path)
        {
            return Err(format!("duplicate route {} {}", route.method, route.path));
        }
    }
    if total_cases > MAX_CASES {
        return Err(format!("route table exceeds {MAX_CASES} cases"));
    }
    Ok(address)
}

fn validate_route(route: &RouteConfig) -> Result<(), String> {
    let valid = match route.path.as_str() {
        "/linear/graphql" => route.method == "POST",
        "/model/v1/responses" => route.method == "POST",
        path if path.starts_with("/github/") => matches!(route.method.as_str(), "GET" | "POST"),
        _ => false,
    };
    if !valid || route.path.contains('#') || route.path.contains('\r') || route.path.contains('\n')
    {
        return Err(format!(
            "unsupported provider route {} {}",
            route.method, route.path
        ));
    }
    if route.cases.is_empty() {
        return Err(format!(
            "route {} {} has no cases",
            route.method, route.path
        ));
    }

    for (index, case) in route.cases.iter().enumerate() {
        if case.response.status < 200 || case.response.status > 599 {
            return Err(format!("case {index} has unsupported HTTP status"));
        }
        if !matches!(
            case.response.content_type.as_str(),
            "application/json" | "text/event-stream" | "text/plain"
        ) {
            return Err(format!("case {index} has unsupported content type"));
        }
        if case.response.body.len() > MAX_RESPONSE_BODY_BYTES {
            return Err(format!(
                "case {index} response exceeds {MAX_RESPONSE_BODY_BYTES} bytes"
            ));
        }
        if case.response.content_type == "application/json"
            && serde_json::from_str::<Value>(&case.response.body).is_err()
        {
            return Err(format!("case {index} JSON response body is invalid"));
        }

        match (&route.path[..], route.method.as_str(), &case.request) {
            ("/linear/graphql", "POST", Some(Value::Object(fields)))
                if fields
                    .get("operationName")
                    .and_then(Value::as_str)
                    .is_some_and(|operation| !operation.is_empty())
                    && fields.get("variables").is_some_and(Value::is_object) => {}
            ("/linear/graphql", "POST", _) => {
                return Err(format!(
                    "case {index} must match GraphQL operationName and variables"
                ));
            }
            ("/model/v1/responses", "POST", Some(Value::Object(fields))) if !fields.is_empty() => {}
            ("/model/v1/responses", "POST", _) => {
                return Err(format!(
                    "case {index} must match at least one model request field"
                ));
            }
            (_, "GET", None) => {}
            (_, "GET", Some(_)) => {
                return Err(format!(
                    "GET case {index} cannot have a request body matcher"
                ));
            }
            (_, "POST", Some(Value::Object(fields))) if !fields.is_empty() => {}
            (_, "POST", _) => {
                return Err(format!(
                    "POST case {index} must match at least one JSON request field"
                ));
            }
            _ => return Err(format!("case {index} has an unsupported request matcher")),
        }
        if let Some(runtime_match) = case.runtime_match {
            let Some(Value::Object(fields)) = &case.request else {
                return Err(format!(
                    "case {index} runtime matcher needs a GraphQL request"
                ));
            };
            let operation = fields.get("operationName").and_then(Value::as_str);
            let Some(Value::Object(variables)) = fields.get("variables") else {
                return Err(format!(
                    "case {index} runtime matcher needs exact variables"
                ));
            };
            if route.path != "/linear/graphql"
                || route.method != "POST"
                || runtime_match != RuntimeMatch::WorkspaceUpdatedAtGte
                || !matches!(
                    operation,
                    Some("WorkspaceProjects" | "WorkspaceIssues" | "SummaryInitiatives")
                )
                || variables.contains_key("filter")
            {
                return Err(format!("case {index} has an unsupported runtime matcher"));
            }
        }
    }
    Ok(())
}

fn handle_connection(
    stream: TcpStream,
    routes: &mut [Route],
    unexpected: &mut usize,
    identity: &ServiceIdentity,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("set request timeout: {error}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("set response timeout: {error}"))?;
    let mut stream = stream;
    let request = match read_request(&mut stream) {
        Ok(request) => request,
        Err(RequestError::Bad(message)) => {
            *unexpected = unexpected.saturating_add(1);
            write_response(&mut stream, 400, "text/plain", &message)?;
            return Ok(());
        }
        Err(RequestError::Io(error)) => return Err(format!("read request: {error}")),
    };

    if request.method == "GET" && request.path == "/_fixture/status" {
        let body = status_body(routes, *unexpected, identity);
        write_response(&mut stream, 200, "application/json", &body)?;
        return Ok(());
    }

    match reply_for(&request, routes) {
        Ok(response) => write_response(
            &mut stream,
            response.status,
            &response.content_type,
            &response.body,
        ),
        Err(message) => {
            *unexpected = unexpected.saturating_add(1);
            write_response(&mut stream, 500, "text/plain", &message)
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Result<Request, RequestError> {
    let mut reader = BufReader::new(stream);
    let first_line = read_header_line(&mut reader)?;
    let first_read = first_line.len();
    if first_read == 0 || first_line.len() > MAX_HEADER_BYTES || !first_line.ends_with(b"\r\n") {
        return Err(RequestError::Bad("invalid request line".into()));
    }
    let request_line = std::str::from_utf8(&first_line[..first_line.len() - 2])
        .map_err(|_| RequestError::Bad("request line is not ASCII".into()))?;
    let mut pieces = request_line.split(' ');
    let method = pieces.next().unwrap_or_default();
    let target = pieces.next().unwrap_or_default();
    let version = pieces.next().unwrap_or_default();
    if pieces.next().is_some()
        || !matches!(method, "GET" | "POST")
        || !version.starts_with("HTTP/1.")
        || target.is_empty()
        || !target.starts_with('/')
        || target.contains('#')
    {
        return Err(RequestError::Bad("unsupported request line".into()));
    }

    let mut header_bytes = first_line.len();
    let mut content_length = None;
    let mut transfer_encoding = false;
    loop {
        let line = read_header_line(&mut reader)?;
        let count = line.len();
        header_bytes = header_bytes.saturating_add(count);
        if count == 0 || header_bytes > MAX_HEADER_BYTES || !line.ends_with(b"\r\n") {
            return Err(RequestError::Bad(
                "invalid or oversized HTTP headers".into(),
            ));
        }
        if line == b"\r\n" {
            break;
        }
        let line = std::str::from_utf8(&line[..line.len() - 2])
            .map_err(|_| RequestError::Bad("HTTP header is not ASCII".into()))?;
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| RequestError::Bad("malformed HTTP header".into()))?;
        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return Err(RequestError::Bad("duplicate content-length".into()));
            }
            content_length = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| RequestError::Bad("invalid content-length".into()))?,
            );
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            transfer_encoding = true;
        }
    }
    if transfer_encoding {
        return Err(RequestError::Bad("transfer encoding is unsupported".into()));
    }
    let content_length = content_length.unwrap_or(0);
    if content_length > MAX_REQUEST_BODY_BYTES {
        return Err(RequestError::Bad("request body exceeds size limit".into()));
    }
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body)?;
    Ok(Request {
        method: method.to_owned(),
        path: target.to_owned(),
        body,
    })
}

fn read_header_line<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, RequestError> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(line);
        }
        let take = available
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(available.len(), |index| index + 1);
        if line.len().saturating_add(take) > MAX_HEADER_BYTES {
            return Err(RequestError::Bad(
                "HTTP header line exceeds size limit".into(),
            ));
        }
        let ended = available[take - 1] == b'\n';
        line.extend_from_slice(&available[..take]);
        reader.consume(take);
        if ended {
            return Ok(line);
        }
    }
}

fn reply_for<'a>(request: &Request, routes: &'a mut [Route]) -> Result<&'a ResponseConfig, String> {
    let route = routes
        .iter_mut()
        .find(|route| route.method == request.method && route.path == request.path)
        .ok_or_else(|| format!("unexpected request {} {}", request.method, request.path))?;
    let case = route.cases.get(route.consumed).cloned().ok_or_else(|| {
        format!(
            "request after configured cases for {} {}",
            request.method, request.path
        )
    })?;
    let runtime_lower_bound = if case.runtime_match == Some(RuntimeMatch::WorkspaceUpdatedAtGte) {
        match &route.runtime_lower_bound {
            Some(frozen) => frozen.clone(),
            None => {
                let observed = read_runtime_lower_bound()?;
                route.runtime_lower_bound = Some(observed.clone());
                observed
            }
        }
    } else {
        String::new()
    };
    if let Some(expected) = &case.request {
        let actual: Value = serde_json::from_slice(&request.body)
            .map_err(|error| format!("request JSON did not parse: {error}"))?;
        let expected_fields = expected
            .as_object()
            .ok_or_else(|| "request matcher must be an object".to_owned())?;
        let actual_fields = actual
            .as_object()
            .ok_or_else(|| "request JSON must be an object".to_owned())?;
        for (key, value) in expected_fields {
            let matched = if key == "variables"
                && case.runtime_match == Some(RuntimeMatch::WorkspaceUpdatedAtGte)
            {
                match_workspace_delta_variables(value, actual_fields.get(key), &runtime_lower_bound)
            } else {
                actual_fields.get(key) == Some(value)
            };
            if !matched {
                return Err(format!(
                    "unexpected request field `{key}` for {} {}",
                    request.method, request.path
                ));
            }
        }
    } else if !request.body.is_empty() {
        return Err(format!(
            "unexpected request body for {} {}",
            request.method, request.path
        ));
    }
    route.consumed += 1;
    Ok(&route.cases[route.consumed - 1].response)
}

fn match_workspace_delta_variables(
    expected: &Value,
    actual: Option<&Value>,
    lower_bound: &str,
) -> bool {
    let (Some(expected), Some(actual)) = (expected.as_object(), actual.and_then(Value::as_object))
    else {
        return false;
    };
    if actual.len() != expected.len() + 1
        || expected
            .iter()
            .any(|(key, value)| actual.get(key) != Some(value))
    {
        return false;
    }
    let Some(Value::Object(filter)) = actual.get("filter") else {
        return false;
    };
    if filter.len() != 1 {
        return false;
    }
    let Some(Value::Object(updated_at)) = filter.get("updatedAt") else {
        return false;
    };
    if updated_at.len() != 1 {
        return false;
    }
    updated_at
        .get("gte")
        .and_then(Value::as_str)
        .is_some_and(|value| value == lower_bound)
}

fn read_runtime_lower_bound() -> Result<String, String> {
    let cache_path = env::var_os("IX_BOARD_CACHE_PATH")
        .map(std::path::PathBuf::from)
        .ok_or("fake provider cache path is unavailable")?;
    if cache_path.file_name().and_then(|name| name.to_str()) != Some("linear.sqlite3") {
        return Err("fake provider cache path has an unexpected name".into());
    }
    let handoff_path = cache_path.with_file_name("linear-delta-baseline.json");
    let metadata = fs::symlink_metadata(&handoff_path)
        .map_err(|error| format!("read private workspace baseline handoff: {error}"))?;
    if !metadata.file_type().is_file() || metadata.len() > 4096 {
        return Err("private workspace baseline handoff is not a small regular file".into());
    }
    let bytes = fs::read(&handoff_path)
        .map_err(|error| format!("read private workspace baseline handoff: {error}"))?;
    parse_runtime_baseline(&cache_path, &bytes)
}

fn parse_runtime_baseline(cache_path: &std::path::Path, bytes: &[u8]) -> Result<String, String> {
    let handoff: BaselineHandoff = serde_json::from_slice(&bytes)
        .map_err(|error| format!("parse private workspace baseline handoff: {error}"))?;
    if handoff.source != "fake-provider-force-refresh"
        || handoff.cache_path != cache_path.to_string_lossy()
        || handoff.fetched_at <= 0
        || handoff.snapshot_sha256.len() != 64
        || !handoff
            .snapshot_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || ix_board::workspace_updated_at_lower_bound(handoff.fetched_at).as_deref()
            != Some(handoff.lower_bound.as_str())
    {
        return Err(
            "private workspace baseline handoff does not match its force-refreshed snapshot".into(),
        );
    }
    Ok(handoff.lower_bound)
}

fn status_body(routes: &[Route], unexpected: usize, identity: &ServiceIdentity) -> String {
    let routes: Vec<Value> = routes
        .iter()
        .map(|route| {
            serde_json::json!({
                "method": route.method,
                "path": route.path,
                "consumed": route.consumed,
                "remaining": route.cases.len().saturating_sub(route.consumed),
            })
        })
        .collect();
    serde_json::json!({ "identity":identity, "routes": routes, "unexpected": unexpected })
        .to_string()
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        500 => "Internal Server Error",
        _ => "Fixture Response",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    )
    .and_then(|()| stream.write_all(body.as_bytes()))
    .map_err(|error| format!("write response: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn response() -> ResponseConfig {
        ResponseConfig {
            status: 200,
            content_type: "application/json".into(),
            body: "{}".into(),
        }
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn validates_provider_route_and_required_graphql_fields() {
        let valid = RouteConfig {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            cases: vec![CaseConfig {
                request: Some(serde_json::json!({
                    "operationName": "IssueRead",
                    "variables": {"id": "SWM-1"}
                })),
                runtime_match: None,
                response: response(),
            }],
        };
        assert!(validate_route(&valid).is_ok());

        let invalid = RouteConfig {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            cases: vec![CaseConfig {
                request: Some(serde_json::json!({"variables": {"id": "SWM-1"}})),
                runtime_match: None,
                response: response(),
            }],
        };
        assert!(validate_route(&invalid).is_err());
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn matches_only_declared_top_level_fields_and_consumes_cases_in_order() {
        let mut routes = vec![Route {
            method: "POST".into(),
            path: "/model/v1/responses".into(),
            cases: vec![CaseConfig {
                request: Some(serde_json::json!({"model": "gpt-6-luna", "input": []})),
                runtime_match: None,
                response: response(),
            }],
            consumed: 0,
            runtime_lower_bound: None,
        }];
        let request = Request {
            method: "POST".into(),
            path: "/model/v1/responses".into(),
            body: br#"{"model":"gpt-6-luna","input":[],"metadata":{"volatile":"ignored"}}"#
                .to_vec(),
        };
        assert_eq!(reply_for(&request, &mut routes).unwrap().body, "{}");
        assert_eq!(routes[0].consumed, 1);
        assert!(reply_for(&request, &mut routes).is_err());
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn status_reports_consumed_remaining_and_unexpected() {
        let routes = vec![Route {
            method: "GET".into(),
            path: "/github/repos/example/project".into(),
            cases: vec![CaseConfig {
                request: None,
                runtime_match: None,
                response: response(),
            }],
            consumed: 0,
            runtime_lower_bound: None,
        }];
        let identity = ServiceIdentity {
            challenge: "c".repeat(64),
            config_sha256: "d".repeat(64),
            pid: 42,
        };
        let status: Value = serde_json::from_str(&status_body(&routes, 2, &identity)).unwrap();
        assert_eq!(status["routes"][0]["remaining"], 1);
        assert_eq!(status["routes"][0]["consumed"], 0);
        assert_eq!(status["unexpected"], 2);
        assert_eq!(status["identity"], serde_json::to_value(identity).unwrap());
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn workspace_delta_matcher_allows_only_one_runtime_updated_at_lower_bound() {
        let expected = serde_json::json!({
            "operationName":"WorkspaceIssues",
            "variables":{"first":50,"relationFirst":10,"after":null,"includeArchived":false}
        });
        let lower_bound = "2026-12-31T23:55:00Z";
        let route = || Route {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            cases: vec![CaseConfig {
                request: Some(expected.clone()),
                runtime_match: Some(RuntimeMatch::WorkspaceUpdatedAtGte),
                response: response(),
            }],
            consumed: 0,
            runtime_lower_bound: Some(lower_bound.into()),
        };
        let request = |variables| Request {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            body: serde_json::json!({"operationName":"WorkspaceIssues","variables":variables})
                .to_string()
                .into_bytes(),
        };
        let variables = || {
            serde_json::json!({
                "first":50,"relationFirst":10,"after":null,"includeArchived":false,
                "filter":{"updatedAt":{"gte":lower_bound}}
            })
        };
        let mut accepted = vec![route()];
        assert!(reply_for(&request(variables()), &mut accepted).is_ok());
        assert_eq!(accepted[0].consumed, 1);

        let mut bad_stable = variables();
        bad_stable["first"] = serde_json::json!(49);
        let mut bad_filter = variables();
        bad_filter["filter"]["updatedAt"]["gt"] = serde_json::json!(lower_bound);
        let mut bad_time = variables();
        bad_time["filter"]["updatedAt"]["gte"] = serde_json::json!("not-a-time");
        let mut different_valid_time = variables();
        different_valid_time["filter"]["updatedAt"]["gte"] =
            serde_json::json!("2026-12-31T23:54:59Z");
        for invalid in [bad_stable, bad_filter, bad_time, different_valid_time] {
            let mut routes = vec![route()];
            assert!(reply_for(&request(invalid), &mut routes).is_err());
            assert_eq!(routes[0].consumed, 0);
        }
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn workspace_delta_matcher_is_refused_for_other_graphql_operations() {
        let route = RouteConfig {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            cases: vec![CaseConfig {
                request: Some(serde_json::json!({
                    "operationName":"IssueRead","variables":{"id":"SWM-1"}
                })),
                runtime_match: Some(RuntimeMatch::WorkspaceUpdatedAtGte),
                response: response(),
            }],
        };
        assert!(validate_route(&route).is_err());
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn workspace_delta_baseline_handoff_must_match_the_exact_snapshot_helper() {
        let cache = std::path::Path::new("/private/run/t/linear.sqlite3");
        let fetched_at = 1_800_000_000;
        let expected = ix_board::workspace_updated_at_lower_bound(fetched_at).unwrap();
        let baseline = serde_json::json!({
            "source":"fake-provider-force-refresh",
            "cache_path":cache.display().to_string(),
            "fetched_at":fetched_at,
            "lower_bound":expected,
            "snapshot_sha256":"a".repeat(64)
        });
        assert_eq!(
            parse_runtime_baseline(cache, &serde_json::to_vec(&baseline).unwrap()).unwrap(),
            expected
        );
        let mut mismatched = baseline;
        mismatched["lower_bound"] = serde_json::json!("2026-12-31T23:54:59Z");
        assert!(parse_runtime_baseline(cache, &serde_json::to_vec(&mismatched).unwrap()).is_err());
    }
}
