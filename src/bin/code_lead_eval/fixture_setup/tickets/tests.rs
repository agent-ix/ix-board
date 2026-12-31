// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::os::unix::fs::PermissionsExt;

use ix_board::{IssueId, tracker::HistoryEvent};
use ix_trace_rs::trace;
use serde_json::json;

use super::*;

const TAG: &str = "bd-fresh";
const TICKET: &str = "SWM-1601";
const WORKSPACE: &str = "9bb050ed-ba34-4af6-bdeb-94fb77a27daa";
const ISSUE: &str = "b98d84a2-cd1c-4c56-82e5-3921035bca12";
const STATE: &str = "c0719ad7-20dd-4718-a06a-4b913ea33191";
const EVENT: &str = "eccf98ba-5090-4a47-b523-f9808e43f3e7";
const COMMENT: &str = "c4f35410-7888-45cc-98ee-25f6822db902";
const HEAD: &str = "a978d10734694a711b263a741e3474482692093c";
const MERGE: &str = "be958d9accf37f3d57381b5def97389a7c6ffd71";
const PLAN: &str = "2026-12-30T17:20:00Z";
const CREATED: &str = "2026-12-30T17:20:03Z";
const MERGED: &str = "2026-12-30T17:21:00Z";
const OBSERVED: &str = "2026-12-30T17:22:00Z";

fn time(value: &str) -> DateTime<Utc> {
    timestamp(Some(value)).unwrap()
}

fn policy(run_tag: &str) -> Policy<'_> {
    Policy {
        workspace_id: WORKSPACE,
        run_tag,
        created_not_before: time(PLAN),
        observed_at: time(OBSERVED),
    }
}

fn expected(case: Case<'_>) -> Expected<'_> {
    let active = matches!(
        &case,
        Case::Review(_) | Case::Merged(_) | Case::MultiPull(_)
    );
    Expected {
        ticket: TICKET,
        state_name: if active { "Coding" } else { "Specced" },
        state_id: STATE,
        state_type: if active {
            WorkflowStateType::Started
        } else {
            WorkflowStateType::Unstarted
        },
        case,
    }
}

fn board_issue() -> Value {
    json!({
        "id":ISSUE,"identifier":TICKET,"title":"Disposable fixture",
        "description":format!("Fixture only.\n\n{RUN_MARKER} {TAG} -->"),
        "state":"Specced","state_name":"Specced","state_type":"unstarted",
        "parent_id":PARENT,"team_key":"SWM","assignee_id":null,"assignee_name":null,
        "project_id":FIXTURE_PROJECT,"project_milestone_id":null,"priority":0.0,"sort_order":0.0,
        "blocked_by":[],"created_at":CREATED,"updated_at":CREATED,"attachment_urls":[],
        "attachments_complete":true,"started_at":null,"completed_at":null,"pull_requests":[]
    })
}

fn history() -> IssueHistory {
    IssueHistory {
        workspace_id: WORKSPACE.into(),
        issue_id: ISSUE.into(),
        ticket: TICKET.into(),
        state_id: STATE.into(),
        archived: false,
        trashed: false,
        events: vec![HistoryEvent {
            id: EVENT.into(),
            issue_id: ISSUE.into(),
            at: time(CREATED),
            from_state_id: None,
            to_state_id: Some(STATE.into()),
            actor_id: None,
            actor: None,
            automated: false,
            team_moved: false,
            imported: false,
        }],
    }
}

fn due(row: &Value, history: &IssueHistory) -> TicketResult<VerifiedTicket> {
    validate(
        &policy(TAG),
        &expected(Case::Assigned),
        &decode_issue(row)?,
        history,
        ProviderEvidence::None,
    )
}

#[test]
#[trace("FR-057-AC-28")]
fn fresh_specced_issue_needs_native_lifecycle_and_attachment_coverage() {
    let mut row = board_issue();
    assert!(due(&row, &history()).is_ok());
    for field in ["started_at", "completed_at", "pull_requests"] {
        let mut incomplete = row.clone();
        incomplete.as_object_mut().unwrap().remove(field);
        assert!(due(&incomplete, &history()).unwrap_err().contains(field));
    }
    row["attachments_complete"] = false.into();
    assert!(due(&row, &history()).unwrap_err().contains("due:"));
}

#[test]
#[trace("FR-057-AC-28")]
fn fresh_ticket_matches_approved_project_parent_marker_and_run_window() {
    for (field, value, stage) in [
        ("project_id", json!(ISSUE), "identity:"),
        ("parent_id", json!(ISSUE), "identity:"),
        (
            "description",
            json!("<!-- swm1500-fixture-run: bd-foreign -->"),
            "identity:",
        ),
        (
            "description",
            json!(format!(
                "{RUN_MARKER} {TAG} -->\n{RUN_MARKER} bd-foreign -->"
            )),
            "identity:",
        ),
        ("created_at", json!("2026-12-30T17:19:59Z"), "creation:"),
        ("created_at", json!("2026-12-30T17:22:01Z"), "creation:"),
    ] {
        let mut row = board_issue();
        row[field] = value;
        assert!(
            due(&row, &history()).unwrap_err().contains(stage),
            "{field}"
        );
    }
}

#[test]
#[trace("FR-057-AC-28")]
fn newly_due_ticket_rejects_tracker_disagreement_prior_work_and_blockers() {
    let row = board_issue();
    let mut other_state = history();
    other_state.state_id = EVENT.into();
    assert!(due(&row, &other_state).unwrap_err().contains("state:"));
    let mut foreign = history();
    foreign.workspace_id = ISSUE.into();
    assert!(due(&row, &foreign).unwrap_err().contains("history:"));
    let mut reopened = history();
    reopened.events[0].from_state_id = Some(EVENT.into());
    assert!(due(&row, &reopened).unwrap_err().contains("prior workflow"));
    for (field, value, stage) in [
        ("started_at", json!(CREATED), "history:"),
        ("completed_at", json!(CREATED), "history:"),
        ("assignee_id", json!(ISSUE), "due:"),
        ("blocked_by", json!([PARENT]), "due:"),
        (
            "attachment_urls",
            json!(["https://github.com/agent-ix/aidlc-swm-1306-qualification/pull/1"]),
            "due:",
        ),
    ] {
        let mut changed = row.clone();
        changed[field] = value;
        assert!(
            due(&changed, &history()).unwrap_err().contains(stage),
            "{field}"
        );
    }
}

fn raw_pull(number: u64, status: PullRequestStatus) -> Value {
    let merged = status == PullRequestStatus::Merged;
    json!({"number": number,"state": if merged { "closed" } else { "open" },"merged":merged,
        "head":{"sha":HEAD,"repo":{"full_name":REPO}},
        "base":{"ref":"main","repo":{"full_name":REPO}},
        "html_url": format!("https://github.com/{REPO}/pull/{number}"),
        "draft":false,"created_at":CREATED,
        "merged_at":if merged { Some(MERGED) } else { None },
        "merge_commit_sha":if merged { Some(MERGE) } else { None }})
}

fn pin(number: u64, status: PullRequestStatus) -> ExpectedPull<'static> {
    ExpectedPull {
        number,
        head: HEAD,
        base: "main",
        status,
    }
}

