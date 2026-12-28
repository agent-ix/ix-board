// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;

#[test]
#[trace("FR-066-AC-12")]
fn socket_checks_real_peer_process_and_rejects_surplus_frames() {
    let pid = i32::try_from(std::process::id()).unwrap();
    let process = PathBuf::from(format!("/proc/{pid}"));
    let executable = fs::metadata(process.join("exe")).unwrap();
    let mut pin = RuntimePeer {
        pid,
        start_ticks: start_ticks(&process).unwrap(),
        executable_device: executable.dev(),
        executable_inode: executable.ino(),
    };
    let (mut client, server) = UnixStream::pair().unwrap();
    pin.executable_inode ^= 1;
    assert!(matches!(frame(&server, &pin), Err(ServiceError::Peer)));
    pin.executable_inode = executable.ino();
    pin.start_ticks ^= 1;
    assert!(matches!(frame(&server, &pin), Err(ServiceError::Peer)));
    pin.start_ticks = start_ticks(&process).unwrap();
    client.write_all(b"{}\n{}\n").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    assert!(matches!(frame(&server, &pin), Err(ServiceError::Peer)));
    let (mut client, server) = UnixStream::pair().unwrap();
    client.write_all(b"{}\n").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    assert_eq!(frame(&server, &pin).unwrap(), b"{}\n");
}

#[test]
#[trace("FR-066-AC-12")]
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
