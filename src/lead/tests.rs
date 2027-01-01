// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::cache::{SnapshotCache, select_cache_path};
use ix_trace_rs::trace;
use serde_json::from_value;

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn registered_declared_stop_refuses_an_unresolved_role_before_accepting_halt() {
    use crate::role_state::{Role, TurnResult};

    let (program, work, snapshot) = fixture();
    let mut report = decide(
        LANE,
        &program,
        &work,
        &snapshot,
        NOW,
        &evidence::Pulls::new(),
    )
    .unwrap();
    report.declared_evaluation =
        Some(json!({"lane":{"resolution":"matched","effect":{"result":"allow"}}}));
    report.declared_role_result = Some(TurnResult::Terminal);
    let assignment = crate::halt::Facts {
        tickets: [(
            "QSL-1".into(),
            crate::halt::TicketFacts {
                done: ["linear:QSL-1".into()].into(),
                ..Default::default()
            },
        )]
        .into(),
        ..Default::default()
    };
    let context = crate::halt::Context {
        program: "QSL",
        lane: LANE,
        session: "session",
        child: None,
    };
    for (result, next, permits) in [
        (TurnResult::Unknown, None, false),
        (TurnResult::Move, Some("assign"), false),
        (TurnResult::Ambiguous, None, false),
        (TurnResult::NoApplicableTransition, None, false),
        (TurnResult::Waiting, None, false),
        (TurnResult::Terminal, None, true),
    ] {
        let message = format!(
            "ROLE_STATE {}\nHALT {}",
            json!({"role":"code_lead","state":"Closed","result":result,"next_move":next}),
            json!({"ticket":"QSL-1","state":"done","evidence":"linear:QSL-1"})
        );
        let raw = json!({"hook_event_name":"Stop","stop_hook_active":false,"session_id":"session","last_assistant_message":message}).to_string();
        let (_, event) = read_stop_event(raw.as_bytes(), true).unwrap();
        let check = role_stop::Check::read_declared(Role::CodeLead, Some(&event), false).unwrap();
        let refusal = declared_stop_refusal(&report, true, check.result);
        let refusal = check.refusal().or(refusal.as_deref());
        let facts = refusal.map_or(Ok(&assignment), Err);
        assert_eq!(
            event
                .halt
                .check_with_journal(&context, facts, refusal, |events| {
                    assert_eq!(
                        events.iter().any(|event| event["outcome"] == "accepted"),
                        permits
                    );
                    assert_eq!(
                        events.last().unwrap()["action"],
                        if permits { "allow" } else { "refuse" }
                    );
                    Ok(())
                })
                .is_none(),
            permits
        );
    }
    assert!(declared_stop_refusal(&report, false, Some(TurnResult::Terminal)).is_some());
}

#[test]
#[trace("FR-057-AC-18")]
fn configured_codex_role_stop_uses_only_the_remaining_hook_budget() {
    assert_eq!(
        managed_code_lead_stop(Some(crate::role_state::Role::CodeLead), false, true),
        true
    );
    assert_eq!(
        managed_code_lead_stop(Some(crate::role_state::Role::CodeLead), false, false),
        false
    );
    assert_eq!(
        managed_code_lead_stop(Some(crate::role_state::Role::CodeLead), true, true),
        false
    );
    assert_eq!(
        managed_code_lead_stop(Some(crate::role_state::Role::Coder), false, true),
        false
    );
}

pub(super) const LANE: &str = "draco:QSL:code";
pub(super) const NOW: i64 = 5_000_000;

pub(super) fn fixture() -> (ProgramScope, Snapshot, WorkspaceSnapshot) {
    let program = from_value(json!({
        "version":1,"program":"QSL","lanes":[{"address":LANE,"slots":1}],
        "scope":{"refs":[{"kind":"project","id":"p"}],"set_by":"planner","set_at_ms":42}
    }))
    .unwrap();
    let work = from_value(json!({
        "version":3,"observed_at_ms":NOW,
        "binding":{"machine":"draco","pane":"pane","session":"session","process_id":11,
            "kind":"codex","address":LANE},
        "assignments":[],"paused":null,
        "scope":{"refs":[{"kind":"ticket","id":"QSL-1"},{"kind":"ticket","id":"QSL-3"},
            {"kind":"ticket","id":"QSL-2"}],"set_by":"planner","set_at_ms":42}
    }))
    .unwrap();
    let project = from_value(json!({
        "id":"p","identifier":null,"name":"Parser","updated_at":null,"description":"",
        "content":null,"status":"Started","priority":0,"sort_order":0.0,
        "target_date":null,"team_keys":[],"milestones":[],"initiatives":[]
    }))
    .unwrap();
    let issues = (1..=3)
        .map(|n| {
            from_value(json!({
                "id":format!("id-{n}"),"identifier":format!("QSL-{n}"),"title":"Task",
                "description":null,"state":"Specced","state_name":"Specced",
                "state_type":if n==1 {"completed"} else {"unstarted"},
                "parent_id":null,"team_key":"QSL","assignee_id":null,"assignee_name":null,
                "project_id":"p","project_milestone_id":null,"priority":0.0,"sort_order":n,
                "blocked_by":[],"created_at":null,"updated_at":null,"attachment_urls":[],
                "attachments_complete":true
            }))
            .unwrap()
        })
        .collect();
    (
        program,
        work,
        WorkspaceSnapshot {
            projects: vec![project],
            issues,
            fetched_at: NOW / 1000,
        },
    )
}

#[test]
#[trace("FR-057-AC-1", "FR-057-AC-2", "FR-057-AC-40")]
fn role_observation_exposes_lane_facts_without_duty_or_wake() {
    let (program, mut work, tracker) = fixture();
    let inspect = |work: &Snapshot, tracker, mode| {
        let native = native::fixture(work, Vec::new());
        decide_with_source(
            LANE,
            &program,
            work,
            tracker,
            NOW,
            (&evidence::Pulls::new(), &reviews::Records::default()),
            Some(&native),
            mode,
        )
    };
    let ordinary = inspect(&work, Some(&tracker), EvaluationMode::Fresh).unwrap();
    assert_eq!(ordinary.next.as_deref(), Some("QSL-3"));
    assert!(
        serde_json::to_value(ordinary)
            .unwrap()
            .get("native_role_policy")
            .is_none()
    );

    let report = inspect(&work, None, EvaluationMode::RoleObservation).unwrap();
    assert!(!report.codex_delivery_known);
    assert!(report.wake_tickets.is_empty() && report.recipient_wake.is_none());
    assert!(report.pending.is_empty() && report.candidates.is_empty());
    let observation = serde_json::to_value(NativeRoleObservation::from_report(
        &report,
        report.native_role_policy.unwrap(),
    ))
    .unwrap();
    assert_eq!(observation["status"], "UNKNOWN");
    assert_eq!(observation["native_role_policy"], "unsupported");
    assert_eq!(observation["role"], "code-lead");
    assert_eq!(observation["assigned"], json!(["QSL-1", "QSL-3", "QSL-2"]));
    assert_eq!(observation["native_complete"], true);
    assert_eq!(observation["occupied"], 0);
    for field in [
        "completed",
        "canceled",
        "remaining",
        "next",
        "action",
        "subject",
    ] {
        assert_eq!(observation.get(field), Some(&Value::Null), "{field}");
    }

    work.paused = Some(relay_work_wire::Pause {
        at_ms: NOW - 1000,
        by: LANE.into(),
        reason: None,
        until_ms: None,
    });
    let paused = inspect(&work, None, EvaluationMode::RoleObservation).unwrap();
    assert_eq!(paused.status, "PAUSED");
    assert!(paused.next.is_none());

    work.observed_at_ms -= 10_001;
    assert!(matches!(
        inspect(&work, None, EvaluationMode::RoleObservation),
        Err("stale or future snapshot")
    ));
}

