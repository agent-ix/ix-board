// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::{IssueId, ProjectStatusCategory, WorkflowStateType, program_store::MemoryStore};
use ix_trace_rs::trace;
use serde_json::{from_value, json};
use std::collections::BTreeMap;

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-3")]
fn observer_snapshot_selection_is_cache_only_unless_effect_is_explicit() {
    let cached_reads = std::sync::atomic::AtomicUsize::new(0);
    let refresh_reads = std::sync::atomic::AtomicUsize::new(0);
    let selected = live::snapshot_for_tick(
        true,
        || {
            cached_reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok::<_, ()>("cached")
        },
        || {
            refresh_reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok("fresh")
        },
    )
    .unwrap();
    assert_eq!(selected, "cached");
    assert_eq!(cached_reads.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(refresh_reads.load(std::sync::atomic::Ordering::SeqCst), 0);

    let selected =
        live::snapshot_for_tick(false, || Ok::<_, ()>("cached"), || Ok("fresh")).unwrap();
    assert_eq!(selected, "fresh");
}

const LANE: &str = "host:swm:worker";
const PLANNER: &str = "host:swm:plan";

#[test]
#[trace("FR-058-AC-4", "FR-061-AC-3", "FR-061-AC-5")]
fn automation_lane_events_cannot_staff_siblings_or_claim_queue_shortage() {
    let (mut store, def, data) = fixture();
    let approved = approve()
        .write(&mut store, &def, PLANNER, || Ok(data))
        .unwrap();
    let mut policy = approved.scope().automation.clone();
    policy.queues[0].lanes.push("other:swm:sibling".into());
    let mut unrelated = policy.queues[0].clone();
    unrelated.lanes = vec!["other:swm:unrelated".into()];
    unrelated.name = "other".into();
    policy.queues.push(unrelated);
    let lanes = [LANE.to_uppercase()];
    let selected = Some(lanes.as_slice());
    let queues = live::selected_queues(&policy, selected);
    assert_eq!(queues.len(), 1);
    assert_eq!(queues[0].lanes, [LANE]);
    let low = json!({"lane":LANE});
    assert_eq!(
        live::queue_shortage(selected, &queues[0], std::slice::from_ref(&low), true),
        None
    );
    assert!(live::selected_queues(&policy, Some(&["unrelated:swm:unknown".into()])).is_empty());
    assert_eq!(live::selected_queues(&policy, None), policy.queues);
    assert_eq!(
        live::queue_shortage(None, &policy.queues[0], std::slice::from_ref(&low), true),
        None
    );
    assert_eq!(
        live::queue_shortage(
            None,
            &policy.queues[0],
            &[low, json!({"lane":"other:swm:sibling"})],
            true
        ),
        Some(true)
    );
}

fn fixture() -> (MemoryStore, ProgramDefinition, WorkspaceSnapshot) {
    let program: ProgramScope = from_value(json!({
        "version":1,"program":"SWM","planner":PLANNER,"orchestrator":"host:swm:orchestrator",
        "lanes":[{"address":LANE,"slots":1}],
        "scope":{"refs":[{"kind":"project","id":"p"}],"set_by":PLANNER,"set_at_ms":42}
    }))
    .unwrap();
    let project = from_value(json!({
        "id":"p","identifier":null,"name":"Projects","updated_at":"stamp","description":"",
        "content":null,"status":"Started","status_category":"started","priority":0,"sort_order":0.0,
        "target_date":null,"team_keys":[],"milestones":[],"initiatives":[]
    }))
    .unwrap();
    let issues = (1..=5)
        .map(|n| {
            from_value(json!({
                "id":format!("id-{n}"),"identifier":format!("SWM-{n}"),"title":"Task",
                "state":"Specced","state_name":"Specced","state_type":"unstarted","team_key":"SWM",
                "project_id":"p","priority":0.0,"sort_order":n,"blocked_by":[],"attachment_urls":[],
                "attachments_complete":true
            }))
            .unwrap()
        })
        .collect();
    let mut store = MemoryStore::default();
    let def = program_registry::create(&mut store, &program, PLANNER).unwrap();
    (
        store,
        def,
        WorkspaceSnapshot {
            projects: vec![project],
            issues,
            fetched_at: 42,
        },
    )
}

fn approve() -> Approval {
    Approval::ApproveQueue {
        program: "SWM".into(),
        name: "compiler".into(),
        lanes: vec![LANE.into()],
        tickets: vec!["SWM-3".into(), "SWM-1".into(), "SWM-2".into()],
        target_inventory: 2,
    }
}

#[test]
#[trace("FR-061-AC-1", "FR-061-AC-5")]
fn automation_grants_require_planner_and_current_revision() {
    let (mut store, def, data) = fixture();
    assert!(def.scope().to_body().unwrap().get("automation").is_none());
    assert!(
        approve()
            .write(&mut store, &def, LANE, || panic!("unauthorized read"))
            .is_err()
    );
    let granted = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    assert!(
        approve()
            .write(&mut store, &def, PLANNER, || Ok(data.clone()))
            .is_err()
    );
    assert!(
        approve()
            .write(&mut store, &granted, PLANNER, || Ok(data.clone()))
            .is_err()
    );
    let revoked = Approval::RevokeQueue {
        program: "SWM".into(),
        name: "compiler".into(),
    }
    .write(&mut store, &granted, PLANNER, || {
        panic!("revoke requires no tracker")
    })
    .unwrap();
    assert!(revoked.scope().automation.is_empty());
    let mut missing = data;
    missing.issues.pop();
    missing.issues[0].project_id = None;
    assert!(
        approve()
            .write(&mut store, &revoked, PLANNER, || Ok(missing))
            .is_err()
    );
}

#[test]
#[trace("FR-061-AC-2", "FR-061-AC-3")]
fn automation_fixed_order_skips_blocked_spent_owned_and_unapproved() {
    let (mut store, def, mut data) = fixture();
    let approved = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    let p = approved.scope();
    let queue = &p.automation.queues[0];
    let mut held = BTreeMap::new();
    let select =
        |d: &WorkspaceSnapshot, h: &BTreeMap<String, crate::work_scope::Scope>, s: &[String]| {
            plan::inventory(p, queue, LANE, d, h, s).unwrap().append
        };
    assert_eq!(select(&data, &held, &[]), ["SWM-3", "SWM-1"]);
    data.issues[2].blocked_by.push(IssueId("id-4".into()));
    assert_eq!(select(&data, &held, &[]), ["SWM-1", "SWM-2"]);
    let mut old = plan::append(None, &["SWM-1".into()], "old");
    old.refs[0].label = Some("existing".into());
    old.description = Some("preserve me".into());
    held.insert(LANE.into(), old.clone());
    data.issues[3].state_type = WorkflowStateType::Completed;
    let chosen = select(&data, &held, &[]);
    assert_eq!(chosen, ["SWM-3"]);
    let new = plan::append(Some(&old), &chosen, "new");
    assert_eq!(new.refs.first(), old.refs.first());
    assert_eq!(new.description, old.description);
    assert_eq!(new.tickets(), ["SWM-1", "SWM-3"]);
    held.insert(
        "other:swm:worker".into(),
        plan::append(None, &chosen, "different"),
    );
    let spent = ["SWM-2".into()];
    assert!(select(&data, &held, &spent).is_empty());
    held.clear();
    held.insert("other:swm:worker".into(), p.scope.clone().unwrap());
    assert!(
        select(&data, &held, &[]).is_empty(),
        "a broad manual assignment already owns the project"
    );
    held.clear();
    data.issues[0].assignee_id = Some("someone".into());
    data.issues[2].attachments_complete = false;
    assert!(select(&data, &held, &spent).is_empty());
    assert!(plan::inventory(p, queue, "host:swm:other", &data, &held, &[]).is_err());
}

#[test]
#[trace("FR-061-AC-2", "FR-061-AC-3")]
fn automation_inventory_preserves_work_and_defers_unknown_ownership() {
    let (mut store, def, mut data) = fixture();
    let approved = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    let p = approved.scope();
    let q = &p.automation.queues[0];
    let mut held = BTreeMap::new();
    let existing = plan::append(None, &["SWM-4".into(), "SWM-5".into()], "manual");
    held.insert(LANE.into(), existing);
    data.issues[3].state_type = WorkflowStateType::Started;
    let full = plan::inventory(p, q, LANE, &data, &held, &[]).unwrap();
    assert_eq!(full.actionable, 2);
    assert!(full.append.is_empty());
    data.issues[4].state_type = WorkflowStateType::Completed;
    data.issues[0].parent_id = Some(IssueId("id-3".into()));
    let one = plan::inventory(p, q, LANE, &data, &held, &[]).unwrap();
    assert_eq!(
        one.append,
        ["SWM-1"],
        "skip a parent that would grant descendants"
    );
    data.issues.pop();
    assert!(plan::inventory(p, q, LANE, &data, &held, &[]).is_err());
}

#[test]
#[trace("FR-061-AC-4")]
fn automation_project_approval_waits_and_rejects_pause_change_or_replay() {
    let (mut store, def, mut data) = fixture();
    let approve = || Approval::ApproveStart {
        program: "SWM".into(),
        project: "p".into(),
        after: vec!["SWM-1".into()],
    };
    assert!(
        approve()
            .write(&mut store, &def, PLANNER, || Ok(data.clone()))
            .is_err()
    );
    data.projects[0].status_category = ProjectStatusCategory::Planned;
    data.projects[0].status = "Planned".into();
    let granted = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    let p = granted.scope();
    let mut start = p.automation.starts[0].clone();
    assert!(!plan::start_ready(p, &data, &start).unwrap());
    data.issues[0].state_type = WorkflowStateType::Completed;
    assert!(plan::start_ready(p, &data, &start).unwrap());
    data.projects[0].status = "Paused".into();
    assert!(plan::start_ready(p, &data, &start).is_err());
    data.projects[0].status = "Planned".into();
    data.projects[0].updated_at = Some("changed".into());
    assert!(plan::start_ready(p, &data, &start).is_err());
    data.projects[0].updated_at = Some("stamp".into());
    start.state = StartState::Claimed;
    assert!(plan::start_ready(p, &data, &start).is_err());
}

#[test]
#[trace("FR-061-AC-6")]
fn automation_coordinator_can_only_be_removed_with_guard_off() {
    use program_registry::{ProgramFields, set_fields};
    let (mut store, _, _) = fixture();
    let set = ProgramFields {
        coordinator: Some("host:swm:coordinator".into()),
        enforce: Some(true),
        ..Default::default()
    };
    set_fields(&mut store, "SWM", PLANNER, set).unwrap();
    let clear = ProgramFields {
        clear_coordinator: true,
        ..Default::default()
    };
    assert!(set_fields(&mut store, "SWM", PLANNER, clear.clone()).is_err());
    let off = ProgramFields {
        enforce: Some(false),
        ..clear
    };
    let program = set_fields(&mut store, "SWM", PLANNER, off).unwrap();
    assert!(program.scope().coordinator.is_none());
}

#[test]
#[trace("FR-061-AC-1", "FR-061-AC-3", "FR-055-AC-11")]
fn automation_new_competing_roster_invalidates_a_prior_grant_even_with_case_changes() {
    let (mut store, def, data) = fixture();
    let granted = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    let before = program_registry::Programs::read(&mut store).unwrap();
    plan::unique_owner(&before, granted.name(), LANE).unwrap();
    assert!(plan::unique_owner(&before, "OTHER", LANE).is_err());
    for spelling in [LANE.to_owned(), LANE.to_uppercase()] {
        let mut changed = store.clone();
        let mut other = ProgramScope::new("OTHER");
        other.lanes = granted.scope().lanes.clone();
        other.lanes[0].address = spelling;
        program_registry::create(&mut changed, &other, PLANNER).unwrap();
        let now = program_registry::Programs::read(&mut changed).unwrap();
        assert_eq!(
            program_registry::fetch(&mut changed, "SWM")
                .unwrap()
                .revision(),
            granted.revision()
        );
        assert!(
            plan::unique_owner(&now, granted.name(), LANE)
                .unwrap_err()
                .contains("ambiguous roster")
        );
    }
}

#[test]
#[trace("FR-061-AC-4")]
fn automation_project_claim_rechecks_expiry_membership_and_reopened_prerequisites() {
    let (mut store, def, mut data) = fixture();
    data.projects[0].status_category = ProjectStatusCategory::Planned;
    data.projects[0].status = "Planned".into();
    data.issues[0].state_type = WorkflowStateType::Completed;
    let granted = Approval::ApproveStart {
        program: "SWM".into(),
        project: "p".into(),
        after: vec!["SWM-1".into()],
    }
    .write(&mut store, &def, PLANNER, || Ok(data.clone()))
    .unwrap();
    let p = granted.scope();
    let start = &p.automation.starts[0];
    assert!(plan::start_ready(p, &data, start).unwrap());
    let now = data.fetched_at + 61;
    assert!(
        plan::confirm_start(p, &data, start, now)
            .unwrap_err()
            .contains("expired")
    );
    data.fetched_at = now;
    plan::confirm_start(p, &data, start, now).unwrap();
    data.issues[0].state_type = WorkflowStateType::Started;
    assert!(
        plan::confirm_start(p, &data, start, now)
            .unwrap_err()
            .contains("reopened")
    );
    data.issues[0].state_type = WorkflowStateType::Completed;
    data.issues[0].project_id = None;
    assert!(
        plan::confirm_start(p, &data, start, now)
            .unwrap_err()
            .contains("out-of-scope")
    );
}

#[test]
#[trace("FR-061-AC-3", "FR-069-AC-3")]
fn an_append_keeps_the_description_without_a_block_token() {
    let mut held = plan::append(None, &["PROG-1".into()], "orchestrator");
    held.description = Some("block/limits: finish the limits table".into());
    let next = plan::append(Some(&held), &["PROG-2".into()], "orchestrator");
    assert_eq!(next.description.as_deref(), Some("finish the limits table"));
    held.description = Some("block/limits was merged".into());
    let next = plan::append(Some(&held), &["PROG-2".into()], "orchestrator");
    assert_eq!(next.description.as_deref(), Some("block/limits was merged"));
}

#[test]
#[trace("FR-061-AC-2", "FR-055-AC-19")]
fn same_revision_with_different_grant_or_assignment_mode_is_not_authority() {
    let (mut store, def, data) = fixture();
    let approved = approve()
        .write(&mut store, &def, PLANNER, || Ok(data.clone()))
        .unwrap();
    let scope = approved.scope();
    let mut other = scope.clone();
    let mut grant = scope.automation.queues[0].clone();
    grant.approval_id.push('x');
    assert!(plan::inventory(scope, &grant, LANE, &data, &BTreeMap::new(), &[]).is_err());
    other.assignment = crate::program_review::AssignmentMode::Blocks;
    let changed = ProgramDefinition::new(approved.revision(), other);
    assert!(!crate::plan::authority::program::same(&approved, &changed));
    assert!(crate::plan::authority::program::same(&approved, &approved));
}
