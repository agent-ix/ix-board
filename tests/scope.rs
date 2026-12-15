// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Acceptance tests for explicit session work selection (FR-010).

use ix_board::{
    Initiative, Issue, IssueId, Milestone, Project, ProjectId, ScopeSelection, TeamKey,
    WorkflowStateType, WorkspaceSnapshot, select_scope,
};

fn project(id: &str, name: &str) -> Project {
    Project {
        id: ProjectId(id.into()),
        identifier: None,
        name: name.into(),
        updated_at: None,
        description: String::new(),
        content: None,
        status: "Started".into(),
        status_name: None,
        status_category: Default::default(),
        priority: 2,
        sort_order: 0.0,
        target_date: None,
        team_keys: vec![TeamKey("SWM".into())],
        milestones: vec![],
        initiatives: vec![Initiative {
            id: "initiative".into(),
            identifier: "I-10".into(),
            name: "Delivery".into(),
        }],
    }
}

/// Trace: FR-010-AC-8
#[test]
fn milestone_members_select_only_assigned_issues_and_union_with_tickets() {
    let mut selected = project("p", "Product");
    selected.milestones = vec![
        Milestone {
            id: "m1".into(),
            name: "M1 Spec".into(),
            description: None,
            sort_order: 1.0,
            target_date: None,
        },
        Milestone {
            id: "m2".into(),
            name: "M2 Core".into(),
            description: None,
            sort_order: 2.0,
            target_date: None,
        },
    ];
    let mut first = issue("SWM-1", None, WorkflowStateType::Completed);
    first.project_milestone_id = Some("m1".into());
    let mut later = issue("SWM-2", None, WorkflowStateType::Started);
    later.project_milestone_id = Some("m2".into());
    let snapshot = WorkspaceSnapshot {
        projects: vec![selected],
        issues: vec![first, later],
        fetched_at: 0,
    };
    let by_name = select_scope(
        &snapshot,
        &ScopeSelection {
            milestones: vec!["M1 Spec".into()],
            ..Default::default()
        },
    )
    .unwrap();
    let by_id = select_scope(
        &snapshot,
        &ScopeSelection {
            milestones: vec!["m1".into()],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(by_name, by_id);
    assert_eq!(by_name.issue_ids, [IssueId("SWM-1".into())].into());
    assert_eq!(by_name.project_ids, [ProjectId("p".into())].into());
    let union = select_scope(
        &snapshot,
        &ScopeSelection {
            milestones: vec!["m1".into()],
            tickets: vec!["SWM-2".into()],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(union.issue_ids.len(), 2);
    assert_eq!(union.done, 1);
    assert!(matches!(
        select_scope(
            &snapshot,
            &ScopeSelection {
                milestones: vec!["M3".into()],
                ..Default::default()
            }
        ),
        Err(ix_board::Error::ScopeSelection {
            kind: "milestone",
            matches: 0,
            ..
        })
    ));
}

/// Trace: FR-010-AC-8
#[test]
fn slash_in_project_or_milestone_name_resolves_with_or_without_qualification() {
    let mut first = project("p", "Project / Alpha");
    first.milestones = vec![Milestone {
        id: "m1".into(),
        name: "Derived W/M operators".into(),
        description: None,
        sort_order: 1.0,
        target_date: None,
    }];
    let mut second = project("q", "Another");
    second.milestones = vec![Milestone {
        id: "m2".into(),
        name: "Past-time / history profile".into(),
        description: None,
        sort_order: 1.0,
        target_date: None,
    }];
    let mut work = issue("SWM-1", None, WorkflowStateType::Started);
    work.project_milestone_id = Some("m1".into());
    let snapshot = WorkspaceSnapshot {
        projects: vec![first, second],
        issues: vec![work],
        fetched_at: 0,
    };
    for selector in [
        "Derived W/M operators",
        "Project / Alpha/Derived W/M operators",
        "Project / Alpha / Derived W/M operators",
        "p/Derived W/M operators",
    ] {
        let scope = select_scope(
            &snapshot,
            &ScopeSelection {
                milestones: vec![selector.into()],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(scope.issue_ids, [IssueId("SWM-1".into())].into());
    }
    assert!(
        select_scope(
            &snapshot,
            &ScopeSelection {
                milestones: vec!["Past-time / history profile".into()],
                ..Default::default()
            }
        )
        .is_ok()
    );
}

fn issue(id: &str, parent: Option<&str>, category: WorkflowStateType) -> Issue {
    Issue {
        id: IssueId(id.into()),
        identifier: id.into(),
        title: id.into(),
        description: None,
        state: "Review".into(),
        state_name: "Review".into(),
        state_type: category,
        parent_id: parent.map(|id| IssueId(id.into())),
        team_key: TeamKey("SWM".into()),
        assignee_id: None,
        assignee_name: None,
        project_id: Some(ProjectId("p".into())),
        project_milestone_id: None,
        priority: 2.0,
        sort_order: 0.0,
        blocked_by: vec![],
        created_at: None,
        updated_at: None,
        attachment_urls: vec![],
        attachments_complete: true,
        labels: Vec::new(),
        labels_complete: true,
        started_at: None,
        completed_at: None,
        pull_requests: Vec::new(),
    }
}

/// Trace: FR-010-AC-1, FR-010-AC-2
#[test]
fn tc_010_01_overlapping_selectors_count_leaves_once_and_exclude_terminal_nonwork() {
    let snapshot = WorkspaceSnapshot {
        projects: vec![project("p", "Product")],
        issues: vec![
            issue("SWM-1", None, WorkflowStateType::Completed),
            issue("SWM-2", Some("SWM-1"), WorkflowStateType::Completed),
            issue("SWM-3", None, WorkflowStateType::Started),
            issue("SWM-4", None, WorkflowStateType::Canceled),
            issue("SWM-5", None, WorkflowStateType::Duplicate),
        ],
        fetched_at: 10,
    };
    let selection = ScopeSelection {
        projects: vec!["Product".into()],
        initiatives: vec!["Delivery".into()],
        tickets: vec!["SWM-1".into()],
        ..ScopeSelection::default()
    };
    let scope = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(scope.issue_ids.len(), 5);
    assert_eq!(
        scope.leaf_ids,
        [IssueId("SWM-2".into()), IssueId("SWM-3".into())].into()
    );
    assert_eq!(scope.done, 1);
    assert_eq!(scope.remaining_by_stage.get("Review"), Some(&1));
    let subtree = select_scope(
        &snapshot,
        &ScopeSelection {
            tickets: vec!["SWM-1".into()],
            ..ScopeSelection::default()
        },
    )
    .unwrap();
    assert_eq!(subtree.leaf_ids, [IssueId("SWM-2".into())].into());
    let by_identifier = select_scope(
        &snapshot,
        &ScopeSelection {
            initiatives: vec!["i-10".into()],
            ..ScopeSelection::default()
        },
    )
    .unwrap();
    let by_name = select_scope(
        &snapshot,
        &ScopeSelection {
            initiatives: vec!["Delivery".into()],
            ..ScopeSelection::default()
        },
    )
    .unwrap();
    assert_eq!(by_identifier, by_name);
}

/// Trace: FR-010-AC-3, FR-046-AC-4, FR-046-AC-8
#[test]
fn tc_010_02_unknown_ambiguous_and_cyclic_scope_is_refused() {
    let mut snapshot = WorkspaceSnapshot {
        projects: vec![project("p", "Product"), project("q", "Product")],
        issues: vec![],
        fetched_at: 0,
    };
    for name in ["Missing", "Product"] {
        assert!(matches!(
            select_scope(
                &snapshot,
                &ScopeSelection {
                    projects: vec![name.into()],
                    ..ScopeSelection::default()
                }
            ),
            Err(ix_board::Error::ScopeSelection { .. })
        ));
    }
    snapshot.issues = vec![
        issue("SWM-1", Some("SWM-2"), WorkflowStateType::Started),
        issue("SWM-2", Some("SWM-1"), WorkflowStateType::Started),
    ];
    assert!(matches!(
        select_scope(
            &snapshot,
            &ScopeSelection {
                tickets: vec!["SWM-1".into()],
                ..ScopeSelection::default()
            }
        ),
        Err(ix_board::Error::ParentCycle { .. })
    ));
    // With SWM-2 gone, SWM-1's ancestry ends at it and it counts as a leaf.
    snapshot.issues.pop();
    let scope = select_scope(
        &snapshot,
        &ScopeSelection {
            tickets: vec!["SWM-1".into()],
            ..ScopeSelection::default()
        },
    )
    .unwrap();
    assert_eq!(scope.leaf_ids, [IssueId("SWM-1".into())].into());
}

/// Trace: FR-010-AC-5
#[test]
fn team_boundary_includes_unprojected_work_and_intersects_project_scope() {
    let mut foreign = issue("AGE-1", Some("SWM-1"), WorkflowStateType::Started);
    foreign.team_key = TeamKey("AGE".into());
    let mut unprojected = issue("SWM-3", None, WorkflowStateType::Started);
    unprojected.project_id = None;
    let mut unrelated = project("q", "Other team");
    unrelated.team_keys = vec![TeamKey("AGE".into())];
    let snapshot = WorkspaceSnapshot {
        projects: vec![project("p", "Product"), unrelated],
        issues: vec![
            issue("SWM-1", None, WorkflowStateType::Completed),
            issue("SWM-2", None, WorkflowStateType::Completed),
            foreign,
            unprojected,
        ],
        fetched_at: 0,
    };
    let mut selection = ScopeSelection {
        team: Some(TeamKey("SWM".into())),
        ..ScopeSelection::default()
    };
    let all = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(all.issue_ids.len(), 3);
    assert_eq!(all.project_ids, [ProjectId("p".into())].into());
    // Global ancestry prevents a parent with a foreign child becoming a leaf.
    assert_eq!(
        all.leaf_ids,
        [IssueId("SWM-2".into()), IssueId("SWM-3".into())].into()
    );
    assert_eq!(all.done, 1);
    selection.projects = vec!["Product".into()];
    let scoped = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(scoped.issue_ids.len(), 2);
    assert_eq!(scoped.leaf_ids, [IssueId("SWM-2".into())].into());
    selection.projects.clear();
    selection.initiatives = vec!["Delivery".into()];
    assert_eq!(
        select_scope(&snapshot, &selection).unwrap().issue_ids,
        scoped.issue_ids
    );
    selection.initiatives.clear();
    selection.tickets = vec!["SWM-1".into()];
    let subtree = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(subtree.issue_ids, [IssueId("SWM-1".into())].into());
    assert!(subtree.leaf_ids.is_empty());
    selection.team = Some(TeamKey("MISSING".into()));
    assert!(matches!(
        select_scope(&snapshot, &selection),
        Err(ix_board::Error::ScopeSelection {
            kind: "team",
            matches: 0,
            ..
        })
    ));
}

/// Trace: FR-010-AC-6
#[test]
fn project_scope_does_not_expand_into_descendants_in_other_projects() {
    let mut moved_child = issue("SWM-2", Some("SWM-3"), WorkflowStateType::Started);
    moved_child.project_id = Some(ProjectId("q".into()));
    let mut other = project("q", "Other");
    other.initiatives.clear();
    let snapshot = WorkspaceSnapshot {
        projects: vec![project("p", "Product"), other],
        issues: vec![
            issue("SWM-1", None, WorkflowStateType::Started),
            issue("SWM-3", Some("SWM-1"), WorkflowStateType::Started),
            moved_child,
        ],
        fetched_at: 0,
    };
    let mut selection = ScopeSelection {
        projects: vec!["Product".into()],
        team: Some(TeamKey("SWM".into())),
        ..Default::default()
    };
    let scoped = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(
        scoped.issue_ids,
        [IssueId("SWM-1".into()), IssueId("SWM-3".into())].into()
    );
    assert_eq!(scoped.project_ids, [ProjectId("p".into())].into());
    assert!(scoped.leaf_ids.is_empty());
    selection.projects.clear();
    selection.initiatives = vec!["Delivery".into()];
    assert_eq!(
        select_scope(&snapshot, &selection).unwrap().issue_ids,
        scoped.issue_ids
    );
    selection.initiatives.clear();
    selection.projects = vec!["Product".into()];
    selection.tickets = vec!["SWM-1".into()];
    let subtree = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(subtree.issue_ids.len(), 3);
    assert_eq!(subtree.leaf_ids, [IssueId("SWM-2".into())].into());
    selection.tickets.clear();
    selection.projects.clear();
    let whole_team = select_scope(&snapshot, &selection).unwrap();
    assert_eq!(whole_team.issue_ids.len(), 3);
    assert_eq!(whole_team.leaf_ids, subtree.leaf_ids);
}