fn reported_worker() -> relay_work_wire::Assignment {
    relay_work_wire::Assignment {
        agent_id: "reported-worker".into(),
        name: "worker".into(),
        ticket: "QSL-1".into(),
        role: "coder".into(),
        status: relay_work_wire::AssignmentStatus::Running,
        pane: None,
        session: None,
        reported_at_ms: NOW - 1000,
    }
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-40")]
fn role_observation_reports_verified_assignment_absence_and_pause() {
    let (program, mut work, tracker) = fixture();
    work.scope = None;
    work.assignments.push(reported_worker());
    for (paused, expected_status, guard_reason) in [
        (false, "UNKNOWN", "missing assignment"),
        (true, "PAUSED", "lane paused"),
    ] {
        work.paused = paused.then(|| relay_work_wire::Pause {
            at_ms: NOW - 1000,
            by: LANE.into(),
            reason: None,
            until_ms: None,
        });
        let native = native::fixture(&work, Vec::new());
        let report =
            project_role_observation(LANE, &program, &work, &work, Some(&native), NOW).unwrap();
        assert!(report.worker_reconciliation.is_empty());
        assert!(report.wake_tickets.is_empty() && report.recipient_wake.is_none());
        assert!(report.pending.is_empty() && report.candidates.is_empty());
        let observation = serde_json::to_value(NativeRoleObservation::from_report(
            &report,
            report.native_role_policy.unwrap(),
        ))
        .unwrap();
        assert_eq!(observation["status"], expected_status);
        assert_eq!(observation["lane"], LANE);
        assert_eq!(observation["role"], "code-lead");
        assert_eq!(observation["assigned"], json!([]));
        assert_eq!(observation["native_role_policy"], "unsupported");
        assert_eq!(observation["native_complete"], false);
        for field in ["scope_set_at_ms", "occupied", "completed", "next", "action"] {
            assert_eq!(observation.get(field), Some(&Value::Null), "{field}");
        }
        for mode in [
            EvaluationMode::Fresh,
            EvaluationMode::CachedObserver,
            EvaluationMode::BuildWait,
            EvaluationMode::BuildWake,
        ] {
            let ordinary = decide_with_source(
                LANE,
                &program,
                &work,
                Some(&tracker),
                NOW,
                (&evidence::Pulls::new(), &reviews::Records::default()),
                Some(&native),
                mode,
            );
            assert_eq!(ordinary.unwrap_err(), guard_reason, "{mode:?}");
        }
    }
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-40")]
fn role_observation_rejects_a_changed_post_sample_cut() {
    let (program, work, _) = fixture();
    let mut current = work.clone();
    current.observed_at_ms += 1;
    let native = native::fixture(&work, Vec::new());
    let stable = |current: &Snapshot, native: &native::Evidence| {
        project_role_observation(LANE, &program, &work, current, Some(native), NOW + 1)
    };
    let report = stable(&current, &native).unwrap();
    assert!(report.native_complete);
    assert_eq!(report.assigned, ["QSL-1", "QSL-3", "QSL-2"]);
    assert!(report.next.is_none());

    let mutations: [(&str, fn(&mut Snapshot)); 9] = [
        ("wire version", |work| work.version -= 1),
        ("older read", |work| work.observed_at_ms = NOW - 1),
        ("replacement thread", |work| {
            work.binding.session.push_str("-replacement")
        }),
        ("replacement process", |work| work.binding.process_id += 1),
        ("changed assigned tickets", |work| {
            work.scope.as_mut().unwrap().refs.pop();
        }),
        ("changed assignment epoch", |work| {
            work.scope.as_mut().unwrap().set_at_ms += 1;
        }),
        ("withdrawn scope", |work| work.scope = None),
        ("pause", |work| {
            work.paused = Some(relay_work_wire::Pause {
                at_ms: NOW,
                by: LANE.into(),
                reason: None,
                until_ms: None,
            });
        }),
        ("worker report", |work| {
            work.assignments.push(reported_worker())
        }),
    ];
    for (change, mutate) in mutations {
        let mut changed = current.clone();
        mutate(&mut changed);
        assert_eq!(
            stable(&changed, &native).unwrap_err(),
            "assignment or native binding changed during lead observation",
            "{change}"
        );
    }

    let mut old_work = work.clone();
    old_work.observed_at_ms -= 60_000;
    let old_sample = native::fixture(&old_work, Vec::new());
    let report = stable(&current, &old_sample).unwrap();
    assert!(!report.native_complete);
    assert!(
        report
            .gaps
            .iter()
            .any(|gap| gap == "stale or unbound native lifecycle")
    );
    assert!(report.next.is_none() && report.candidates.is_empty());
    assert!(!report.codex_delivery_known && report.wake_tickets.is_empty());
}

#[cfg(all(target_os = "macos", not(feature = "declared-lead-policy")))]
#[test]
#[trace("FR-057-AC-24", "FR-057-AC-40")]
fn macos_role_observation_is_limited_to_explicit_local_codex_checks() {
    let (_, mut work, _) = fixture();
    work.binding.machine = relay_core::machine_name().unwrap().as_str().to_owned();
    assert!(can_observe_without_role_policy(&work.binding, true));
    assert!(!can_observe_without_role_policy(&work.binding, false));
    assert!(crate::agents::lead_eval::child_dispatch_enabled("QSL", &work.binding).is_err());
    assert!(crate::agents::lead_eval::child_dispatch_granted("QSL", &work.binding).is_err());

    work.binding.machine.push_str("-remote");
    assert!(!can_observe_without_role_policy(&work.binding, true));
    work.binding.machine = relay_core::machine_name().unwrap().as_str().to_owned();
    work.binding.kind = "claude".into();
    assert!(!can_observe_without_role_policy(&work.binding, true));
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-3")]
fn cached_observer_rejects_stale_tracker_evidence_without_refreshing() {
    let (program, work, mut snapshot) = fixture();
    snapshot.fetched_at -= crate::CACHE_TTL_SECONDS + 1;
    let result = decide_with_workers_mode(
        LANE,
        &program,
        &work,
        &snapshot,
        NOW,
        (&evidence::Pulls::new(), &reviews::Records::default()),
        None,
        EvaluationMode::CachedObserver,
    );
    assert!(matches!(result, Err("stale or future snapshot")));
}

#[test]
#[trace("FR-057-AC-16", "FR-058-AC-2")]
fn declared_build_wait_and_wake_use_native_scope_without_tracker_facts() {
    let (program, mut work, snapshot) = fixture();
    work.scope.as_mut().unwrap().set_at_ms = NOW - 3000;
    let mut native = native::fixture(&work, Vec::new());
    native.builds = Some(sources::tests::status_for(
        LANE,
        "QSL-3",
        "running",
        NOW - 2000,
        "exact-attempt",
    ));
    let pulls = evidence::Pulls::new();
    let records = reviews::Records::default();
    let inspect = |work: &Snapshot, tracker, mode| {
        decide_with_source(
            LANE,
            &program,
            work,
            tracker,
            NOW,
            (&pulls, &records),
            Some(&native),
            mode,
        )
    };
    for mode in [EvaluationMode::BuildWait, EvaluationMode::BuildWake] {
        let cold = inspect(&work, None, mode).unwrap();
        let warm = inspect(&work, Some(&snapshot), mode).unwrap();
        assert_eq!(cold.status, "IN_FLIGHT");
        assert_eq!(cold.wake_tickets, ["QSL-3".into()].into());
        assert_eq!(cold.wake_tickets, warm.wake_tickets);
        assert!(cold.pending.is_empty());
        let mut replacement = work.clone();
        replacement.binding.process_id += 1;
        let foreign = inspect(&replacement, None, mode).unwrap();
        assert!(!foreign.codex_delivery_known);
        assert!(foreign.wake_tickets.is_empty());
    }
    assert!(inspect(&work, None, EvaluationMode::Fresh).is_err());
    let stale = WorkspaceSnapshot {
        fetched_at: 0,
        ..snapshot.clone()
    };
    assert!(inspect(&work, Some(&stale), EvaluationMode::BuildWake).is_err());
}

#[test]
#[trace("FR-057-AC-16", "FR-057-AC-18", "FR-058-AC-2")]
fn expired_cache_produces_only_exact_build_wait_facts() {
    let (program, mut work, mut data) = fixture();
    work.scope.as_mut().unwrap().set_at_ms = NOW - 3000;
    data.fetched_at = 1;
    data.issues.retain(|issue| issue.identifier != "QSL-3");
    let mut sample = native::fixture(&work, vec![]);
    sample.builds = Some(sources::tests::status_for(
        LANE,
        "QSL-3",
        "running",
        NOW - 2000,
        "exact-attempt",
    ));
    let pulls = evidence::Pulls::new();
    let records = reviews::Records::default();
    let evaluate = |snapshot: &WorkspaceSnapshot, mode| {
        decide_with_workers_mode(
            LANE,
            &program,
            &work,
            snapshot,
            NOW,
            (&pulls, &records),
            Some(&sample),
            mode,
        )
    };
    assert_eq!(
        evaluate(&data, EvaluationMode::Fresh).unwrap_err(),
        "stale or future snapshot"
    );
    for mode in [EvaluationMode::BuildWait, EvaluationMode::BuildWake] {
        let report = evaluate(&data, mode).unwrap();
        assert!(report.codex_delivery_known);
        assert_eq!(report.assigned, ["QSL-1", "QSL-3", "QSL-2"]);
        assert!(report.next.is_none() && report.action.is_none() && report.pending.is_empty());
        assert_eq!(report.wake_tickets, BTreeSet::from(["QSL-3".into()]));

        let facts = build_wait_facts(&report, &program, &work, "QSL-3", NOW);
        assert_eq!(facts.since_ms, NOW - 3000);
        assert_eq!(facts.codex.as_ref().unwrap().recipient, work.binding);
        assert_eq!(facts.tickets.len(), 1);
        let ticket = &facts.tickets["QSL-3"];
        assert!(ticket.done.is_empty() && ticket.blockers.is_empty());
        assert!(ticket.builds_available);
        assert_eq!(ticket.running_attempts.len(), 1);
        assert_eq!(ticket.running_attempts[0].queued_at_ms, NOW - 2000);
        assert_eq!(ticket.codex_epoch_ms, Some(NOW - 3000));
    }
    data.fetched_at = NOW / 1000 + 1;
    assert_eq!(
        evaluate(&data, EvaluationMode::BuildWait).unwrap_err(),
        "stale or future snapshot"
    );
}

#[test]
#[trace("FR-057-AC-8", "FR-058-AC-2")]
fn verified_wake_preserves_only_current_independent_duties() {
    let (program, work, mut data) = fixture();
    data.issues
        .iter_mut()
        .find(|issue| issue.identifier == "QSL-3")
        .unwrap()
        .state_type = crate::WorkflowStateType::Started;
    let sample = native::fixture(&work, vec![]);
    let readback = |snapshot: &WorkspaceSnapshot| {
        let mut build_only = decide_with_workers_mode(
            LANE,
            &program,
            &work,
            snapshot,
            NOW,
            (&evidence::Pulls::new(), &reviews::Records::default()),
            Some(&sample),
            EvaluationMode::BuildWake,
        )
        .unwrap();
        build_only.program_revision = 17;
        let receipt = duty::Task {
            ticket: "QSL-3".into(),
            action: "CHECK_WORK",
            subject: "build-1234567890abcdef-succeeded".into(),
        };
        let mut report = with_recipient_wake(
            build_only,
            receipt,
            &program,
            &work,
            snapshot,
            NOW,
            Some(&sample),
        );
        assert_eq!(report.program_revision, 17);
        if report.next.is_some() {
            recovery::project(&mut report, Some(Vec::new()));
        }
        recovery::present_recipient_wake(&mut report);
        let candidates = serde_json::to_value(&report.candidates).unwrap();
        assert_eq!(
            candidates[0],
            json!({"ticket":"QSL-3","action":"CHECK_WORK",
                "subject":"build-1234567890abcdef-succeeded","already_prompted":true})
        );
        (report, candidates.as_array().unwrap().len())
    };

    let (fresh, duties) = readback(&data);
    assert_eq!(fresh.status, "CONTINUE");
    assert_eq!(fresh.next.as_deref(), Some("QSL-2"));
    assert_eq!(fresh.action, Some("START"));
    assert_eq!(duties, 2);

    let mut expired = data.clone();
    expired.fetched_at = 1;
    // The cache remains fresh in `data`, but its missing projection cannot
    // be used to judge any independent ticket decision.
    data.issues.retain(|issue| issue.identifier != "QSL-2");
    for snapshot in [&expired, &data] {
        let (report, duties) = readback(snapshot);
        assert_eq!(report.status, "ALREADY_PROMPTED");
        assert!(report.next.is_none() && report.pending.is_empty());
        assert_eq!(duties, 1);
    }
}

#[test]
#[trace("FR-057-AC-16", "FR-057-AC-2", "FR-004-AC-5")]
fn lead_cache_selects_newest_matching_snapshot_without_weakening_age_limits() {
    let (program, work, data) = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private/linear.sqlite3");
    let mut selected = SnapshotCache::open(&dir.path().join("primary"), "mine").unwrap();
    let read = |db: &SnapshotCache| db.lead_snapshot(false, &path).unwrap().unwrap();
    assert_eq!(selected.lead_snapshot(false, &path).unwrap(), None);
    assert!(!path.parent().unwrap().exists());
    // A directory cannot be opened as a database, forcing normal sandbox selection.
    assert_eq!(select_cache_path(None, dir.path(), &path).unwrap(), path);
    let mut alternate = SnapshotCache::open(&path, "mine").unwrap();
    alternate.replace(data.fetched_at, &data).unwrap();
    assert_eq!(read(&selected), data);
    let mut newer = data.clone();
    newer.fetched_at += 1;
    SnapshotCache::open(&path, "foreign")
        .unwrap()
        .replace(newer.fetched_at, &newer)
        .unwrap();
    let mut older = data.clone();
    older.fetched_at -= 301;
    selected.replace(older.fetched_at, &older).unwrap();
    assert_eq!(
        selected.lead_snapshot(true, &path).unwrap(),
        Some(older.clone())
    );
    assert_eq!(
        evaluate(LANE, &program, &work, &read(&selected), NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-3")
    );
    alternate.replace(older.fetched_at, &older).unwrap();
    assert!(evaluate(LANE, &program, &work, &read(&selected), NOW).is_err());
    selected.replace(data.fetched_at, &data).unwrap();
    assert_eq!(read(&selected), data);
    alternate.replace(newer.fetched_at, &newer).unwrap();
    assert!(evaluate(LANE, &program, &work, &read(&selected), NOW).is_err());
}

#[test]
#[trace("FR-057-AC-16", "FR-057-AC-2", "FR-057-AC-3")]
fn lead_cache_refuses_conflicts_and_corruption() {
    let (_, _, mut data) = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private/linear.sqlite3");
    let mut selected = SnapshotCache::open(&dir.path().join("primary"), "mine").unwrap();
    selected.replace(data.fetched_at, &data).unwrap();
    select_cache_path(None, dir.path(), &path).unwrap();
    data.issues.clear();
    SnapshotCache::open(&path, "mine")
        .unwrap()
        .replace(data.fetched_at, &data)
        .unwrap();
    assert_eq!(
        selected.lead_snapshot(false, &path),
        Err("conflicting tracker snapshots")
    );
    std::fs::write(&path, b"corrupt").unwrap();
    assert!(selected.lead_snapshot(false, &path).is_err());
    assert!(selected.lead_snapshot(true, &path).is_ok());
}

#[cfg(unix)]
#[test]
#[trace("FR-057-AC-16", "FR-004-AC-22")]
fn lead_cache_rejects_symlinks_and_nonprivate_directories() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private/linear.sqlite3");
    let selected = SnapshotCache::open(&dir.path().join("primary"), "mine").unwrap();
    select_cache_path(None, dir.path(), &path).unwrap();
    let link = dir.path().join("link");
    symlink(path.parent().unwrap(), &link).unwrap();
    assert!(
        selected
            .lead_snapshot(false, &link.join("linear.sqlite3"))
            .is_err()
    );
    let db_link = path.with_extension("link");
    symlink(&path, &db_link).unwrap();
    assert!(selected.lead_snapshot(false, &db_link).is_err());
    std::fs::set_permissions(
        path.parent().unwrap(),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    assert!(selected.lead_snapshot(false, &path).is_err());
}

#[test]
#[trace("FR-057-AC-14", "FR-057-AC-12")]
fn explicit_external_blockers_pauses_and_completion_survive_empty_queues() {
    let (program, mut work, mut data) = fixture();
    work.scope.as_mut().unwrap().refs.pop();
    let dependency = data.issues[1].id.clone();
    data.issues[2].blocked_by.push(dependency);
    let evidence = native::fixture(&work, vec![]);
    let evaluate = |w: &Snapshot, d: &WorkspaceSnapshot| {
        evaluate_with_workers(LANE, &program, w, d, NOW, Some(&evidence))
    };
    let result = evaluate(&work, &data).unwrap();
    assert_eq!(result.status, "BLOCKED");
    assert_eq!(result.blockers, BTreeSet::from(["QSL-2".to_owned()]));
    data.issues[2].state_type = WorkflowStateType::Completed;
    assert_eq!(evaluate(&work, &data).unwrap().status, "COMPLETE");
    work.scope = None;
    assert_eq!(
        unavailable_status(evaluate(&work, &data).unwrap_err()),
        "UNKNOWN"
    );
    work.paused = Some(from_value(json!({"by":"operator","at_ms":NOW})).unwrap());
    assert_eq!(
        unavailable_status(evaluate(&work, &data).unwrap_err()),
        "PAUSED"
    );
}

#[test]
#[trace("FR-057-AC-14", "FR-057-AC-18", "FR-057-AC-20")]
fn bound_coder_stop_accepts_an_exact_dependency_without_an_operator_pause() {
    let (mut program, mut work, mut data) = fixture();
    program.lanes[0].binding = Some(
        from_value(json!({"role":"coder","domain":"agent-ix/example",
            "request":{"id":"request-1","ticket":"QSL-3","scope_set_at_ms":42}}))
        .unwrap(),
    );
    work.scope
        .as_mut()
        .unwrap()
        .refs
        .retain(|item| item.id == "QSL-3");
    data.issues[2].state_type = WorkflowStateType::Started;
    let dependency = data.issues[1].id.clone();
    data.issues[2].blocked_by.push(dependency);
    let evidence = native::fixture(&work, vec![]);
    let mut report =
        evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&evidence)).unwrap();
    assert_eq!(report.status, "BLOCKED");
    assert_eq!(report.blockers, BTreeSet::from(["QSL-2".into()]));
    assert!(report.gaps.is_empty());

    let raw = json!({
        "hook_event_name":"Stop","session_id":"session","stop_hook_active":false,
        "last_assistant_message":concat!(
            r#"ROLE_STATE {"role":"coder","state":"blocked","result":"blocked","next_move":null}"#,
            "\n",
            r#"HALT {"ticket":"QSL-3","state":"blocked","blocker":"QSL-2","evidence":"linear:QSL-2"}"#,
        )
    }).to_string();
    let (_, event) = read_stop_event(raw.as_bytes(), true).unwrap();
    let role = role_stop::Check::read(crate::role_state::Role::Coder, Some(&event), false).unwrap();
    assert!(role.refusal().is_none());

    report.halt = Some(halt_facts(
        &program,
        &work,
        &data,
        &report,
        &StopReviews::Protected(None),
        NOW,
    ));
    let result = Ok(report);
    let assignment = halt_assignment(&result);
    assert_eq!(
        assignment
            .as_ref()
            .unwrap()
            .dependency_held_request
            .as_deref(),
        Some("QSL-3")
    );
    let context = crate::halt::Context {
        program: "QSL",
        lane: LANE,
        session: &event.session_id,
        child: None,
    };
    assert!(
        event
            .halt
            .check_with_journal(
                &context,
                assignment.as_deref().map_err(String::as_str),
                None,
                |events| {
                    assert_eq!(events[0]["source_evidence"]["current"], true);
                    assert_eq!(events.last().unwrap()["outcome"], "allowed");
                    Ok(())
                }
            )
            .is_none()
    );

    data.issues.remove(1);
    let unknown =
        evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&evidence)).unwrap();
    assert_eq!(unknown.status, "UNKNOWN");
    assert!(unknown.blockers.is_empty());
}

