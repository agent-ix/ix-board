// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs::{self, File, OpenOptions, Permissions},
    io::{self, BufRead, BufReader, Read, Write},
    net::Shutdown,
    os::{
        fd::AsRawFd,
        unix::{
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    time::Duration,
};

use ix_trace_rs::implements;
use rustix::{fs::OFlags, net::sockopt::socket_peercred, process::geteuid};
use serde::Deserialize;

use super::{Mode, SCHEMA, Scope, dispatch};
use crate::{
    LinearGraphQlSource,
    fleet::{
        capacity::github_token,
        github::{GITHUB_GRAPHQL_URL, PullRequestReads},
    },
    tracker::{GraphQl, LinearTracker},
};

const MAX_CONFIG: u64 = 8192;
const MAX_REQUEST: u64 = 512 * 1024;
const MAX_RESPONSE: usize = 8 * 1024 * 1024;
const FRAME_TIMEOUT: Duration = Duration::from_secs(5);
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuntimePeer {
    pid: i32,
    start_ticks: u64,
    executable_device: u64,
    executable_inode: u64,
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

fn private_directory(path: &Path) -> Option<File> {
    let parent = path.parent()?;
    if parent.canonicalize().ok()?.as_path() != parent {
        return None;
    }
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags((OFlags::DIRECTORY | OFlags::NOFOLLOW).bits().cast_signed())
        .open(parent)
        .ok()?;
    let metadata = directory.metadata().ok()?;
    (metadata.uid() == geteuid().as_raw() && metadata.mode() & 0o777 == 0o700).then_some(directory)
}

fn anchored_path(directory: &File, name: &std::ffi::OsStr) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", directory.as_raw_fd())).join(name)
}

impl Config {
    fn read(path: &Path) -> Result<Self, ServiceError> {
        let parent = private_directory(path).ok_or(ServiceError::Config)?;
        let name = path.file_name().ok_or(ServiceError::Config)?;
        let file = OpenOptions::new()
            .read(true)
            .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed())
            .open(anchored_path(&parent, name))
            .map_err(|_| ServiceError::Config)?;
        let metadata = file.metadata().map_err(|_| ServiceError::Config)?;
        if !metadata.is_file()
            || metadata.uid() != geteuid().as_raw()
            || metadata.mode() & 0o777 != 0o600
            || metadata.len() > MAX_CONFIG
        {
            return Err(ServiceError::Config);
        }
        let mut bytes = Vec::new();
        file.take(MAX_CONFIG + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| ServiceError::Config)?;
        if u64::try_from(bytes.len()).map_err(|_| ServiceError::Config)? > MAX_CONFIG {
            return Err(ServiceError::Config);
        }
        let config: Self = serde_json::from_slice(&bytes).map_err(|_| ServiceError::Config)?;
        let suffix = match config.mode {
            Mode::Writer => "-writer.sock",
            Mode::Reader => "-reader.sock",
        };
        let launch = config
            .socket
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .and_then(|name| name.strip_prefix("review-")?.strip_suffix(suffix));
        if config.schema != SCHEMA
            || config.runtime.pid <= 0
            || config.runtime.start_ticks == 0
            || config.runtime.executable_inode == 0
            || !config.scope.valid()
            || !launch.is_some_and(|id| {
                id.len() == 32
                    && id
                        .bytes()
                        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
            })
        {
            return Err(ServiceError::Config);
        }
        Ok(config)
    }
}

fn start_ticks(process: &Path) -> Option<u64> {
    let stat = fs::read_to_string(process.join("stat")).ok()?;
    let (_, fields) = stat.rsplit_once(')')?;
    // The text after the command starts at stat field 3. Start time is field 22.
    fields.split_whitespace().nth(19)?.parse().ok()
}

impl RuntimePeer {
    #[implements("FR-066-AC-12")]
    fn matches(&self, stream: &UnixStream) -> bool {
        let Ok(credentials) = socket_peercred(stream) else {
            return false;
        };
        if credentials.uid != geteuid() || credentials.pid.as_raw_pid() != self.pid {
            return false;
        }
        let process = PathBuf::from(format!("/proc/{}", self.pid));
        start_ticks(&process) == Some(self.start_ticks)
            && fs::metadata(process.join("exe")).is_ok_and(|executable| {
                executable.dev() == self.executable_device
                    && executable.ino() == self.executable_inode
            })
            && start_ticks(&process) == Some(self.start_ticks)
    }
}

struct Listener {
    socket: UnixListener,
    path: PathBuf,
    identity: (u64, u64),
    _parent: File,
}

impl Listener {
    fn bind(socket: &Path) -> Result<Self, ServiceError> {
        let parent = private_directory(socket).ok_or(ServiceError::Socket)?;
        let name = socket.file_name().ok_or(ServiceError::Socket)?;
        let path = anchored_path(&parent, name);
        let socket = UnixListener::bind(&path).map_err(|_| ServiceError::Socket)?;
        let metadata = fs::symlink_metadata(&path).map_err(|_| ServiceError::Socket)?;
        let listener = Self {
            socket,
            path,
            identity: (metadata.dev(), metadata.ino()),
            _parent: parent,
        };
        fs::set_permissions(&listener.path, Permissions::from_mode(0o600))
            .map_err(|_| ServiceError::Socket)?;
        Ok(listener)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if fs::symlink_metadata(&self.path)
            .is_ok_and(|metadata| (metadata.dev(), metadata.ino()) == self.identity)
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn frame(stream: &UnixStream, peer: &RuntimePeer) -> Result<Vec<u8>, ServiceError> {
    if !peer.matches(stream) {
        return Err(ServiceError::Peer);
    }
    stream
        .set_read_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| ServiceError::Socket)?;
    let mut frame = Vec::new();
    let mut input = BufReader::new(stream.take(MAX_REQUEST + 1));
    let size = input
        .read_until(b'\n', &mut frame)
        .map_err(|_| ServiceError::Peer)?;
    if frame.last() != Some(&b'\n')
        || u64::try_from(size).map_err(|_| ServiceError::Peer)? > MAX_REQUEST
        || !input.fill_buf().map_err(|_| ServiceError::Peer)?.is_empty()
        || !peer.matches(stream)
    {
        return Err(ServiceError::Peer);
    }
    Ok(frame)
}

fn send(mut stream: UnixStream, response: &serde_json::Value) -> Result<(), ServiceError> {
    let mut bytes = serde_json::to_vec(response).map_err(|_| ServiceError::Socket)?;
    if bytes.len() >= MAX_RESPONSE {
        return Err(ServiceError::Socket);
    }
    bytes.push(b'\n');
    stream
        .set_write_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| ServiceError::Socket)?;
    stream.write_all(&bytes).map_err(|_| ServiceError::Socket)?;
    stream
        .shutdown(Shutdown::Write)
        .map_err(|_| ServiceError::Socket)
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
    serve_connections(listener.socket.incoming(), &config, &tracker, &|url| {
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
            Err(ServiceError::Peer) => continue,
            Err(error) => return Err(error),
        };
        let result = dispatch(&request, config.mode, &config.scope, tracker, read_head)
            .map_err(ServiceError::Provider)
            .and_then(|response| send(stream, &response));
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
