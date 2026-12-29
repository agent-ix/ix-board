// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::agents::SessionQuery;
use crate::agents::lifecycle::count_workers;
use ix_trace_rs::trace;
use std::os::unix::fs::{PermissionsExt, symlink};

const LANE: &str = "host:dev:lead";
const SOCKET: &str = "/tmp/test-herdr.sock";
const PARENT: &str = "role-parent";
const PARENT_ROLLOUT: &str = "2026/10/18/rollout-role-parent.jsonl";
const CODER_ROLLOUT: &str = "2026/10/18/rollout-role-coder.jsonl";
const REVIEWER_ROLLOUT: &str = "2026/10/18/rollout-role-reviewer.jsonl";

const PARENT_RECORDS: &str =
    include_str!("../../../tests/fixtures/agents/codex_role_home/parent.jsonl");
const CODER_RECORDS: &str =
    include_str!("../../../tests/fixtures/agents/codex_role_home/coder.jsonl");
const REVIEWER_RECORDS: &str =
    include_str!("../../../tests/fixtures/agents/codex_role_home/reviewer.jsonl");

fn role_home(registry: &Path, name: &str, manifest: &str) -> PathBuf {
    let role = registry.join(name);
    let sessions = role.join("sessions");
    fs::create_dir_all(sessions.join("2026/10/18")).unwrap();
    for path in [&role, &sessions] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let binding = role.join(".codex-role-lane.json");
    fs::write(&binding, manifest).unwrap();
    fs::set_permissions(&binding, fs::Permissions::from_mode(0o600)).unwrap();
    role
}

struct ResumedRole {
    home: tempfile::TempDir,
    previous: PathBuf,
    scope: RoleHomeScope,
}

impl ResumedRole {
    fn new() -> Self {
        Self::with_host_sessions_link(false)
    }

    fn with_host_sessions_link(linked: bool) -> Self {
        let home = tempfile::tempdir().unwrap();
        let sessions = home.path().join(".codex/sessions");
        if linked {
            fs::create_dir_all(sessions.parent().unwrap()).unwrap();
            let actual = home.path().join("host-transcripts");
            fs::create_dir(&actual).unwrap();
            symlink(actual, &sessions).unwrap();
        }
        let parent = sessions.join(PARENT_ROLLOUT);
        fs::create_dir_all(parent.parent().unwrap()).unwrap();
        fs::write(&parent, PARENT_RECORDS).unwrap();
        let registry = home.path().join("role-homes");
        fs::create_dir(&registry).unwrap();
        fs::set_permissions(&registry, fs::Permissions::from_mode(0o700)).unwrap();

        let previous = role_home(
            &registry,
            "previous",
            r#"{"lane":"host:dev:lead","socket":"/tmp/test-herdr.sock"}"#,
        );
        let current = role_home(
            &registry,
            "current",
            r#"{"lane":"host:dev:lead","socket":"/tmp/test-herdr.sock","role":"code_lead","program":"TEST","hooks":["board_stop"]}"#,
        );
        for role in [&previous, &current] {
            symlink(&parent, role.join("sessions").join(PARENT_ROLLOUT)).unwrap();
        }
        fs::write(previous.join("sessions").join(CODER_ROLLOUT), CODER_RECORDS).unwrap();
        fs::write(
            previous.join("sessions").join(REVIEWER_ROLLOUT),
            REVIEWER_RECORDS,
        )
        .unwrap();

        Self {
            home,
            previous,
            scope: RoleHomeScope {
                role_home: current,
                socket: SOCKET.into(),
                lane: LANE.into(),
            },
        }
    }

    fn probe(&self, scope: Option<&RoleHomeScope>) -> SessionFiles {
        let request = ProbeRequest {
            sessions: vec![SessionQuery {
                kind: HarnessKind::Codex,
                session_id: PARENT.into(),
            }],
            ..Default::default()
        };
        collect_probe_for(self.home.path(), &request, Duration::from_secs(10), scope)
            .unwrap()
            .sessions
            .remove(PARENT)
            .unwrap()
    }
}

