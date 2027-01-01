// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Private Unix socket transport between a host service and one pinned local peer.

use std::{
    fs::{self, File, OpenOptions, Permissions},
    io::{BufRead, BufReader, Read, Write},
    net::Shutdown,
    os::{
        fd::AsRawFd,
        unix::{
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{Incoming, UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    time::Duration,
};

use ix_trace_rs::implements;
use rustix::{fs::OFlags, net::sockopt::socket_peercred, process::geteuid};
use serde::{Deserialize, de::DeserializeOwned};

const MAX_CONFIG: u64 = 8192;
pub(crate) const MAX_REQUEST: u64 = 512 * 1024;
const MAX_RESPONSE: usize = 8 * 1024 * 1024;
pub(crate) const FRAME_TIMEOUT: Duration = Duration::from_secs(5);

/// Why the transport refused, without naming what was offered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    /// The configuration cannot be read safely.
    Config,
    /// The endpoint cannot be bound, read or written.
    Socket,
    /// The peer or its frame is not the expected one.
    Peer,
}

/// The one process a host configuration lets in.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RuntimePeer {
    pub(crate) pid: i32,
    pub(crate) start_ticks: u64,
    pub(crate) executable_device: u64,
    pub(crate) executable_inode: u64,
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

/// Reads an owner-only JSON configuration from a private directory.
pub(crate) fn read_config<T: DeserializeOwned>(path: &Path) -> Result<T, Error> {
    let parent = private_directory(path).ok_or(Error::Config)?;
    let name = path.file_name().ok_or(Error::Config)?;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed())
        .open(anchored_path(&parent, name))
        .map_err(|_| Error::Config)?;
    let metadata = file.metadata().map_err(|_| Error::Config)?;
    if !metadata.is_file()
        || metadata.uid() != geteuid().as_raw()
        || metadata.mode() & 0o777 != 0o600
        || metadata.len() > MAX_CONFIG
    {
        return Err(Error::Config);
    }
    let mut bytes = Vec::new();
    file.take(MAX_CONFIG + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Config)?;
    if u64::try_from(bytes.len()).map_err(|_| Error::Config)? > MAX_CONFIG {
        return Err(Error::Config);
    }
    serde_json::from_slice(&bytes).map_err(|_| Error::Config)
}

/// Whether `socket` is named `<prefix><32 lowercase hex digits><suffix>`, one name per launch.
pub(crate) fn is_launch_socket(socket: &Path, prefix: &str, suffix: &str) -> bool {
    socket
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .and_then(|name| name.strip_prefix(prefix)?.strip_suffix(suffix))
        .is_some_and(|id| {
            id.len() == 32
                && id
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
}

fn start_ticks(process: &Path) -> Option<u64> {
    let stat = fs::read_to_string(process.join("stat")).ok()?;
    let (_, fields) = stat.rsplit_once(')')?;
    // The text after the command starts at stat field 3. Start time is field 22.
    fields.split_whitespace().nth(19)?.parse().ok()
}

impl RuntimePeer {
    /// Whether the configuration names a process at all.
    pub(crate) fn valid(&self) -> bool {
        self.pid > 0 && self.start_ticks != 0 && self.executable_inode != 0
    }

    #[implements("FR-066-AC-12", "FR-094-AC-1")]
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

/// A bound socket that is removed with its owner.
pub(crate) struct Listener {
    socket: UnixListener,
    path: PathBuf,
    identity: (u64, u64),
    _parent: File,
}

impl Listener {
    pub(crate) fn bind(socket: &Path) -> Result<Self, Error> {
        let parent = private_directory(socket).ok_or(Error::Socket)?;
        let name = socket.file_name().ok_or(Error::Socket)?;
        let path = anchored_path(&parent, name);
        let socket = UnixListener::bind(&path).map_err(|_| Error::Socket)?;
        let metadata = fs::symlink_metadata(&path).map_err(|_| Error::Socket)?;
        let listener = Self {
            socket,
            path,
            identity: (metadata.dev(), metadata.ino()),
            _parent: parent,
        };
        fs::set_permissions(&listener.path, Permissions::from_mode(0o600))
            .map_err(|_| Error::Socket)?;
        Ok(listener)
    }

    pub(crate) fn incoming(&self) -> Incoming<'_> {
        self.socket.incoming()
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

/// Reads the one bounded line the pinned peer sent.
pub(crate) fn frame(stream: &UnixStream, peer: &RuntimePeer) -> Result<Vec<u8>, Error> {
    if !peer.matches(stream) {
        return Err(Error::Peer);
    }
    stream
        .set_read_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| Error::Socket)?;
    let mut frame = Vec::new();
    let mut input = BufReader::new(stream.take(MAX_REQUEST + 1));
    let size = input
        .read_until(b'\n', &mut frame)
        .map_err(|_| Error::Peer)?;
    if frame.last() != Some(&b'\n')
        || u64::try_from(size).map_err(|_| Error::Peer)? > MAX_REQUEST
        || !input.fill_buf().map_err(|_| Error::Peer)?.is_empty()
        || !peer.matches(stream)
    {
        return Err(Error::Peer);
    }
    Ok(frame)
}

/// Writes one bounded response line and ends the connection's write side.
pub(crate) fn send(mut stream: UnixStream, response: &serde_json::Value) -> Result<(), Error> {
    let mut bytes = serde_json::to_vec(response).map_err(|_| Error::Socket)?;
    if bytes.len() >= MAX_RESPONSE {
        return Err(Error::Socket);
    }
    bytes.push(b'\n');
    stream
        .set_write_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| Error::Socket)?;
    stream.write_all(&bytes).map_err(|_| Error::Socket)?;
    stream.shutdown(Shutdown::Write).map_err(|_| Error::Socket)
}

/// Read an original-record endpoint payload under its shared profile, preserving its exact bytes.
/// The delimiter is one additional byte, excluded from the codec's payload allowance. Peer
/// authentication is transport identity only; the owner still qualifies current native permission.
#[implements("FR-1592-AC-7")]
pub(crate) fn record_frame(
    stream: &UnixStream,
    peer: &RuntimePeer,
    profile: ix_factory_contracts::codec::RecordProfile,
) -> Result<Vec<u8>, Error> {
    if !peer.matches(stream) {
        return Err(Error::Peer);
    }
    stream
        .set_read_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| Error::Socket)?;
    let payload_limit = profile.request_payload_limit();
    let wire_probe_limit = payload_limit.checked_add(2).ok_or(Error::Peer)?;
    let wire_probe_limit = u64::try_from(wire_probe_limit).map_err(|_| Error::Peer)?;
    let mut input = BufReader::new(stream.take(wire_probe_limit));
    let mut bytes = Vec::new();
    input
        .read_until(b'\n', &mut bytes)
        .map_err(|_| Error::Peer)?;
    if bytes.last() != Some(&b'\n')
        || bytes.len().checked_sub(1).ok_or(Error::Peer)? > payload_limit
        || !input.fill_buf().map_err(|_| Error::Peer)?.is_empty()
        || !peer.matches(stream)
    {
        return Err(Error::Peer);
    }
    bytes.pop();
    Ok(bytes)
}

/// Send exactly one original-record response under its endpoint-specific shared bound.
/// Bounds and one-line shape are checked before writing anything. Existing review endpoints
/// continue using `send` with their established independent limits.
#[implements("FR-1592-AC-7")]
pub(crate) fn send_record(
    mut stream: UnixStream,
    bytes: &[u8],
    profile: ix_factory_contracts::codec::RecordProfile,
) -> Result<(), Error> {
    if bytes.len() > profile.response_payload_limit() || bytes.contains(&b'\n') {
        return Err(Error::Socket);
    }
    stream
        .set_write_timeout(Some(FRAME_TIMEOUT))
        .map_err(|_| Error::Socket)?;
    stream.write_all(bytes).map_err(|_| Error::Socket)?;
    stream.write_all(b"\n").map_err(|_| Error::Socket)?;
    stream.shutdown(Shutdown::Write).map_err(|_| Error::Socket)
}

#[cfg(test)]
mod record_tests;
#[cfg(test)]
pub(crate) mod tests;
