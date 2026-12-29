// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    io,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{Mode, SCHEMA, Scope, dispatch};
use crate::{
    LinearGraphQlSource,
    fleet::{
        capacity::github_token,
        github::{GITHUB_GRAPHQL_URL, PullRequestReads},
    },
    host_socket::{self, Listener, RuntimePeer, frame, send},
    tracker::{GraphQl, LinearTracker},
};

const GITHUB_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    schema: u8,
    mode: Mode,
    socket: PathBuf,
    runtime: RuntimePeer,
    scope: Scope,
}

#[derive(Debug, thiserror::Error)]
pub(in crate::review) enum ServiceError {
    #[error("protected review provider configuration is unavailable or invalid")]
    Config,
    #[error("protected review provider socket is unavailable")]
    Socket,
    #[error("protected review runtime peer or frame was refused")]
    Peer,
    #[error("protected review provider credentials are unavailable")]
    Credential,
    #[error("{0}")]
    Provider(super::Refusal),
}

impl From<host_socket::Error> for ServiceError {
    fn from(error: host_socket::Error) -> Self {
        match error {
            host_socket::Error::Config => Self::Config,
            host_socket::Error::Socket => Self::Socket,
            host_socket::Error::Peer => Self::Peer,
        }
    }
}

impl Config {
    fn read(path: &Path) -> Result<Self, ServiceError> {
        let config: Self = host_socket::read_config(path)?;
        let suffix = match config.mode {
            Mode::Writer => "-writer.sock",
            Mode::Reader => "-reader.sock",
        };
        if config.schema != SCHEMA
            || !config.runtime.valid()
            || !config.scope.valid()
            || !host_socket::is_launch_socket(&config.socket, "review-", suffix)
        {
            return Err(ServiceError::Config);
        }
        Ok(config)
    }
}

#[implements("FR-066-AC-12")]
pub(in crate::review) fn serve(path: &Path) -> Result<(), ServiceError> {
    let config = Config::read(path)?;
    let listener = Listener::bind(&config.socket)?;
    // Trusted host credentials never enter the socket protocol. Instantiate
    // them after pinning the private endpoint and before serving either mode.
    let tracker =
        LinearTracker(LinearGraphQlSource::from_env().map_err(|_| ServiceError::Credential)?);
    let token = github_token().ok_or(ServiceError::Credential)?;
    serve_connections(listener.incoming(), &config, &tracker, &|url| {
        PullRequestReads::new(GITHUB_GRAPHQL_URL, Some(token.clone()), GITHUB_TIMEOUT)
            .protected_review_head(url)
    })
}

#[implements("FR-066-AC-12")]
fn serve_connections(
    incoming: impl IntoIterator<Item = io::Result<UnixStream>>,
    config: &Config,
    tracker: &LinearTracker<impl GraphQl>,
    read_head: &impl Fn(&str) -> Result<String, String>,
) -> Result<(), ServiceError> {
    for incoming in incoming {
        let stream = incoming.map_err(|_| ServiceError::Socket)?;
        let request = match frame(&stream, &config.runtime) {
            Ok(request) => request,
            Err(host_socket::Error::Peer) => continue,
            Err(error) => return Err(error.into()),
        };
        let result = dispatch(&request, config.mode, &config.scope, tracker, read_head)
            .map_err(ServiceError::Provider)
            .and_then(|response| Ok(send(stream, &response)?));
        // A writer process is single use even if the provider outcome was lost.
        // The pinned runtime may reread its durable writer outcome if it could
        // not commit a snapshot, even after the reader sent a successful result.
        if config.mode == Mode::Writer {
            return result;
        }
    }
    Err(ServiceError::Socket)
}

#[cfg(test)]
mod tests;