#[test]
#[trace("FR-018-AC-13", "FR-018-AC-14", "FR-018-AC-20", "FR-057-AC-9")]
fn resumed_role_collects_completed_children_from_same_lane_history() {
    let fixture = ResumedRole::new();
    let registry = fixture.scope.role_home.parent().unwrap();
    for (index, manifest) in [
        r#"{"lane":"host:dev:other","socket":"/tmp/test-herdr.sock"}"#,
        r#"{"lane":"host:dev:lead","socket":"/tmp/foreign-herdr.sock"}"#,
    ]
    .into_iter()
    .enumerate()
    {
        let unrelated = role_home(registry, &format!("foreign-{index}"), manifest);
        fs::write(
            unrelated.join("sessions").join(CODER_ROLLOUT),
            CODER_RECORDS,
        )
        .unwrap();
    }

    let host_only = fixture.probe(None);
    assert_eq!(host_only.workers.len(), 2);
    assert!(host_only.workers.iter().all(|worker| {
        worker
            .issues
            .iter()
            .any(|issue| issue == "referenced_child_missing")
    }));

    let scoped = fixture.probe(Some(&fixture.scope));
    assert_eq!(scoped.transcript_availability, Availability::available());
    assert_eq!(scoped.lifecycle_availability, Availability::available());
    assert_eq!(scoped.workers.len(), 2);
    assert!(
        scoped
            .workers
            .iter()
            .all(|worker| worker.state == WorkerState::Completed),
        "{:?}",
        scoped.workers
    );
    let counts = count_workers(
        &AgentId(PARENT.into()),
        &scoped.workers,
        scoped.lifecycle_availability,
    );
    assert_eq!((counts.direct, counts.nested), (Some(0), Some(0)));
}

#[test]
#[trace("FR-018-AC-14", "FR-018-AC-20", "FR-057-AC-9")]
fn configured_role_leaves_distinct_duplicate_and_missing_children_unresolved() {
    let fixture = ResumedRole::new();
    let duplicate = fixture.scope.role_home.join("sessions").join(CODER_ROLLOUT);
    fs::write(&duplicate, CODER_RECORDS).unwrap();

    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(scoped.workers.iter().any(|worker| {
        worker
            .issues
            .iter()
            .any(|issue| issue == "referenced_child_ambiguous")
    }));

    fs::remove_file(duplicate).unwrap();
    fs::remove_file(fixture.previous.join("sessions").join(CODER_ROLLOUT)).unwrap();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(scoped.workers.iter().any(|worker| {
        worker
            .issues
            .iter()
            .any(|issue| issue == "referenced_child_missing")
    }));
}

#[cfg(target_os = "linux")]
#[test]
#[trace("FR-057-AC-9", "FR-058-AC-2", "FR-058-AC-4")]
fn watcher_reads_a_resumed_roles_children_using_the_recipient_process() {
    use crate::agents::codex_recipient::CodexProcess;
    use std::process::{Command, Stdio};

    let fixture = ResumedRole::new();
    let mut recipient = Command::new("sh")
        .args(["-c", "read -r _"])
        .stdin(Stdio::piped())
        .env("CODEX_HOME", &fixture.scope.role_home)
        .env("HERDR_SOCKET_PATH", SOCKET)
        .env("HERDR_PANE_ID", "w1:p2")
        .spawn()
        .unwrap();
    let binding = relay_work_wire::Binding {
        address: LANE.into(),
        machine: "host".into(),
        kind: "codex".into(),
        session: PARENT.into(),
        pane: "w1:p2".into(),
        process_id: recipient.id(),
    };
    let process = CodexProcess::open(&binding).unwrap();
    let source = process.role_environment(&binding.pane).unwrap().unwrap();
    assert!(process.still_current());
    drop(recipient.stdin.take());
    recipient.wait().unwrap();
    assert!(!process.still_current());

    let host_only = fixture.probe(None);
    assert!(
        host_only
            .workers
            .iter()
            .all(|worker| worker.state != WorkerState::Completed)
    );
    let scoped = fixture.probe(Some(&RoleHomeScope {
        role_home: source.home.into(),
        socket: source.socket.into(),
        lane: binding.address,
    }));
    assert_eq!(scoped.lifecycle_availability, Availability::available());
    assert_eq!(scoped.workers.len(), 2);
    assert!(
        scoped
            .workers
            .iter()
            .all(|worker| worker.state == WorkerState::Completed)
    );
}