#[test]
#[trace("FR-057-AC-1")]
fn progress_and_candidates_follow_assignment_order_and_readiness() {
    let (program, work, mut data) = fixture();
    let report = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(
        (report.assigned.len(), report.completed, report.remaining),
        (3, 1, 2)
    );
    assert_eq!(report.next.as_deref(), Some("QSL-3"));
    data.issues[2]
        .blocked_by
        .push(crate::IssueId("missing".into()));
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-2")
    );
    data.issues[1].state = "Backlog".into();
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "UNKNOWN"
    );
    data.issues[1].state = "Specced".into();
    data.projects[0].status = "Paused".into();
    assert!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .is_none()
    );
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-11")]
fn swm1474_role_replay_ambiguous_lane_evidence_does_not_permit_a_start() {
    let (mut program, mut work, mut data) = fixture();
    let ambiguous_lane = evaluate("other:QSL:code", &program, &work, &data, NOW).is_err();
    assert!(ambiguous_lane);
    crate::role_state::replay_case(
        "ambiguous-lane-evidence",
        "unknown",
        if ambiguous_lane { "unknown" } else { "ready" },
        &["current lane binding"],
    );
    let mut same_lane_conflict = program.clone();
    same_lane_conflict.lanes[0].slots = Some(2);
    same_lane_conflict.lanes.push(program.lanes[0].clone());
    let conflict = evaluate(LANE, &same_lane_conflict, &work, &data, NOW);
    let conflicting = matches!(conflict, Err("ambiguous or conflicting session"));
    assert!(conflicting);
    crate::role_state::replay_case(
        "conflicting-evidence-for-the-same-lane",
        "unknown",
        if conflicting { "unknown" } else { "ready" },
        &[],
    );
    assert!(evaluate(LANE, &program, &work, &data, NOW + 11_000).is_err());
    data.fetched_at -= 301;
    assert!(evaluate(LANE, &program, &work, &data, NOW).is_err());
    data.fetched_at += 301;
    work.paused = Some(from_value(json!({"by":"operator","at_ms":NOW})).unwrap());
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "PAUSED"
    );
    work.paused = None;
    work.assignments.push(
        from_value(json!({"agent_id":"a","name":"coder","ticket":"QSL-3",
        "role":"coder","status":"running","reported_at_ms":NOW}))
        .unwrap(),
    );
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "FULL"
    );
    program.lanes[0].slots = Some(2);
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-2")
    );
    work.assignments[0].reported_at_ms = 0;
    let stale = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(stale.status, "UNKNOWN");
    assert!(stale.next.is_none());
    work.assignments.clear();
    data.issues[2].project_id = None;
    assert!(evaluate(LANE, &program, &work, &data, NOW).is_err());
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-14", "FR-057-AC-20")]
fn swm1474_role_replay_truthful_blocked_case_records_the_missing_pause() {
    let (mut program, work, mut data, pulls) = pr_fixture(5655);
    assert!(work.paused.is_none());
    let mut body = program.to_body().unwrap();
    body["lanes"][0]["binding"] = json!({
        "role":"coder",
        "domain":"agent-ix/example",
        "request":{"id":"driver","ticket":"QSL-2","scope_set_at_ms":42,"pr":5655}
    });
    program = ProgramScope::from_body("QSL", &body).unwrap();
    data.issues[1]
        .blocked_by
        .push(crate::IssueId("id-3".into()));
    let blocked = crate::role_state::Declaration::parse_final_message(
        Some(
            r#"ROLE_STATE {"role":"coder","state":"blocked","result":"blocked","next_move":null}"#,
        ),
        crate::role_state::Role::Coder,
    )
    .unwrap();
    assert_eq!(blocked.result, crate::role_state::TurnResult::Blocked);

    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    let refusal = report
        .gaps
        .iter()
        .any(|gap| gap == "QSL-2: paused project or unresolved dependencies");
    assert!(
        refusal,
        "the truthful blocked case must remain held: {report:?}"
    );
    assert!(report.action.is_none());
    crate::role_state::replay_case(
        "truthful-blocked-dependency-prevents-new-start",
        "start_refused",
        if refusal {
            "start_refused"
        } else {
            "start_allowed"
        },
        &["operator pause evidence"],
    );
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-3")]
fn only_main_stop_for_the_same_pane_and_session_is_eligible() {
    let (_, work, _) = fixture();
    let mut event: Event = from_value(
        json!({"hook_event_name":"Stop","session_id":"session","stop_hook_active":false}),
    )
    .unwrap();
    assert!(event.owns(&work, "pane"));
    assert!(!event.owns(&work, "wrong"));
    event.stop_hook_active = true;
    assert!(!event.owns(&work, "pane"));
    event.stop_hook_active = false;
    event.agent_id = Some("child".into());
    assert!(!event.owns(&work, "pane"));
    event.agent_id = None;
    event.session_id = "other".into();
    assert!(!event.owns(&work, "pane"));
    assert!(from_value::<Event>(json!({"hook_event_name":"Stop","session_id":"session"})).is_err());
}

#[test]
#[trace("FR-057-AC-3")]
fn shadow_does_not_claim_or_block() {
    let (program, work, data) = fixture();
    let mut report = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(response(&mut report, false), json!({}));
    assert!(report.reason().contains("QSL-3"));
}

pub(super) fn pr_fixture(
    number: u64,
) -> (ProgramScope, Snapshot, WorkspaceSnapshot, evidence::Pulls) {
    let (mut program, work, mut data) = fixture();
    program
        .repos
        .push(from_value(json!({"name":"agent-ix/example","purpose":"Parser"})).unwrap());
    let url = format!("https://github.com/agent-ix/example/pull/{number}");
    let issue = &mut data.issues[1];
    issue.state_type = WorkflowStateType::Started;
    issue.pull_requests.push(
        from_value(
            json!({"url":url,"number":number,"repo":"example","status":"open","draft":false}),
        )
        .unwrap(),
    );
    let node = json!({"url":url,"headRefOid":"a".repeat(40),"state":"OPEN","isDraft":false,"mergeable":"MERGEABLE",
        "commits":{"nodes":[{"commit":{"oid":"a".repeat(40),"statusCheckRollup":{"state":"SUCCESS"}}}]}});
    let fact = evidence::parse_node(&node, &url, NOW).unwrap();
    let mut pulls = evidence::Pulls::new();
    pulls.insert(url, fact);
    (program, work, data, pulls)
}

fn delivery_with_history() -> (ProgramScope, Snapshot, WorkspaceSnapshot, evidence::Pulls) {
    // QSL-4469 had one failing live head and four merged links.
    let (program, work, mut data, mut pulls) = pr_fixture(5707);
    pulls.values_mut().next().unwrap().checks = Some("FAILURE".into());
    for number in 5700..5704 {
        let (_, _, mut old, mut facts) = pr_fixture(number);
        let mut pr = old.issues[1].pull_requests.pop().unwrap();
        pr.status = crate::PullRequestStatus::Merged;
        facts.get_mut(&pr.url).unwrap().state = "MERGED".into();
        data.issues[1].pull_requests.insert(0, pr);
        pulls.extend(facts);
    }
    data.issues[1].attachment_urls = pulls.keys().cloned().collect();
    (program, work, data, pulls)
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn one_actionable_open_head_is_independent_of_historical_link_order() {
    let (program, work, mut data, mut pulls) = delivery_with_history();
    for action in ["CHECK_BUILD", "RESOLVE_FINDINGS"] {
        let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
        assert_eq!(report.action, Some(action));
        assert_eq!(
            report.subject.unwrap_or_default(),
            format!(
                "https://github.com/agent-ix/example/pull/5707@{}",
                "a".repeat(40)
            )
        );
        assert!(report.pending.is_empty());
        data.issues[1].pull_requests.reverse();
        let closed = &mut data.issues[1].pull_requests[2];
        closed.status = crate::PullRequestStatus::Closed;
        pulls.get_mut(&closed.url).unwrap().state = "CLOSED".into();
        pulls
            .get_mut("https://github.com/agent-ix/example/pull/5707")
            .unwrap()
            .review = Some("CHANGES_REQUESTED".into());
    }
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn closed_and_merged_history_does_not_need_a_current_github_head() {
    let (program, work, mut data, mut pulls) = delivery_with_history();
    let links = &mut data.issues[1].pull_requests;
    links[0].status = crate::PullRequestStatus::Closed;
    pulls.get_mut(&links[0].url).unwrap().at -= 60_000;
    pulls.remove(&links[1].url);

    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("CHECK_BUILD"));
    assert!(report.subject.unwrap().contains("/pull/5707@"));
    assert!(report.gaps.is_empty());
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn reopened_ticket_continues_after_its_only_merged_pr() {
    let (mut program, mut work, mut data, mut pulls) = pr_fixture(128);
    let ticket = "SWM-1465";
    let url = "https://github.com/agent-ix/ix-relay/pull/128";
    let head = "aec92cd251a7ec282b39eba68b3d5ba24777f45c";
    program.repos[0].name = "agent-ix/ix-relay".into();
    work.scope.as_mut().unwrap().refs[2].id = ticket.into();
    let issue = &mut data.issues[1];
    issue.identifier = ticket.into();
    issue.state = "Coding".into();
    issue.state_name = "Coding".into();
    issue.attachment_urls = vec![url.into()];
    let pr = &mut issue.pull_requests[0];
    let mut fact = pulls.remove(&pr.url).unwrap();
    pr.url = url.into();
    pr.repo = "ix-relay".into();
    pr.status = crate::PullRequestStatus::Merged;
    pr.merged_at = Some("1970-01-01T01:23:19Z".into());
    fact.head = head.into();
    fact.state = "MERGED".into();
    pulls.insert(url.into(), fact);

    for history in [&pulls, &evidence::Pulls::new()] {
        let report = decide(LANE, &program, &work, &data, NOW, history).unwrap();
        assert_eq!(report.next.as_deref(), Some(ticket));
        assert_eq!(report.action, Some("CONTINUE_TICKET"));
        assert_eq!(report.subject.as_deref(), Some("linear:SWM-1465"));
        assert!(report.gaps.is_empty());
    }

    let mut foreign = program.clone();
    foreign.repos.clear();
    let report = decide(LANE, &foreign, &work, &data, NOW, &evidence::Pulls::new()).unwrap();
    assert!(report.action.is_none());
    assert!(report.gaps[0].contains("outside the registered repositories"));

    let mut missing = data.clone();
    missing.issues[1].attachment_urls.clear();
    let report = decide(LANE, &program, &work, &missing, NOW, &pulls).unwrap();
    assert!(report.action.is_none());
    assert!(report.gaps[0].contains("missing or conflicting merged PR attachments"));

    pulls.get_mut(url).unwrap().state = "OPEN".into();
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("RECONCILE_PR"));
    assert_eq!(
        report.subject.as_deref(),
        Some(format!("{url}@{head}").as_str())
    );

    pulls.get_mut(url).unwrap().state = "MERGED".into();
    data.issues[1].state_type = WorkflowStateType::Completed;
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("CHECK_CLEANUP"));
    assert_eq!(
        report.subject.as_deref(),
        Some(format!("{url}@{head}").as_str())
    );
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn historical_pr_selection_requires_all_links_and_one_unambiguous_action() {
    for case in [
        "missing",
        "stale",
        "duplicate",
        "duplicate attachment",
        "missing metadata",
        "mismatch",
        "number",
        "invalid history URL",
        "draft",
        "no action",
        "all merged",
        "incomplete",
        "unknown",
        "unknown current",
        "draft status mismatch",
        "two open",
        "conflict before scope",
        "closed plus open",
    ] {
        let (program, work, mut data, mut pulls) = delivery_with_history();
        let issue = &mut data.issues[1];
        let history = issue.pull_requests[0].url.clone();
        let open = issue.pull_requests[4].url.clone();
        match case {
            "missing" => {
                pulls.remove(&open);
            }
            "stale" => pulls.get_mut(&open).unwrap().at -= 60_000,
            "duplicate" => issue.pull_requests.push(issue.pull_requests[0].clone()),
            "duplicate attachment" => issue.attachment_urls.push(history),
            "missing metadata" => issue
                .attachment_urls
                .push("https://github.com/agent-ix/example/pull/5999".into()),
            "mismatch" => pulls.get_mut(&history).unwrap().state = "CLOSED".into(),
            "number" => issue.pull_requests[0].number += 1,
            "invalid history URL" => {
                let invalid = history.replace("https://github.com", "https://example.com");
                issue.pull_requests[0].url = invalid.clone();
                let attachment = issue
                    .attachment_urls
                    .iter_mut()
                    .find(|url| **url == history);
                *attachment.expect("historical PR attachment") = invalid;
                pulls.remove(&history);
            }
            "draft" => {
                issue.pull_requests[4].draft = true;
                pulls.get_mut(&open).unwrap().draft = true;
            }
            "no action" => pulls.get_mut(&open).unwrap().checks = None,
            "all merged" => {
                issue.pull_requests[4].status = crate::PullRequestStatus::Merged;
                pulls.get_mut(&open).unwrap().state = "MERGED".into();
            }
            "incomplete" => issue.attachments_complete = false,
            "unknown" => issue.pull_requests[0].status = crate::PullRequestStatus::Unknown,
            "unknown current" => {
                issue.pull_requests[4].status = crate::PullRequestStatus::Unknown;
            }
            "draft status mismatch" => {
                issue.pull_requests[4].status = crate::PullRequestStatus::Draft;
            }
            "two open" => {
                issue.pull_requests[0].status = crate::PullRequestStatus::Open;
                pulls.get_mut(&history).unwrap().state = "OPEN".into();
            }
            "conflict before scope" => {
                issue.pull_requests[0].status = crate::PullRequestStatus::Unknown;
                pulls.get_mut(&history).unwrap().state = "OPEN".into();
            }
            "closed plus open" => {
                issue.pull_requests[0].status = crate::PullRequestStatus::Closed;
                pulls.get_mut(&history).unwrap().state = "CLOSED".into();
            }
            _ => unreachable!(),
        }
        let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
        if case == "no action" {
            assert!(super::duty::codex_ticket_current(
                &report,
                &program.lanes[0],
                &data,
                &pulls,
                NOW,
                "QSL-2"
            ));
        }
        if case == "all merged" {
            assert_eq!(report.action, Some("CONTINUE_TICKET"));
            assert_eq!(report.subject.as_deref(), Some("linear:QSL-2"));
        } else if case == "draft" {
            assert_eq!(report.status, "FULL", "{case}");
            assert!(report.next.is_none(), "{case}");
        } else if matches!(
            case,
            "unknown"
                | "unknown current"
                | "draft status mismatch"
                | "mismatch"
                | "conflict before scope"
        ) {
            assert_eq!(report.action, Some("RECONCILE_PR"));
            assert!(report.subject.as_deref().unwrap().contains("@"));
        } else if case == "two open" {
            assert_eq!(report.action, Some("SCOPE_PR"));
            assert!(report.subject.as_deref().unwrap().contains("/pull/5707@"));
        } else if case == "closed plus open" {
            assert_eq!(report.action, Some("CHECK_BUILD"));
        } else {
            assert_eq!(report.status, "UNKNOWN", "{case}");
        }
        if !matches!(
            case,
            "unknown"
                | "unknown current"
                | "draft status mismatch"
                | "mismatch"
                | "two open"
                | "conflict before scope"
                | "closed plus open"
                | "all merged"
        ) {
            assert!(report.next.is_none(), "{case}");
        }
    }
}

#[test]
#[trace("FR-057-AC-5", "FR-057-AC-15")]
fn historical_prs_do_not_block_a_confirmed_duty_on_another_ticket() {
    let (program, work, mut data, mut pulls) = delivery_with_history();
    let historical = data.issues[1].pull_requests.last().unwrap();
    let historical_url = historical.url.clone();
    data.issues[1].pull_requests.last_mut().unwrap().status = crate::PullRequestStatus::Merged;
    pulls.get_mut(&historical_url).unwrap().state = "MERGED".into();

    let (_, _, other, mut other_pulls) = pr_fixture(5800);
    let other_pr = other.issues[1].pull_requests[0].clone();
    let other_url = other_pr.url.clone();
    data.issues[2].state_type = WorkflowStateType::Started;
    data.issues[2].pull_requests = vec![other_pr];
    data.issues[2].attachment_urls = vec![other_url.clone()];
    other_pulls.get_mut(&other_url).unwrap().review = Some("CHANGES_REQUESTED".into());
    pulls.extend(other_pulls);

    let mut report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.next.as_deref(), Some("QSL-3"));
    assert_eq!(report.action, Some("RESOLVE_FINDINGS"));
    assert!(report.advance());
    assert_eq!(report.next.as_deref(), Some("QSL-2"));
    assert_eq!(report.action, Some("CONTINUE_TICKET"));
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn one_fresh_open_github_head_with_unknown_tracker_state_requests_reconciliation() {
    let (program, work, mut data, pulls) = delivery_with_history();
    let issue = &mut data.issues[1];
    let mut pr = issue.pull_requests.last().unwrap().clone();
    pr.status = crate::PullRequestStatus::Unknown;
    issue.attachment_urls = vec![pr.url.clone()];
    issue.pull_requests = vec![pr];

    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("RECONCILE_PR"));
    assert_eq!(
        report.subject.as_deref(),
        Some(
            "https://github.com/agent-ix/example/pull/5707@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        )
    );
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn single_draft_status_with_non_draft_head_requests_reconciliation() {
    let (program, work, mut data, pulls) = delivery_with_history();
    let issue = &mut data.issues[1];
    let mut pr = issue.pull_requests.last().unwrap().clone();
    pr.status = crate::PullRequestStatus::Draft;
    assert!(!pr.draft);
    issue.attachment_urls = vec![pr.url.clone()];
    issue.pull_requests = vec![pr];

    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("RECONCILE_PR"));
}

#[test]
#[trace("FR-057-AC-15", "FR-057-AC-18")]
fn registered_stop_reports_the_assignment_gap_in_its_refusal_and_audit() {
    let (program, work, mut data, mut pulls) = delivery_with_history();
    let pr = data.issues[1].pull_requests.last_mut().unwrap();
    pulls.get_mut(&pr.url).unwrap().at -= 60_000;
    let context = crate::halt::Context {
        program: "QSL",
        lane: LANE,
        session: "session",
        child: None,
    };
    for (result, expected) in [
        (
            decide(LANE, &program, &work, &data, NOW, &pulls),
            "QSL-2: missing or stale GitHub head",
        ),
        (
            Err("tracker cache unavailable"),
            "tracker cache unavailable",
        ),
    ] {
        let assignment = halt_assignment(&result);
        for message in [
            r#"HALT {"ticket":"QSL-2","state":"blocked","blocker":"QSL-4","evidence":"linear:QSL-4"}"#,
            "HALT invalid",
            "",
        ] {
            let input: crate::halt::Input =
                from_value(json!({"last_assistant_message": message})).unwrap();
            let refusal = input.check_with_journal(
                &context,
                assignment.as_deref().map_err(String::as_str),
                None,
                |events| {
                    let decision = events.last().unwrap();
                    assert_eq!(decision["answer"], "cannot_decide");
                    assert_eq!(decision["action"], "refuse");
                    assert_eq!(decision["reason"], expected);
                    if message.starts_with("HALT {") {
                        assert_eq!(events[0]["outcome"], "cannot_decide");
                        assert_eq!(events[0]["reason"], expected);
                    }
                    Ok(())
                },
            );
            assert!(
                refusal
                    .unwrap()
                    .starts_with(&format!("Halt refused. {expected}."))
            );
        }
    }
}

#[test]
#[trace("FR-057-AC-18")]
fn registered_stop_refuses_a_verified_wait_while_an_independent_move_is_pending() {
    use crate::halt::{Context, Facts, TicketFacts};

    let (program, work, data, mut pulls) = delivery_with_history();
    pulls
        .get_mut("https://github.com/agent-ix/example/pull/5707")
        .unwrap()
        .review = Some("CHANGES_REQUESTED".into());
    let event: Event = from_value(json!({
        "hook_event_name":"Stop","session_id":"session","stop_hook_active":false,
        "last_assistant_message":r#"HALT {"ticket":"QSL-3","state":"waiting","job":"build-3","wake":"wake-3"}"#,
        "session_crons":[{
            "id":"wake-3","schedule":"*/15 * * * *","recurring":true,
            "prompt":"RESUME QSL-3 build-3"
        }]
    }))
    .unwrap();
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    let obligation = independent_wait_obligation(&report, &event.halt);
    let reason = "Waiting is refused while QSL-2 has a pending RESOLVE_FINDINGS move.";
    assert_eq!(obligation.as_deref(), Some(reason));

    let facts = Facts {
        tickets: [
            ("QSL-1".into(), TicketFacts::default()),
            ("QSL-2".into(), TicketFacts::default()),
            (
                "QSL-3".into(),
                TicketFacts {
                    builds: BTreeSet::from(["build-3".into()]),
                    builds_available: true,
                    ..Default::default()
                },
            ),
        ]
        .into(),
        ..Default::default()
    };
    let context = Context {
        program: "QSL",
        lane: LANE,
        session: &event.session_id,
        child: None,
    };
    let refusal =
        event
            .halt
            .check_with_journal(&context, Ok(&facts), obligation.as_deref(), |events| {
                assert_eq!(events[0]["outcome"], "accepted");
                assert_eq!(events[0]["source_evidence"]["verified"], true);
                assert_eq!(events.last().unwrap()["outcome"], "blocked");
                assert_eq!(events.last().unwrap()["facts"]["open_obligation"], reason);
                Ok(())
            });
    assert_eq!(refusal, Some(format!("Halt refused. {reason}")));

    let pr = data.issues[1].pull_requests.last().unwrap();
    pulls.get_mut(&pr.url).unwrap().at -= 60_000;
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert!(
        report
            .gaps
            .iter()
            .any(|gap| gap.contains("QSL-2: missing or stale GitHub head"))
    );
    assert!(independent_wait_obligation(&report, &event.halt).is_none());
}

#[test]
#[trace("FR-057-AC-5", "FR-057-AC-6")]
fn review_result_is_not_approval_and_failing_head_drives_build_investigation() {
    // QSL-4419 unposted result, QSL-4462 findings and QSL-4428 codegen failure.
    let (program, mut work, mut data, mut pulls) = pr_fixture(5697);
    let first = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(first.status, "UNKNOWN");
    assert!(first.next.is_none());
    work.assignments.push(from_value(json!({"agent_id":"opaque","name":"reviewer","ticket":"QSL-2","role":"reviewer","status":"done","reported_at_ms":NOW})).unwrap());
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("CHECK_REVIEW"));
    assert_eq!(report.next.as_deref(), Some("QSL-2"));
    assert_eq!(report.occupied, 1);
    assert!(report.reason().contains("5697"));
    work.assignments[0].reported_at_ms = 1;
    assert_eq!(
        decide(LANE, &program, &work, &data, NOW, &pulls)
            .unwrap()
            .next,
        None
    );
    for (review, check, action) in [
        ("CHANGES_REQUESTED", "SUCCESS", "RESOLVE_FINDINGS"),
        ("APPROVED", "FAILURE", "CHECK_BUILD"),
        ("APPROVED", "SUCCESS", "CHECK_MERGE"),
    ] {
        let fact = pulls.values_mut().next().unwrap();
        fact.review = Some(review.to_owned());
        fact.checks = Some(check.to_owned());
        assert_eq!(
            decide(LANE, &program, &work, &data, NOW, &pulls)
                .unwrap()
                .action,
            Some(action)
        );
    }
    for status in ["running", "waiting"] {
        work.assignments[0].status = from_value(json!(status)).unwrap();
        work.assignments[0].reported_at_ms = NOW;
        assert_eq!(
            decide(LANE, &program, &work, &data, NOW, &pulls)
                .unwrap()
                .status,
            "FULL"
        );
    }
    work.assignments.clear();
    data.projects[0].status = "Paused".into();
    assert!(
        decide(LANE, &program, &work, &data, NOW, &pulls)
            .unwrap()
            .next
            .is_none()
    );
    data.projects[0].status = "Started".into();
    data.issues[1]
        .blocked_by
        .push(crate::IssueId("missing".into()));
    assert!(
        decide(LANE, &program, &work, &data, NOW, &pulls)
            .unwrap()
            .next
            .is_none()
    );
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-8", "FR-058-AC-1")]
fn unknown_or_claimed_cleanup_does_not_starve_an_independent_ready_ticket() {
    let (program, work, mut data, mut pulls) = pr_fixture(5701);
    data.issues[1].state_type = WorkflowStateType::Completed;
    let pr = &mut data.issues[1].pull_requests[0];
    pr.status = crate::PullRequestStatus::Merged;
    pr.merged_at = Some("1970-01-01T01:23:19Z".into());
    let conflict = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(conflict.action, Some("START"));
    assert!(!conflict.gaps.is_empty());
    pulls.values_mut().next().unwrap().state = "MERGED".into();
    let mut report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("CHECK_CLEANUP"));
    let cleanup = recovery::fingerprint(&report).unwrap();
    assert!(report.advance());
    assert_eq!(report.next.as_deref(), Some("QSL-3"));
    assert_eq!(report.action, Some("START"));
    assert!(!report.advance());
    let start = recovery::fingerprint(&report).unwrap();
    let check = |spent| {
        let mut report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
        recovery::project(&mut report, spent);
        json!(report)
    };
    let after_cleanup = check(Some(vec![cleanup.clone()]));
    assert_eq!(after_cleanup["next"], "QSL-3");
    assert_eq!(after_cleanup["action"], "START");
    assert_eq!(after_cleanup["candidates"][0]["already_prompted"], true);
    assert_eq!(after_cleanup["candidates"][1]["already_prompted"], false);
    let after_wake = check(Some(vec![cleanup, start]));
    assert_eq!(after_wake["status"], "ALREADY_PROMPTED");
    assert!(after_wake["next"].is_null());
    assert_eq!(after_wake["candidates"][1]["ticket"], "QSL-3");
    assert_eq!(after_wake["candidates"][1]["already_prompted"], true);
    let unknown = check(None);
    assert_eq!(unknown["status"], "UNKNOWN");
    assert!(unknown["next"].is_null());
    pulls.values_mut().next().unwrap().at -= 60_000;
    let stale = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(stale.action, Some("START"));
    assert!(stale.gaps[0].contains("stale"));
    data.issues[1].pull_requests[0].merged_at = Some("1970-01-01T00:00:00Z".into());
    let historical = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(historical.action, Some("START"));
    assert!(historical.gaps.is_empty());
}

#[test]
#[trace("FR-057-AC-7")]
fn exact_service_slice_does_not_claim_a_second_pr_or_general_work() {
    // QSL-4419 PRs #5697 and #5655 have different owners.
    let (mut program, work, mut data, mut pulls) = pr_fixture(5655);
    let (_, _, mut second, other) = pr_fixture(5697);
    data.issues[1]
        .pull_requests
        .append(&mut second.issues[1].pull_requests);
    pulls.extend(other);
    pulls
        .values_mut()
        .for_each(|p| p.review = Some("CHANGES_REQUESTED".into()));
    let unbound = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(unbound.action, Some("SCOPE_PR"));
    assert_eq!(
        unbound.subject.as_deref(),
        Some(concat!(
            "https://github.com/agent-ix/example/pull/5655@",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, ",
            "https://github.com/agent-ix/example/pull/5697@",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        ))
    );
    let mut body = program.to_body().unwrap();
    body["lanes"][0]["binding"] = json!({"role":"code-lead","domain":"agent-ix/example","request":{
        "id":"driver","ticket":"QSL-2","scope_set_at_ms":42,"pr":5655}});
    program = ProgramScope::from_body("QSL", &body).unwrap();
    assert_eq!(program.to_body().unwrap(), body);
    let report = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(report.action, Some("RESOLVE_FINDINGS"));
    assert!(report.reason().contains("5655"));
    assert!(!report.reason().contains("5697"));
    for (role, action) in [("coder", "CODE"), ("reviewer", "REVIEW")] {
        let mut worker = body.clone();
        worker["lanes"][0]["binding"]["role"] = json!(role);
        let worker = ProgramScope::from_body("QSL", &worker).unwrap();
        let report = decide(LANE, &worker, &work, &data, NOW, &pulls).unwrap();
        assert_eq!(report.action, Some(action));
        assert!(report.reason().contains("5655"));
        assert!(!report.reason().contains("5697"));
    }
    let selected = &mut data.issues[1].pull_requests[0];
    selected.draft = true;
    selected.status = crate::PullRequestStatus::Draft;
    pulls.get_mut(&selected.url).unwrap().draft = true;
    for (role, action) in [("coder", Some("CODE")), ("reviewer", None)] {
        let mut worker = body.clone();
        worker["lanes"][0]["binding"]["role"] = json!(role);
        let worker = ProgramScope::from_body("QSL", &worker).unwrap();
        assert_eq!(
            decide(LANE, &worker, &work, &data, NOW, &pulls)
                .unwrap()
                .action,
            action
        );
    }
    let mut ambiguous = body.clone();
    ambiguous["lanes"][0]["binding"]["request"]["pr"] = json!(null);
    let no_pr = ProgramScope::from_body("QSL", &ambiguous).unwrap();
    let refused = decide(LANE, &no_pr, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(refused.status, "UNKNOWN");
    assert!(refused.action.is_none());
    assert!(refused.gaps[0].contains("identify a linked PR"));
    body["lanes"][0]["binding"]["domain"] = json!("other/repo");
    assert!(ProgramScope::from_body("QSL", &body).is_err());
    program.lanes[0]
        .binding
        .as_mut()
        .unwrap()
        .request
        .as_mut()
        .unwrap()
        .scope_set_at_ms = 41;
    assert_eq!(
        decide(LANE, &program, &work, &data, NOW, &pulls)
            .unwrap()
            .status,
        "UNKNOWN"
    );
    program.lanes[0].binding.as_mut().unwrap().request = None;
    program.lanes[0].slots = Some(2);
    let withdrawn = decide(LANE, &program, &work, &data, NOW, &pulls).unwrap();
    assert_eq!(withdrawn.status, "AVAILABLE");
    assert!(withdrawn.next.is_none());
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-5", "FR-057-AC-7", "FR-057-AC-11")]
fn requested_integration_batch_requires_a_current_request_and_no_active_worker() {
    // QSL-4540 batch queue and QSL-4421 preparation slice.
    let (mut program, mut work, mut data, _) = pr_fixture(5701);
    data.issues[1].pull_requests.clear();
    program.lanes[0].binding = Some(
        from_value(json!({"role":"integrator","domain":"agent-ix/example",
        "request":{"id":"batch-2","ticket":"QSL-2","scope_set_at_ms":42}}))
        .unwrap(),
    );
    let report = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(report.action, Some("RESUME_BATCH"));
    program.lanes[0].binding.as_mut().unwrap().role = crate::program_review::DutyRole::CodeLead;
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().action,
        Some("CHECK_WORK")
    );
    work.assignments.push(from_value(json!({"agent_id":"c","name":"coder","ticket":"QSL-2","role":"coder","status":"running","reported_at_ms":NOW})).unwrap());
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "IN_FLIGHT"
    );
    work.assignments[0].reported_at_ms = 0;
    let stale = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(stale.status, "UNKNOWN");
    assert!(stale.gaps[0].contains("stale or future worker report"));
    work.assignments[0].reported_at_ms = NOW;
    work.assignments[0].ticket = "QSL-999".into();
    let foreign = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(foreign.status, "UNKNOWN");
    assert!(foreign.gaps[0].contains("worker ticket outside assignment"));
    work.assignments[0].ticket = "QSL-2".into();
    data.issues[1].state_type = WorkflowStateType::Completed;
    let closed = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(closed.status, "UNKNOWN");
    assert!(closed.gaps[0].contains("worker ticket closed"));
}

#[test]
#[trace("FR-057-AC-2")]
fn host_skew_does_not_hide_stale_or_future_work() {
    let (program, mut work, data) = fixture();
    work.observed_at_ms = NOW + 22;
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-3")
    );
    for at in [NOW + 251, NOW - 10_001] {
        work.observed_at_ms = at;
        assert_eq!(
            evaluate(LANE, &program, &work, &data, NOW).unwrap_err(),
            "stale or future snapshot"
        );
    }
}

