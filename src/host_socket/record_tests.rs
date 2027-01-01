// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Real Unix-stream framing capacity, without claiming native read or source authority.

use super::*;
use ix_factory_contracts::codec::RecordProfile;
use ix_trace_rs::trace;

#[test]
#[trace("FR-1592-AC-7")]
fn exact_record_request_bound_excludes_its_delimiter_and_preserves_payload() {
    let profile = RecordProfile::M29;
    let mut payload = b"{}".to_vec();
    payload.resize(profile.request_payload_limit(), b' ');
    let expected = payload.clone();
    let (mut client, server) = UnixStream::pair().unwrap();
    std::thread::scope(|threads| {
        let sending = threads.spawn(move || {
            client.set_write_timeout(Some(FRAME_TIMEOUT)).unwrap();
            client.write_all(&payload).unwrap();
            client.write_all(b"\n").unwrap();
            client.shutdown(Shutdown::Write).unwrap();
        });
        assert_eq!(
            record_frame(&server, &tests::current_peer(), profile).unwrap(),
            expected
        );
        sending.join().unwrap();
    });
}

#[test]
#[trace("FR-1592-AC-7")]
fn record_request_one_byte_over_bound_and_surplus_frame_refuse() {
    let profile = RecordProfile::M29;
    let mut oversized = vec![b' '; profile.request_payload_limit() + 1];
    oversized.push(b'\n');
    for bytes in [oversized, b"{}\n{}\n".to_vec()] {
        let (mut client, server) = UnixStream::pair().unwrap();
        std::thread::scope(|threads| {
            let sending = threads.spawn(move || {
                client.set_write_timeout(Some(FRAME_TIMEOUT)).unwrap();
                client.write_all(&bytes).unwrap();
                client.shutdown(Shutdown::Write).unwrap();
            });
            assert!(matches!(
                record_frame(&server, &tests::current_peer(), profile),
                Err(Error::Peer)
            ));
            sending.join().unwrap();
        });
    }
}

#[test]
#[trace("FR-1592-AC-7")]
fn each_maximum_profile_response_roundtrips_over_a_real_unix_stream() {
    for profile in [
        RecordProfile::M29,
        RecordProfile::PermissionMember,
        RecordProfile::PermissionGroup,
    ] {
        let mut payload = b"{}".to_vec();
        payload.resize(profile.response_payload_limit(), b' ');
        let expected = payload.clone();
        let (server, mut client) = UnixStream::pair().unwrap();
        client.set_read_timeout(Some(FRAME_TIMEOUT)).unwrap();
        std::thread::scope(|threads| {
            let sending = threads.spawn(move || send_record(server, &payload, profile));
            let mut wire = Vec::new();
            client.read_to_end(&mut wire).unwrap();
            assert_eq!(wire.pop(), Some(b'\n'));
            assert_eq!(wire, expected, "{profile:?}");
            sending.join().unwrap().unwrap();
        });
    }
}

#[test]
#[trace("FR-1592-AC-7")]
fn oversized_record_response_refuses_before_writing_any_payload() {
    let profile = RecordProfile::M29;
    let payload = vec![b' '; profile.response_payload_limit() + 1];
    let (server, mut client) = UnixStream::pair().unwrap();
    assert!(matches!(
        send_record(server, &payload, profile),
        Err(Error::Socket)
    ));
    let mut bytes = Vec::new();
    client.read_to_end(&mut bytes).unwrap();
    assert!(bytes.is_empty());
}