#[test]
#[trace("FR-018-AC-14", "FR-018-AC-20", "FR-057-AC-9")]
fn configured_role_skips_only_the_exact_host_rollout_alias() {
    let fixture = ResumedRole::new();
    let path = fixture
        .scope
        .role_home
        .join("sessions/2026/10/18/other.jsonl");
    symlink(
        fixture
            .home
            .path()
            .join(".codex/sessions")
            .join(PARENT_ROLLOUT),
        path,
    )
    .unwrap();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(
        scoped
            .lifecycle_availability
            .reasons
            .iter()
            .any(|reason| reason == "symlink_source_unsupported")
    );
}

#[test]
#[trace("FR-018-AC-13", "FR-018-AC-20", "FR-057-AC-9")]
fn configured_role_accepts_the_exact_alias_under_a_linked_host_sessions_root() {
    let fixture = ResumedRole::with_host_sessions_link(true);
    let scoped = fixture.probe(Some(&fixture.scope));
    assert_eq!(scoped.transcript_availability, Availability::available());
    assert_eq!(scoped.lifecycle_availability, Availability::available());
    assert_eq!(scoped.workers.len(), 2);
}

#[test]
#[trace("FR-018-AC-14", "FR-018-AC-20", "FR-057-AC-9")]
fn configured_role_outside_host_home_ignores_siblings_when_others_can_write_the_registry() {
    let mut fixture = ResumedRole::new();
    let external = tempfile::tempdir().unwrap();
    fs::set_permissions(external.path(), fs::Permissions::from_mode(0o755)).unwrap();
    let previous = external.path().join("previous");
    let current = external.path().join("current");
    fs::rename(&fixture.previous, previous).unwrap();
    fs::rename(&fixture.scope.role_home, &current).unwrap();
    fixture.scope.role_home = current;

    let scoped = fixture.probe(Some(&fixture.scope));
    assert_eq!(scoped.workers.len(), 2);
    assert!(
        scoped
            .workers
            .iter()
            .all(|worker| worker.state == WorkerState::Completed)
    );

    fs::set_permissions(external.path(), fs::Permissions::from_mode(0o770)).unwrap();
    fs::write(
        fixture
            .scope
            .role_home
            .join("sessions")
            .join(REVIEWER_ROLLOUT),
        REVIEWER_RECORDS,
    )
    .unwrap();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(scoped.workers.iter().any(|worker| {
        worker.id.0 == "role-reviewer" && worker.state == WorkerState::Completed
    }));
    assert!(scoped.workers.iter().any(|worker| {
        worker.agent_path.as_deref() == Some("/root/fixture_coder")
            && worker
                .issues
                .iter()
                .any(|reason| reason == "referenced_child_missing")
    }));
}

#[test]
#[trace("FR-018-AC-14", "FR-018-AC-20", "FR-057-AC-9")]
fn foreign_role_home_leaves_host_coverage_intact_but_same_lane_socket_conflicts_do_not() {
    let mut fixture = ResumedRole::new();
    fixture.scope.lane = "host:dev:other".into();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert_eq!(scoped.lifecycle_availability, Availability::available());
    assert_eq!(scoped.transcript_availability, Availability::available());
    assert_eq!(scoped.workers.len(), 2);
    assert!(scoped.workers.iter().all(|worker| {
        worker.state == WorkerState::Unknown
            && worker
                .issues
                .iter()
                .any(|reason| reason == "referenced_child_missing")
    }));

    fixture.scope.lane = LANE.into();
    fixture.scope.socket = "/tmp/wrong-herdr.sock".into();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(
        scoped
            .lifecycle_availability
            .reasons
            .iter()
            .any(|reason| reason == "role_home_binding_unavailable")
    );

    fixture.scope.socket = SOCKET.into();
    for invalid in [
        r#"{"lane":"not-a-lane","socket":"/tmp/test-herdr.sock"}"#,
        r#"{"lane":"host:dev:other","socket":"relative.sock"}"#,
    ] {
        fs::write(
            fixture.scope.role_home.join(".codex-role-lane.json"),
            invalid,
        )
        .unwrap();
        let scoped = fixture.probe(Some(&fixture.scope));
        assert!(
            scoped
                .lifecycle_availability
                .reasons
                .iter()
                .any(|reason| reason == "role_home_binding_unavailable")
        );
    }
}