#[test]
#[trace("FR-059-AC-3", "FR-059-AC-6")]
fn a_display_accepts_a_record_within_its_lifetime_and_a_decision_only_a_fresh_one() {
    let (_, _, _, pulls) = pr_fixture(7);
    let stored = serde_json::to_string(pulls.values().next().unwrap()).unwrap();
    let record: evidence::Pull = serde_json::from_str(&stored).unwrap();
    let five_minutes = NOW + 300_000;
    assert!(record.fresh(NOW));
    assert!(
        !record.fresh(five_minutes),
        "a decision needs a record under 60 s"
    );
    let display = evidence::Freshness::Display(Duration::from_secs(600));
    assert!(evidence::accepted(&stored, five_minutes, display).is_some());
    assert!(evidence::accepted(&stored, NOW + 600_000, display).is_none());
    assert!(evidence::accepted(&stored, five_minutes, evidence::Freshness::Decision).is_none());
    assert!(
        !stored.contains("accept"),
        "the accepted age is never stored"
    );
}

#[test]
#[trace("FR-059-AC-6")]
fn the_program_prefetch_covers_every_lane_candidate_without_reading_a_lane_scope() {
    let (mut program, work, mut data, _) = pr_fixture(7);
    let lane_view = evidence::candidates(&program, &work, &data, NOW, None)
        .into_iter()
        .map(|(_, pr)| pr.url.clone())
        .collect::<BTreeSet<_>>();
    let union = |program: &ProgramScope, data: &WorkspaceSnapshot| {
        evidence::program_candidates(program, data, NOW)
            .into_iter()
            .map(|(_, pr)| pr.url.clone())
            .collect::<BTreeSet<_>>()
    };
    assert!(union(&program, &data).is_superset(&lane_view));
    assert_eq!(union(&program, &data).len(), 1);
    // An unstarted ticket's PR is no candidate unless a bound lane requested it.
    data.issues[1].state_type = WorkflowStateType::Unstarted;
    assert!(union(&program, &data).is_empty());
    program.lanes[0].binding = Some(
        from_value(json!({"role":"integrator","domain":"agent-ix/example",
            "request":{"id":"r1","ticket":"QSL-2","scope_set_at_ms":42,"pr":7}}))
        .unwrap(),
    );
    assert_eq!(union(&program, &data).len(), 1);
}

