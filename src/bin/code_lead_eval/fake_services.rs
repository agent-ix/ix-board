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

use std::{
    fs,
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseConfig {
    request: Option<Value>,
    response: ResponseConfig,
}

#[derive(Debug, Deserialize)]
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
}

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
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
    let case = route.cases.get(route.consumed).ok_or_else(|| {
        format!(
            "request after configured cases for {} {}",
            request.method, request.path
        )
    })?;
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
            if actual_fields.get(key) != Some(value) {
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
                response: response(),
            }],
        };
        assert!(validate_route(&valid).is_ok());

        let invalid = RouteConfig {
            method: "POST".into(),
            path: "/linear/graphql".into(),
            cases: vec![CaseConfig {
                request: Some(serde_json::json!({"variables": {"id": "SWM-1"}})),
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
                response: response(),
            }],
            consumed: 0,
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
                response: response(),
            }],
            consumed: 0,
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
}
