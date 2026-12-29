// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;

/// This process as the configured peer.
pub(crate) fn current_peer() -> RuntimePeer {
    let pid = i32::try_from(std::process::id()).unwrap();
    let process = PathBuf::from(format!("/proc/{pid}"));
    let executable = fs::metadata(process.join("exe")).unwrap();
    RuntimePeer {
        pid,
        start_ticks: start_ticks(&process).unwrap(),
        executable_device: executable.dev(),
        executable_inode: executable.ino(),
    }
}

#[test]
#[trace("FR-066-AC-12", "FR-094-AC-1")]
fn socket_checks_real_peer_process_and_rejects_surplus_frames() {
    let pin = current_peer();
    let wrong_executable = RuntimePeer {
        executable_inode: pin.executable_inode ^ 1,
        ..pin
    };
    let wrong_start = RuntimePeer {
        start_ticks: pin.start_ticks ^ 1,
        ..pin
    };
    let (mut client, server) = UnixStream::pair().unwrap();
    assert!(matches!(
        frame(&server, &wrong_executable),
        Err(Error::Peer)
    ));
    assert!(matches!(frame(&server, &wrong_start), Err(Error::Peer)));
    client.write_all(b"{}\n{}\n").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    assert!(matches!(frame(&server, &pin), Err(Error::Peer)));
    let (mut client, server) = UnixStream::pair().unwrap();
    client.write_all(b"{}\n").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    assert_eq!(frame(&server, &pin).unwrap(), b"{}\n");
}

#[test]
#[trace("FR-066-AC-12", "FR-094-AC-1")]
fn socket_is_private_and_removed_after_service_exit() {
    let tmp = tempfile::tempdir().unwrap();
    fs::set_permissions(tmp.path(), Permissions::from_mode(0o700)).unwrap();
    let path = tmp
        .path()
        .join("review-0123456789abcdef0123456789abcdef-writer.sock");
    let listener = Listener::bind(&path).unwrap();
    assert_eq!(fs::symlink_metadata(&path).unwrap().mode() & 0o777, 0o600);
    assert!(Listener::bind(&path).is_err());
    drop(listener);
    assert!(!path.exists());
    fs::set_permissions(tmp.path(), Permissions::from_mode(0o755)).unwrap();
    assert!(Listener::bind(&path).is_err());
}

#[test]
#[trace("FR-066-AC-12", "FR-094-AC-1")]
fn authenticated_oversize_frame_is_refused() {
    let (mut client, server) = UnixStream::pair().unwrap();
    let limit = usize::try_from(MAX_REQUEST).unwrap();
    let mut request = vec![b' '; limit];
    request.push(b'\n');
    std::thread::scope(|threads| {
        let sending = threads.spawn(move || {
            client.set_write_timeout(Some(FRAME_TIMEOUT)).unwrap();
            client.write_all(&request).unwrap();
            client.shutdown(Shutdown::Write).unwrap();
        });
        assert!(matches!(frame(&server, &current_peer()), Err(Error::Peer)));
        sending.join().unwrap();
    });
}