/// A tracker source that counts reads and can fail.
struct CountingSource {
    reads: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    fail: bool,
}

impl crate::WorkspaceSource for CountingSource {
    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, crate::Error> {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if self.fail {
            return Err(crate::Error::GraphQl {
                messages: "fixture failure".into(),
            });
        }
        Ok(WorkspaceSnapshot::default())
    }

    fn supports_bounded_read(&self) -> bool {
        true
    }

    fn fetch_workspace_bounded(
        &self,
        deadline: &crate::Deadline<'_>,
    ) -> Result<WorkspaceSnapshot, crate::Error> {
        deadline.remaining()?;
        self.fetch_workspace()
    }
}

struct FixedClock(i64);

impl crate::Clock for FixedClock {
    fn now_epoch_seconds(&self) -> i64 {
        self.0
    }
}

#[test]
#[trace("FR-057-AC-16")]
fn only_a_non_stop_check_refreshes_a_stale_snapshot_once() {
    let dir = tempfile::tempdir().unwrap();
    let now = 10_000;
    let service = |fail| {
        let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let service = crate::ReadService::with_clock(
            CountingSource {
                reads: reads.clone(),
                fail,
            },
            &dir.path().join(format!("cache-{fail}.sqlite")),
            FixedClock(now),
        )
        .unwrap();
        (service, reads)
    };
    let stale = WorkspaceSnapshot {
        fetched_at: now - crate::CACHE_TTL_SECONDS - 1,
        ..WorkspaceSnapshot::default()
    };
    let current = WorkspaceSnapshot {
        fetched_at: now - 10,
        ..WorkspaceSnapshot::default()
    };
    let reads = |r: &std::sync::Arc<std::sync::atomic::AtomicUsize>| {
        r.load(std::sync::atomic::Ordering::SeqCst)
    };

    let (mut s, r) = service(false);
    let kept = fresh_snapshot(&mut s, Ok(stale.clone()), true, now).unwrap();
    assert_eq!(
        (kept.fetched_at, reads(&r)),
        (stale.fetched_at, 0),
        "Stop never reads"
    );
    let kept = fresh_snapshot(&mut s, Ok(current.clone()), false, now).unwrap();
    assert_eq!((kept.fetched_at, reads(&r)), (current.fetched_at, 0));
    let fresh = fresh_snapshot(&mut s, Ok(stale.clone()), false, now).unwrap();
    assert_eq!(
        (fresh.fetched_at, reads(&r)),
        (now, 1),
        "one bounded refresh"
    );

    let (mut s, r) = service(true);
    let kept = fresh_snapshot(&mut s, Ok(stale.clone()), false, now).unwrap();
    assert_eq!(
        kept.fetched_at, stale.fetched_at,
        "a failed refresh keeps the stale one"
    );
    assert_eq!(reads(&r), 1);
}

