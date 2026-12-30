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
fn swm1474_role_replay_resumed_role_collects_children_from_previous_home() {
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
    crate::role_state::replay_case(
        "child-in-previous-role-home-after-resume",
        "children_completed",
        if scoped
            .workers
            .iter()
            .all(|worker| worker.state == WorkerState::Completed)
        {
            "children_completed"
        } else {
            "children_unresolved"
        },
        &[],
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
fn swm1474_role_replay_keeps_duplicate_and_missing_children_unresolved() {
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
    crate::role_state::replay_case(
        "conflicting-duplicate-child-identities",
        "ambiguous",
        if scoped.workers.iter().any(|worker| {
            worker
                .issues
                .iter()
                .any(|issue| issue == "referenced_child_ambiguous")
        }) {
            "ambiguous"
        } else {
            "resolved"
        },
        &["one authoritative child identity"],
    );

    fs::remove_file(duplicate).unwrap();
    fs::remove_file(fixture.previous.join("sessions").join(CODER_ROLLOUT)).unwrap();
    let scoped = fixture.probe(Some(&fixture.scope));
    assert!(scoped.workers.iter().any(|worker| {
        worker
            .issues
            .iter()
            .any(|issue| issue == "referenced_child_missing")
    }));
    crate::role_state::replay_case(
        "missing-child-after-resume",
        "unknown",
        if scoped.workers.iter().any(|worker| {
            worker
                .issues
                .iter()
                .any(|issue| issue == "referenced_child_missing")
        }) {
            "unknown"
        } else {
            "resolved"
        },
        &["child rollout"],
    );
}

#[cfg(target_os = "linux")]
#[test]
#[trace("FR-057-AC-9", "FR-058-AC-2", "FR-058-AC-4")]
fn watcher_reads_role_history_through_the_production_recipient_probe() {
    use std::process::Command;

    let fixture = ResumedRole::new();
    let watcher_home = role_home(
        fixture.scope.role_home.parent().unwrap(),
        "watcher",
        r#"{"lane":"host:dev:coordinator","socket":"/tmp/test-herdr.sock"}"#,
    );
    let probe = fixture.home.path().join("probe-fixture");
    // Keep the probe protocol on fd 3, separate from the test harness output.
    fs::write(
        &probe,
        r#"#!/bin/sh
set -eu
[ "$#" -eq 3 ] && [ "$1" = __agent-probe ] && [ "$2" = --budget-ms ] || exit 2
export IX_BOARD_TEST_PROBE_BUDGET_MS="$3"
exec "$IX_BOARD_TEST_PROBE_BINARY" --exact agents::collect::role_home_tests::recipient_scan_fixture --ignored 3>&1 1>&2
"#,
    )
    .unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o700)).unwrap();

    let executable = std::env::current_exe().unwrap();
    let output = crate::agents::run_command(
        Command::new(&executable)
            .args([
                "--exact",
                "agents::collect::role_home_tests::recipient_watcher_fixture",
                "--ignored",
                "--nocapture",
            ])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", fixture.home.path())
            .env("CODEX_HOME", watcher_home)
            .env("IX_BOARD_TEST_RECIPIENT_HOME", &fixture.scope.role_home)
            .env("IX_BOARD_TEST_PROBE_BINARY", &executable),
        None,
        Duration::from_secs(15),
    )
    .unwrap();
    assert!(output.contains("recipient watcher verified"), "{output}");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "spawned by the recipient watcher regression with an isolated environment"]
