// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use ix_trace_rs::trace;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};

use super::*;

const NOW_MS: i64 = 1_798_770_000_000;
const CHALLENGE: &str = "1616161616161616161616161616161616161616161616161616161616161616";
const STOP: &[u8] = br#"{
    "hook_event_name":"Stop","stop_hook_active":false,
    "session_id":"01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7","turn_id":"turn-17"
}
"#;

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_runner_uses_the_checked_inode_and_original_bytes() {
    const CHILD: &str = "IX_BOARD_HOSTED_PINNED_LAUNCHER_TEST";
    if std::env::var_os(CHILD).is_none() {
        let clock = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
        let cutoff = Duration::new(
            clock.tv_sec.try_into().unwrap(),
            clock.tv_nsec.try_into().unwrap(),
        ) + Duration::from_secs(10);
        let test = module_path!().split_once("::").unwrap().1;
        let outcome = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("{test}::hosted_stop_runner_uses_the_checked_inode_and_original_bytes"),
            ])
            .process_group(0)
            .env(CHILD, "worker")
            .env(
                "IX_BOARD_HALT_DEADLINE_MONOTONIC_NS",
                cutoff.as_nanos().to_string(),
            )
            .output()
            .unwrap();
        let output = String::from_utf8_lossy(&outcome.stdout);
        assert!(
            outcome.status.success() && output.contains("1 passed"),
            "{output}"
        );
        return;
    }

    let directory = tempfile::tempdir().unwrap();
    let installed = directory.path().join("cat");
    let retired = directory.path().join("retired");
    fs::create_dir(&retired).unwrap();
    fs::copy("/bin/cat", &installed).unwrap();
    let launcher = File::open(&installed).unwrap();
    // Keep the original basename for multicall coreutils executables.
    fs::rename(&installed, retired.join("cat")).unwrap();
    fs::write(&installed, b"\x7fELF").unwrap();
    fs::set_permissions(&installed, fs::Permissions::from_mode(0o700)).unwrap();

    let mut command = pinned_command(&launcher, &installed).unwrap();
    assert_eq!(
        review_authority::hosted_callback(&mut command, STOP, |bytes| {
            (bytes == STOP).then_some(())
        }),
        Some(())
    );

    let refused = File::open(&installed).unwrap();
    let mut command = pinned_command(&refused, &installed).unwrap();
    assert_eq!(
        review_authority::hosted_callback(&mut command, STOP, |_| Some(())),
        None
    );
}

fn expected() -> Value {
    json!({
        "case":"case-7", "ticket":"TEST-1305", "repository":"agent-ix/example-repo",
        "lane":"example:qualification:lead", "controller_session":"lead-assignment-2",
        "controller_generation":2, "assignment_generation":5, "case_revision":8,
        "candidate":"9e2bb88f3f2c64a27d98a2cc5307bb770841b5f0",
        "hook_id":"stop:0:/etc/codex/hooks.json",
        "placement":{"sandbox_id":"sandbox-17", "workload_uid":"pod-b2",
            "supervisor_uid":"supervisor-1", "gate_fence":4}
    })
}

fn fixture() -> (Expected, Event, Value, String, Ed25519KeyPair) {
    let expected: Expected = serde_json::from_value(expected()).unwrap();
    let event: Event = serde_json::from_slice(STOP).unwrap();
    let digest = format!("{:x}", Sha256::digest(STOP));
    let mut payload = self::expected();
    for (key, value) in [
        ("schema", json!(1)),
        ("authority_kind", json!("hosted_openshell_turn")),
        ("native_session_id", json!(event.session_id)),
        ("turn_id", json!("turn-17")),
        ("hook_input_sha256", json!(digest)),
        ("challenge", json!(CHALLENGE)),
        ("expires_at_ms", json!(NOW_MS + 250)),
    ] {
        payload[key] = value;
    }
    let key = Ed25519KeyPair::from_seed_unchecked(&[1; 32]).unwrap();
    (expected, event, payload, digest, key)
}

fn signed(key: &Ed25519KeyPair, payload: &Value) -> Value {
    let bytes = serde_json::to_vec(payload).unwrap();
    json!({"payload":encode_hex(&bytes), "signature":encode_hex(key.sign(&bytes).as_ref())})
}