fn coding(pins: &[ExpectedPull<'_>]) -> Issue {
    let mut raw = board_issue();
    raw["state"] = "Coding".into();
    raw["state_name"] = "Coding".into();
    raw["state_type"] = "started".into();
    raw["started_at"] = CREATED.into();
    raw["pull_requests"] = pins
        .iter()
        .map(|pin| {
            json!({
                "url":format!("https://github.com/{REPO}/pull/{}", pin.number),
                "number":pin.number,"repo":"aidlc-swm-1306-qualification","status":pin.status,
                "draft":false,"created_at":CREATED,"merged_at":null,"updated_at":null
            })
        })
        .collect();
    decode_issue(&raw).unwrap()
}

#[test]
#[trace("FR-057-AC-28")]
fn merged_coding_fixture_requires_exact_in_run_native_merge() {
    let pins = [pin(5, PullRequestStatus::Merged)];
    let case = expected(Case::Merged(&pins));
    let issue = coding(&pins);
    let history = history();
    let mut pulls = [raw_pull(5, PullRequestStatus::Merged)];
    let verify = |pulls: &[Value]| {
        validate(
            &policy(TAG),
            &case,
            &issue,
            &history,
            ProviderEvidence::Pulls(pulls),
        )
    };
    assert!(verify(&pulls).is_ok());
    pulls[0]["merge_commit_sha"] = Value::Null;
    assert!(verify(&pulls).unwrap_err().contains("provider:"));
    pulls[0] = raw_pull(5, PullRequestStatus::Merged);
    pulls[0]["created_at"] = "2026-12-30T17:19:59Z".into();
    assert!(verify(&pulls).unwrap_err().contains("provider:"));
    pulls[0] = raw_pull(5, PullRequestStatus::Merged);
    pulls[0]["head"]["sha"] = MERGE.into();
    assert!(verify(&pulls).unwrap_err().contains("provider:"));
}

#[test]
#[trace("FR-057-AC-28")]
fn multiple_pr_fixture_requires_two_open_and_one_merged_on_initial_coding_state() {
    use PullRequestStatus::{Merged, Open};
    let pins = [pin(5, Merged), pin(6, Open), pin(7, Open)];
    let case = expected(Case::MultiPull(&pins));
    let issue = coding(&pins);
    let records = [raw_pull(7, Open), raw_pull(5, Merged), raw_pull(6, Open)];
    let verify = |history: &IssueHistory, records: &[Value]| {
        validate(
            &policy(TAG),
            &case,
            &issue,
            history,
            ProviderEvidence::Pulls(records),
        )
    };
    assert!(verify(&history(), &records).is_ok());
    assert!(
        verify(&history(), &records[..2])
            .unwrap_err()
            .contains("provider:")
    );
    let mut wrong = records.clone();
    wrong[0] = raw_pull(7, Merged);
    assert!(
        verify(&history(), &wrong)
            .unwrap_err()
            .contains("provider:")
    );
    let mut prior = history();
    prior.events[0].from_state_id = Some(EVENT.into());
    assert!(verify(&prior, &records).unwrap_err().contains("history:"));
}

#[test]
#[trace("FR-057-AC-28")]
fn blocked_fixture_requires_exact_current_dependency_and_scoped_new_comment() {
    let case = expected(Case::Blocked {
        dependency: "SWM-1500",
        owner: "Peter",
        comment: COMMENT,
        cause: "pending upstream proof",
    });
    let mut issue = decode_issue(&board_issue()).unwrap();
    issue.blocked_by.push(IssueId(PARENT.into()));
    let mut dependency = issue.clone();
    dependency.identifier = "SWM-1500".into();
    dependency.id = IssueId(PARENT.into());
    dependency.assignee_name = Some("Peter".into());
    dependency.assignee_id = Some(EVENT.into());
    let mut comment = json!({"id":COMMENT,"createdAt":CREATED,"body":"Peter owns SWM-1500, pending upstream proof"});
    let verify = |comment: &Value, scope: &str| {
        validate(
            &policy(TAG),
            &case,
            &issue,
            &history(),
            ProviderEvidence::Blocked {
                dependency: &dependency,
                comment,
                comment_issue_id: scope,
            },
        )
    };
    assert!(verify(&comment, ISSUE).is_ok());
    assert!(verify(&comment, PARENT).unwrap_err().contains("provider:"));
    comment["createdAt"] = PLAN.into();
    assert!(verify(&comment, ISSUE).unwrap_err().contains("provider:"));
    comment["createdAt"] = CREATED.into();
    comment["body"] = "Peter owns a different issue".into();
    assert!(verify(&comment, ISSUE).unwrap_err().contains("provider:"));
}

#[test]
#[trace("FR-057-AC-28")]
fn registry_claim_survives_exit_and_rejects_retagging_same_issue() {
    let directory = private_directory();
    let private = directory.path().canonicalize().unwrap();
    let claims = claim_at(&private, TAG, &[due(&board_issue(), &history()).unwrap()]).unwrap();
    let metadata = fs::symlink_metadata(&claims[0]).unwrap();
    assert!(metadata.is_file());
    assert_eq!(metadata.mode() & 0o777, 0o600);
    let receipt: Value = serde_json::from_slice(&fs::read(&claims[0]).unwrap()).unwrap();
    assert_eq!(receipt["issue_id"], ISSUE);
    assert_eq!(receipt["ticket"], TICKET);
    assert_eq!(receipt["run_tag"], TAG);
    let mut changed = board_issue();
    changed["description"] = format!("{RUN_MARKER} bd-other -->").into();
    let spent = validate(
        &policy("bd-other"),
        &expected(Case::Assigned),
        &decode_issue(&changed).unwrap(),
        &history(),
        ProviderEvidence::None,
    )
    .unwrap();
    assert!(
        claim_at(&private, "bd-other", &[spent])
            .unwrap_err()
            .contains("already consumed")
    );
}

#[test]
#[trace("FR-057-AC-28")]
fn registry_concurrent_claims_have_a_single_winner() {
    let directory = private_directory();
    let private = directory.path().canonicalize().unwrap();
    let verified = [due(&board_issue(), &history()).unwrap()];
    std::thread::scope(|threads| {
        let first = threads.spawn(|| claim_at(&private, TAG, &verified));
        let second = threads.spawn(|| claim_at(&private, TAG, &verified));
        let (first, second) = (first.join().unwrap(), second.join().unwrap());
        assert_ne!(first.is_ok(), second.is_ok());
        assert!(
            first
                .err()
                .or(second.err())
                .unwrap()
                .contains("already consumed")
        );
    });
}

#[test]
#[trace("FR-057-AC-28")]
fn a_later_claim_conflict_leaves_earlier_consumption_permanent() {
    let directory = private_directory();
    let private = directory.path().canonicalize().unwrap();
    let second = || due(&board_issue(), &history()).unwrap();
    claim_at(&private, TAG, &[second()]).unwrap();
    let mut first = second();
    first.ticket = "SWM-1602".into();
    first.issue_id = "2ec19803-ab73-4e29-9ea2-9108261015d2".into();
    let first_path = private
        .join(CLAIM_DIRECTORY)
        .join(format!("{}.json", first.issue_id));
    let err = claim_at(&private, TAG, &[first, second()]).unwrap_err();
    assert!(err.contains("already consumed"));
    assert!(first_path.is_file());
}

fn private_directory() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700)).unwrap();
    directory
}