struct RecordingReader(std::sync::Mutex<Vec<(Option<String>, Vec<String>)>>);

impl crate::fleet::activity::Reader for RecordingReader {
    fn read(&self, target: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
        self.0.lock().unwrap().push((
            target.map(str::to_owned),
            argv.iter().map(|arg| (*arg).to_owned()).collect(),
        ));
        Ok(r#"{"version":3,"observed_at_ms":1,"binding":{"machine":"terra","pane":"w27:p2","session":"s","process_id":1,"kind":"claude","address":"terra:FPC:2"},"assignments":[],"scope":null,"paused":null}"#.to_owned())
    }
}

#[test]
#[trace("FR-057-AC-2")]
fn a_lane_on_another_machine_is_read_there_over_its_ssh_target() {
    let reader = RecordingReader(Default::default());
    let target = Target {
        lane: "terra:FPC:2".to_owned(),
        program: "FPC".to_owned(),
    };
    let work = read_work_over(&reader, &target, "cave", Duration::from_secs(1)).unwrap();
    assert_eq!(work.binding.address, "terra:FPC:2");
    let calls = reader.0.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0.as_deref(), Some("cave"));
    assert_eq!(
        calls[0].1,
        ["agent-msg", "work", "--lead", "terra:FPC:2", "snapshot"]
    );
}