fn authenticate(callback: &Value, key: &Ed25519KeyPair) -> Option<Readback> {
    let public = key.public_key().as_ref().try_into().unwrap();
    Readback::authenticate(&serde_json::to_vec(callback).unwrap(), public)
}

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_accepts_only_the_exact_fresh_signed_tuple() {
    let (expected, event, payload, digest, key) = fixture();
    let deadline = Instant::now() + Duration::from_secs(5);
    let check = |payload: &Value| {
        authenticate(&signed(&key, payload), &key).is_some_and(|reply| {
            reply.matches(&expected, &event, &digest, CHALLENGE, NOW_MS, deadline)
        })
    };
    assert!(
        check(&payload),
        "the current signature and authority tuple qualify"
    );

    for (pointer, wrong) in [
        ("/schema", json!(2)),
        ("/authority_kind", json!("native_session")),
        ("/case", json!("case-8")),
        ("/ticket", json!("TEST-1325")),
        ("/repository", json!("agent-ix/other")),
        ("/lane", json!("example:qualification:other")),
        ("/controller_session", json!("lead-assignment-3")),
        ("/controller_generation", json!(1)),
        ("/assignment_generation", json!(4)),
        ("/case_revision", json!(7)),
        (
            "/candidate",
            json!("9e2bb88f3f2c64a27d98a2cc5307bb770841b5f1"),
        ),
        (
            "/native_session_id",
            json!("01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f8"),
        ),
        ("/turn_id", json!("turn-16")),
        ("/hook_id", json!("stop:1:/etc/codex/hooks.json")),
        ("/placement/sandbox_id", json!("sandbox-16")),
        ("/placement/workload_uid", json!("pod-b1")),
        ("/placement/supervisor_uid", json!("supervisor-2")),
        ("/placement/gate_fence", json!(3)),
        ("/placement/gate_fence", json!("4")),
        ("/challenge", json!("1616")),
        ("/expires_at_ms", json!(NOW_MS)),
        ("/expires_at_ms", json!(NOW_MS + 1251)),
    ] {
        let mut changed = payload.clone();
        *changed.pointer_mut(pointer).unwrap() = wrong;
        assert!(!check(&changed), "a signed mismatch at {pointer} must hold");
    }

    let reserialized = serde_json::to_vec(&serde_json::from_slice::<Value>(STOP).unwrap()).unwrap();
    let mut changed = payload;
    changed["hook_input_sha256"] = json!(format!("{:x}", Sha256::digest(reserialized)));
    assert!(
        !check(&changed),
        "the digest covers the unmodified input bytes"
    );
}

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_checks_signed_placement_and_accepts_an_exact_initial_revision() {
    let (_, event, mut payload, digest, key) = fixture();
    let mut root_pin = expected();
    root_pin.as_object_mut().unwrap().remove("placement");
    root_pin["case_revision"] = json!(0);
    root_pin["gate_fence"] = json!(4);
    let expected: Expected = serde_json::from_value(root_pin).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let check = |payload: &Value| {
        authenticate(&signed(&key, payload), &key).is_some_and(|reply| {
            reply.matches(&expected, &event, &digest, CHALLENGE, NOW_MS, deadline)
        })
    };

    assert!(
        !check(&payload),
        "a signed different case revision must hold"
    );
    payload["case_revision"] = json!(0);
    assert!(
        check(&payload),
        "the controller attests exact live UIDs for revision zero"
    );
    for (field, invalid) in [
        ("sandbox_id", json!("")),
        ("workload_uid", json!(" ")),
        ("supervisor_uid", json!(null)),
        ("gate_fence", json!(5)),
    ] {
        let mut changed = payload.clone();
        changed["placement"][field] = invalid;
        assert!(
            !check(&changed),
            "a signed invalid placement {field} must hold"
        );
    }
}

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_rejects_unbound_malformed_or_forged_callback() {
    let (_, _, payload, _, key) = fixture();
    let signed_reply = signed(&key, &payload);

    let impostor = Ed25519KeyPair::from_seed_unchecked(&[2; 32]).unwrap();
    assert!(authenticate(&signed(&impostor, &payload), &key).is_none());
    assert!(
        authenticate(&payload, &key).is_none(),
        "plain JSON proves nothing"
    );

    let mut absent_occurrence = payload.clone();
    absent_occurrence.as_object_mut().unwrap().remove("hook_id");
    assert!(authenticate(&signed(&key, &absent_occurrence), &key).is_none());
    let mut forged = signed_reply.clone();
    forged["payload"] = json!(encode_hex(&serde_json::to_vec(&absent_occurrence).unwrap()));
    assert!(authenticate(&forged, &key).is_none());
    let mut extra = signed_reply;
    extra["unrecognized"] = json!(true);
    assert!(authenticate(&extra, &key).is_none());
}

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_challenge_and_deadline_hold_a_replayed_signed_callback() {
    let (expected, event, payload, digest, key) = fixture();
    let proof = authenticate(&signed(&key, &payload), &key).unwrap();
    let next_challenge = "1717171717171717171717171717171717171717171717171717171717171717";
    assert!(!proof.matches(
        &expected,
        &event,
        &digest,
        next_challenge,
        NOW_MS,
        Instant::now() + Duration::from_secs(5),
    ));
    assert!(!proof.matches(
        &expected,
        &event,
        &digest,
        CHALLENGE,
        NOW_MS,
        Instant::now()
    ));
}

#[test]
#[trace("FR-057-AC-32")]
fn hosted_stop_refuses_workspace_configuration() {
    use std::os::unix::fs::PermissionsExt;

    let workspace = tempfile::tempdir().unwrap();
    std::fs::set_permissions(workspace.path(), std::fs::Permissions::from_mode(0o775)).unwrap();
    let temporary = tempfile::NamedTempFile::new_in(workspace.path()).unwrap();
    let assignment = assignment::Assignment {
        ticket: "TEST-1305".into(),
        repository: "agent-ix/example-repo".into(),
        lane: "example:qualification:lead".into(),
    };
    let key = Ed25519KeyPair::from_seed_unchecked(&[1; 32]).unwrap();
    let configured = json!({"schema":1,"launcher":"/usr/local/bin/aidlc",
        "verification_key":encode_hex(key.public_key().as_ref()),"expected":expected()});
    let configuration: Configuration = serde_json::from_value(configured.clone()).unwrap();
    assert!(configuration.expected.matches_assignment(&assignment));
    serde_json::to_writer(temporary.as_file(), &configured).unwrap();
    assert!(Configuration::read(temporary.path(), &assignment).is_none());
}
