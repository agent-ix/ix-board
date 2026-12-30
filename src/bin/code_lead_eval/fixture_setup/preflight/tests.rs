// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{os::unix::net::UnixListener, path::PathBuf};

use ix_trace_rs::trace;
use serde_json::json;

use super::*;

struct Fixture {
    root: tempfile::TempDir,
    executable: PathBuf,
    socket: PathBuf,
    _listener: UnixListener,
    program: Value,
    github: Value,
    tracker: Value,
    queue: Value,
    receipt_help: &'static str,
    hooks_match: bool,
    checks: Vec<Precondition>,
}

const PROGRAM: &str = "AIDLC_SW1500_PREFLIGHT";
const COORDINATOR: &str = "titan:swm1500-preflight:coordinator";
const LANE: &str = "titan:swm1500-preflight:lead";
const REPO: &str = "agent-ix/qualification";
const PURPOSE: &str = "Writable qualification fixture for the assigned tickets";
const RECEIPT_HELP: &str = "Usage: agent-msg fleet-receipt --recipient <RECIPIENT> --original <ORIGINAL> --attempt <ATTEMPT>";
const ASSIGN_HELP: &str = "Usage: ix-board fleet assign --program <PROGRAM> <LANE> <REFS>...";

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let executable = root.path().join("board");
        fs::write(&executable, b"test executable").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o500)).unwrap();
        let socket = root.path().join("herdr.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let fixture = Self {
            root,
            executable,
            socket,
            _listener: listener,
            program: json!({
                "program": PROGRAM, "coordinator": COORDINATOR, "lanes": [{"address": LANE}],
                "repos": [{"name": REPO, "purpose": PURPOSE}]
            }),
            github: json!({"full_name": REPO, "private": true, "archived": false, "push": true}),
            tracker: json!({"decision": {"state": "available", "blockers": []}}),
            queue: json!({
                "source_error": null, "store": {"available": true},
                "capacity_units": 4, "free_units": 0, "queue_hold": null
            }),
            receipt_help: RECEIPT_HELP,
            hooks_match: true,
            checks: Vec::new(),
        };
        fs::create_dir(fixture.home()).unwrap();
        fs::set_permissions(fixture.home(), fs::Permissions::from_mode(0o700)).unwrap();
        fixture.write_trust("trusted");
        fixture
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("codex")
    }

    fn checkout(&self) -> PathBuf {
        self.root.path().join("checkout")
    }

    fn write_trust(&self, trust: &str) {
        fs::write(
            self.home().join("config.toml"),
            format!(
                "[projects.\"{}\"]\ntrust_level = \"{trust}\"\n",
                self.checkout().display()
            ),
        )
        .unwrap();
    }

    fn break_at(&mut self, check: Precondition) {
        match check {
            Precondition::ExecutablePins => {
                fs::set_permissions(&self.executable, fs::Permissions::from_mode(0o700)).unwrap();
                fs::write(&self.executable, b"replaced executable").unwrap();
            }
            Precondition::PrivateCodexHome => {
                fs::set_permissions(self.home(), fs::Permissions::from_mode(0o755)).unwrap()
            }
            Precondition::CodexFolderTrust => self.write_trust("untrusted"),
            Precondition::CodexHookReview => self.hooks_match = false,
            Precondition::PrivateHerdrSocket => {
                fs::remove_file(&self.socket).unwrap();
                fs::write(&self.socket, "").unwrap();
            }
            Precondition::WritableRepository => {
                self.program["repos"][0]["purpose"] = json!("Read-only scoped fixture evidence")
            }
            Precondition::TrackerGate => {
                self.tracker["decision"] =
                    json!({"state": "local_window_held", "blockers": ["window"]});
            }
            Precondition::BuildQueue => self.queue["store"]["available"] = json!(false),
            Precondition::FleetEpochRoute => self.receipt_help = "Usage: agent-msg inbox",
        }
    }
}

impl PreflightChecks for Fixture {
    fn check(&mut self, check: Precondition) -> Result<(), String> {
        self.checks.push(check);
        match check {
            Precondition::ExecutablePins => executable_pin(
                &self.executable,
                &format!("{:x}", Sha256::digest(b"test executable")),
            ),
            Precondition::PrivateCodexHome => private_codex_home(self.root.path(), &self.home()),
            Precondition::CodexFolderTrust => trusted_folder(
                &fs::read_to_string(self.home().join("config.toml")).unwrap(),
                &self.checkout(),
            ),
            Precondition::CodexHookReview => self
                .hooks_match
                .then_some(())
                .ok_or_else(|| "native hook review differs from the pinned inventory".into()),
            Precondition::PrivateHerdrSocket => {
                private_herdr_socket(self.root.path(), &self.socket)
            }
            Precondition::WritableRepository => {
                writable_repository(&self.program, &self.github, REPO, PURPOSE)
            }
            Precondition::TrackerGate => open_tracker(&self.tracker),
            Precondition::BuildQueue => reachable_build_queue(&self.queue),
            Precondition::FleetEpochRoute => fleet_epoch_route(
                &self.program,
                PROGRAM,
                COORDINATOR,
                LANE,
                ASSIGN_HELP,
                self.receipt_help,
            ),
        }
    }
}