fn recipient_watcher_fixture() {
    use crate::agents::codex_recipient::CodexProcess;
    use crate::agents::{Host, SystemHost};
    use std::io::Read;
    use std::process::{Command, Stdio};

    if std::env::var_os("IX_BOARD_TEST_PROBE_BINARY").is_none() {
        return;
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let request = ProbeRequest {
        sessions: vec![SessionQuery {
            kind: HarnessKind::Codex,
            session_id: PARENT.into(),
        }],
        ..Default::default()
    };
    let mut host = SystemHost::local().with_timeout(Duration::from_secs(8));
    host.local_probe_executable = Some(home.join("probe-fixture"));
    let ordinary = host.probe(&request).unwrap();
    let ordinary = &ordinary.sessions[PARENT];
    assert_eq!(ordinary.transcript_availability, Availability::available());
    assert_eq!(ordinary.workers.len(), 2);
    assert!(
        ordinary.workers.iter().all(|worker| {
            worker
                .issues
                .iter()
                .any(|issue| issue == "referenced_child_missing")
        }),
        "ordinary probe workers: {:?}",
        ordinary.workers
    );

    let role_home = std::env::var_os("IX_BOARD_TEST_RECIPIENT_HOME").unwrap();
    let mut recipient = Command::new("/bin/sh")
        .args(["-c", "printf R; read -r keep_alive"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .env_clear()
        .env("CODEX_HOME", role_home)
        .env("HERDR_SOCKET_PATH", SOCKET)
        .env("HERDR_PANE_ID", "w1:p2")
        .spawn()
        .unwrap();
    // Linux can return from spawn before /proc exposes the new environment.
    let mut ready = [0];
    recipient
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut ready)
        .expect("recipient reached its shell entry point");
    assert_eq!(&ready, b"R");
    let binding = relay_work_wire::Binding {
        address: LANE.into(),
        machine: "host".into(),
        kind: "codex".into(),
        session: PARENT.into(),
        pane: "w1:p2".into(),
        process_id: recipient.id(),
    };
    let process = CodexProcess::open(&binding).unwrap();
    let scoped = host.probe_codex_recipient(&binding, &request);
    drop(recipient.stdin.take());
    recipient.wait().unwrap();
    assert!(!process.still_current());
    let scoped = scoped.unwrap();
    let scoped = &scoped.sessions[PARENT];
    assert_eq!(scoped.transcript_availability, Availability::available());
    assert_eq!(scoped.lifecycle_availability, Availability::available());
    assert_eq!(scoped.workers.len(), 2);
    assert!(
        scoped
            .workers
            .iter()
            .all(|worker| worker.state == WorkerState::Completed),
        "recipient probe workers: {:?}",
        scoped.workers
    );
    println!("recipient watcher verified");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "serves the production probe protocol in the recipient watcher regression"]
fn recipient_scan_fixture() {
    use std::io::Write;

    let Ok(budget) = std::env::var("IX_BOARD_TEST_PROBE_BUDGET_MS") else {
        return;
    };
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let output = crate::agents::serve_probe_with_budget(
        std::io::stdin().lock(),
        &home,
        Duration::from_millis(budget.parse().unwrap()),
    )
    .unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open("/proc/self/fd/3")
        .unwrap()
        .write_all(output.as_bytes())
        .unwrap();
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
#[trace("FR-018-AC-20", "FR-057-AC-9", "FR-057-AC-12")]
fn protected_role_cache_accepts_owner_owned_0775_host_session_roots() {
    let fixture = ResumedRole::new();
    let codex = fixture.home.path().join(".codex");
    let sessions = codex.join("sessions");
    fs::set_permissions(&codex, fs::Permissions::from_mode(0o775)).unwrap();
    fs::set_permissions(&sessions, fs::Permissions::from_mode(0o775)).unwrap();
    let child = sessions.join("2026/10/18/rollout-role-host-child.jsonl");
    fs::write(
        &child,
        concat!(
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"host-child\",\"parent_thread_id\":\"role-parent\",\"agent_path\":\"/root/host-child\",\"source\":{\"subagent\":{\"thread_spawn\":{\"parent_thread_id\":\"role-parent\",\"depth\":1,\"agent_path\":\"/root/host-child\"}}}}}\n",
            "{\"type\":\"event_msg\",\"timestamp\":\"1970-01-01T00:00:01Z\",\"payload\":{\"type\":\"task_started\",\"turn_id\":\"host-turn\"}}\n",
            "{\"type\":\"event_msg\",\"timestamp\":\"1970-01-01T00:00:02Z\",\"payload\":{\"type\":\"task_complete\",\"turn_id\":\"host-turn\"}}\n"
        ),
    )
    .unwrap();
    for _ in 0..2 {
        let scoped = fixture.probe(Some(&fixture.scope));
        assert!(scoped.workers.iter().any(|worker| {
            worker.id.0 == "host-child" && worker.state == WorkerState::Completed
        }));
    }

    let mut availability = Availability::available();
    let mut budget = Budget {
        record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
        remaining: MAX_READ_BYTES,
        deadline: Instant::now() + Duration::from_secs(5),
    };
    let mut roots = Vec::new();
    let _ = super::codex_paths(
        fixture.home.path(),
        Some(&fixture.scope),
        &mut availability,
        &mut budget,
        &mut roots,
    );
    assert!(roots.contains(&sessions.canonicalize().unwrap()));
    let cache = super::codex_cache::CodexTerminalCache::open(
        &fixture.scope.role_home,
        LANE,
        roots,
        fixture.home.path(),
        &mut budget,
    )
    .unwrap();
    assert!(
        cache
            .get(&child, crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES)
            .is_some()
    );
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