#[test]
#[trace("FR-057-AC-28")]
fn each_failed_precondition_stops_before_launch_with_its_name() {
    for (index, check) in CHECKS.into_iter().enumerate() {
        let mut fixture = Fixture::new();
        fixture.break_at(check);
        let error = verify(&mut fixture).unwrap_err();
        assert_eq!(error.check, check);
        assert!(
            error
                .to_string()
                .starts_with(&format!("fixture preflight {}: ", check.name()))
        );
        assert_eq!(fixture.checks, CHECKS[..=index]);
    }
}

#[test]
fn complete_preflight_produces_one_launch_token_and_all_receipt_names() {
    let mut fixture = Fixture::new();
    let verified = verify(&mut fixture).unwrap();
    assert_eq!(fixture.checks, CHECKS);
    assert_eq!(
        verified.checks().collect::<Vec<_>>(),
        CHECKS.map(Precondition::name)
    );
}

#[test]
fn old_tracker_gate_does_not_treat_missing_or_held_status_as_open() {
    assert!(open_tracker(&json!({})).is_err());
    assert!(
        open_tracker(&json!({
            "decision": {"state": "local_window_held", "blockers": []}
        }))
        .is_err()
    );
}

#[test]
fn tracker_requires_both_admission_classes_on_the_new_surface() {
    let open = json!({"class": "operator", "admitted": true});
    let held = json!({"class": "background", "admitted": false, "decision": {"state": "local_window_held"}});
    assert!(open_tracker(&json!({"admission": [open.clone()]})).is_err());
    assert!(open_tracker(&json!({"admission": [open.clone(), held]})).is_err());
    assert!(
        open_tracker(&json!({
            "admission": [open, {"class": "background", "admitted": true}]
        }))
        .is_ok()
    );
}

#[test]
fn writable_purpose_cannot_substitute_for_push_permission() {
    let mut fixture = Fixture::new();
    fixture.github["push"] = json!(false);
    assert_eq!(
        verify(&mut fixture).unwrap_err().check,
        Precondition::WritableRepository
    );
}

#[test]
fn live_but_foreign_herdr_socket_is_not_accepted() {
    let fixture = Fixture::new();
    let other = tempfile::tempdir().unwrap();
    let path = other.path().join("herdr.sock");
    let _listener = UnixListener::bind(&path).unwrap();
    assert!(private_herdr_socket(fixture.root.path(), &path).is_err());
}

#[test]
fn a_live_socket_does_not_make_an_unscoped_provider_command_private() {
    let fixture = Fixture::new();
    let config = fixture.root.path().join("herdr.toml");
    let mut relay = Command::new("agent-msg");
    assert!(private_herdr_socket(fixture.root.path(), &fixture.socket).is_ok());
    assert!(private_herdr_command(&relay, &fixture.socket, &config).is_err());
    relay.env("HERDR_SOCKET_PATH", &fixture.socket);
    assert!(private_herdr_command(&relay, &fixture.socket, &config).is_err());
    relay.env("HERDR_CONFIG_PATH", &config);
    assert!(private_herdr_command(&relay, &fixture.socket, &config).is_ok());
}

#[test]
fn the_tracker_gate_requires_the_exact_private_cache() {
    let fixture = Fixture::new();
    let shared = fixture.root.path().join("shared.sqlite3");
    let copy = fixture.root.path().join("copy.sqlite3");
    fs::write(&shared, b"quota ledger").unwrap();
    fs::copy(&shared, &copy).unwrap();
    let mut status = fixture.tracker;
    status["cache_path"] = json!(shared);
    assert!(open_private_tracker(&status, &copy).is_err());
    status["cache_path"] = json!(copy);
    assert!(open_private_tracker(&status, &copy).is_ok());
}

#[test]
fn private_tracker_snapshot_includes_committed_wal_without_sharing_writes_or_refresh_lock() {
    let temp = tempfile::tempdir().unwrap();
    let shared = temp.path().join("active.sqlite3");
    let private = temp.path().join("fixture.sqlite3");
    let shared_refresh_lock = temp.path().join("active.sqlite3.refresh.lock");
    let lock = fs::File::create(&shared_refresh_lock).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).unwrap();
    let source = Connection::open(&shared).unwrap();
    source.execute_batch(
        "PRAGMA journal_mode = WAL; CREATE TABLE proof(value INTEGER); INSERT INTO proof VALUES (1);",
    ).unwrap();
    private_tracker_snapshot(&shared, &private).unwrap();
    let fixture = Connection::open(&private).unwrap();
    assert_eq!(
        fixture
            .query_row("SELECT value FROM proof", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        1
    );
    fixture.execute("UPDATE proof SET value = 2", []).unwrap();
    assert_eq!(
        source
            .query_row("SELECT value FROM proof", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        1
    );
}

#[test]
fn fleet_route_cannot_assign_via_a_different_roster() {
    let mut fixture = Fixture::new();
    fixture.program["coordinator"] = json!("titan:dev:unrelated");
    assert_eq!(
        verify(&mut fixture).unwrap_err().check,
        Precondition::FleetEpochRoute
    );
}
