// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exact provider corroboration of a merge already recorded by a protected case.

use std::{process::Command, time::Duration};

use crate::factory::model::Timestamp;

use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VerifiedMerge {
    case_id: String,
    ticket: String,
    program: String,
    lane: String,
    native_binding: Binding,
    assignment_epoch_ms: i64,
    subject: MergeSubject,
    merged_at_ms: i64,
}

impl VerifiedMerge {
    pub(super) fn completed_at_ms(&self) -> i64 {
        self.merged_at_ms
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct MergeSubject {
    repository: String,
    number: u64,
    commit: String,
}

impl MergeSubject {
    fn recorded(case: &CaseRecord) -> Result<Option<Self>, &'static str> {
        let mut references = case
            .transition
            .evidence
            .iter()
            .filter_map(|reference| reference.strip_prefix("github:"));
        let Some(reference) = references.next() else {
            return Ok(None);
        };
        if references.next().is_some() {
            return Err("the case has multiple GitHub merge references");
        }
        let (pull, commit) = reference
            .split_once('@')
            .ok_or("the case GitHub merge reference has no exact commit")?;
        let (repository, number) = pull
            .split_once('#')
            .ok_or("the case GitHub merge reference has no exact pull request")?;
        let number = number
            .parse::<u64>()
            .ok()
            .filter(|parsed| *parsed > 0 && parsed.to_string() == number)
            .ok_or("the case GitHub merge reference has an invalid pull request number")?;
        let (owner, name) = repository
            .split_once('/')
            .ok_or("the case GitHub merge reference has no exact repository")?;
        if !valid_repo_part(owner) || !valid_repo_part(name) || !valid_commit(commit) {
            return Err("the case GitHub merge reference has an invalid repository or commit");
        }
        Ok(Some(Self {
            repository: repository.to_ascii_lowercase(),
            number,
            commit: commit.to_ascii_lowercase(),
        }))
    }

    fn provider_path(&self) -> String {
        format!("repos/{}/pulls/{}", self.repository, self.number)
    }
}

fn valid_repo_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

fn valid_commit(commit: &str) -> bool {
    commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProviderMerge {
    repository: String,
    number: u64,
    merged: bool,
    merged_at: Timestamp,
    merge_commit_sha: String,
}

fn read_provider(subject: &MergeSubject) -> Result<String, String> {
    crate::agents::run_with_output_limit(
        Command::new("gh").args([
            "api",
            "--hostname",
            "github.com",
            &subject.provider_path(),
            "--jq",
            "{repository:.base.repo.full_name,number,merged,merged_at,merge_commit_sha}",
        ]),
        None,
        Duration::from_secs(5),
        4096,
    )
    .map_err(|_| "the registered GitHub pull request merge could not be read".into())
}

fn verify(
    program: &ProgramDefinition,
    case: &CaseRecord,
    now_ms: i64,
    read: impl FnOnce(&MergeSubject) -> Result<String, String>,
) -> Result<Option<VerifiedMerge>, String> {
    if program.name() != case.program || case.state != "Merged" {
        return Ok(None);
    }
    let Some(subject) = MergeSubject::recorded(case)? else {
        return Ok(None);
    };
    if program
        .repositories()
        .iter()
        .filter(|repository| repository.eq_ignore_ascii_case(&subject.repository))
        .count()
        != 1
    {
        return Err("the recorded merge is outside the exact registered repository source".into());
    }
    let response: ProviderMerge = serde_json::from_str(&read(&subject)?)
        .map_err(|_| "the GitHub provider returned no verified merge receipt")?;
    if !response.merged
        || response.number != subject.number
        || !response
            .repository
            .eq_ignore_ascii_case(&subject.repository)
        || !response
            .merge_commit_sha
            .eq_ignore_ascii_case(&subject.commit)
        || !(1..=now_ms).contains(&response.merged_at.millis())
    {
        return Err("the GitHub provider merge conflicts with the exact case reference".into());
    }
    Ok(Some(VerifiedMerge {
        case_id: case.case_id.clone(),
        ticket: case.ticket.clone(),
        program: case.program.clone(),
        lane: case.lane.clone(),
        native_binding: case.binding.clone(),
        assignment_epoch_ms: case.assignment_epoch_ms,
        subject,
        merged_at_ms: response.merged_at.millis(),
    }))
}

pub(crate) fn verified_merge_for_case(case: &CaseRecord) -> Option<&VerifiedMerge> {
    let proof = case.verified_merge.as_ref()?;
    let subject = MergeSubject::recorded(case).ok()??;
    (proof.case_id == case.case_id
        && proof.ticket == case.ticket
        && proof.program == case.program
        && proof.lane == case.lane
        && proof.native_binding == case.binding
        && proof.assignment_epoch_ms == case.assignment_epoch_ms
        && proof.subject == subject
        && (1..=case.transition.at_ms).contains(&proof.merged_at_ms))
    .then_some(proof)
}

impl CaseStore {
    /// Recover proof from the exact current case without replacing its assignment or adoption.
    #[ix_trace_rs::implements("FR-057-AC-27")]
    pub(crate) fn corroborate_recorded_merge(
        &mut self,
        program: &ProgramDefinition,
        case: &CaseRecord,
        now_ms: i64,
        check_authority: impl FnOnce() -> Result<(), String>,
    ) -> Result<Option<CaseRecord>, String> {
        self.corroborate_merge_with(program, case, now_ms, read_provider, check_authority)
    }

    fn corroborate_merge_with(
        &mut self,
        program: &ProgramDefinition,
        case: &CaseRecord,
        now_ms: i64,
        read: impl FnOnce(&MergeSubject) -> Result<String, String>,
        check_authority: impl FnOnce() -> Result<(), String>,
    ) -> Result<Option<CaseRecord>, String> {
        if case.verified_merge.is_some() {
            return Ok(None);
        }
        let Some(proof) = verify(program, case, now_ms, read)? else {
            return Ok(None);
        };
        if now_ms < case.transition.at_ms {
            return Err("case merge proof observation predates its source revision".into());
        }
        let mut next = case.clone();
        next.verified_merge = Some(proof);
        next.transition = CaseTransition {
            operation: "verify_merge".into(),
            from: case.state.clone(),
            to: case.state.clone(),
            actor: "github.com".into(),
            evidence: case.transition.evidence.clone(),
            at_ms: now_ms,
        };
        self.append_case_revision(case, || {
            check_authority()?;
            Ok(next)
        })
        .map(Some)
    }
}

#[cfg(all(test, feature = "declared-lead-policy", target_os = "linux"))]
mod tests {
    use std::cell::Cell;

    use ix_trace_rs::trace;
    use serde_json::json;

    use crate::{
        lead::{
            declared_lane::{
                HaltEvidence, LaneEvidence, due_stop_tickets, evaluate, evaluate_case,
            },
            declared_policy::{EffectResult, Resolution, embedded},
        },
        program_review::RepositoryRef,
        tracker::{GraphQl, LinearTracker},
    };

    use super::super::tests::{COORDINATOR, LANE, NOW, fixture, protected_directory, read_target};
    use super::*;

    const MERGE_COMMIT: &str = "489aab3934df97088a55bea2eee58f288b7ddf6a";
    const MERGE_REPO: &str = "agent-ix/qualification";
    const FIRST: &str = "SWM-1389";
    const NEXT: &str = "SWM-1390";
    const ISSUE: &str = "10000000-0000-4000-8000-000000000008";

    #[derive(Default)]
    struct FixtureTracker {
        closed: Cell<bool>,
        updates: Cell<usize>,
    }

    impl GraphQl for &FixtureTracker {
        fn call(
            &self,
            query: &str,
            variables: serde_json::Value,
        ) -> Result<serde_json::Value, String> {
            if query.contains("mutation CompleteIssue") {
                assert_eq!(variables, json!({"id":ISSUE,"stateId":"done"}));
                self.updates.set(self.updates.get() + 1);
                self.closed.set(true);
                return Ok(json!({"issueUpdate":{"success":true,
                    "issue":{"id":ISSUE,"identifier":FIRST,"completedAt":"1970-01-01T00:00:10.045Z"}}}));
            }
            assert!(query.contains("query CompleteStates"));
            assert!(variables["id"] == FIRST || variables["id"] == ISSUE);
            Ok(json!({"issue":{
                "id":ISSUE,"identifier": FIRST,
                "completedAt":self.closed.get().then_some("1970-01-01T00:00:10.045Z"),
                "state":{"type":if self.closed.get() {"completed"} else {"started"}},
                "team":{"states":{"nodes":[{"id":"done","name":"Done","type":"completed","position":1.0}]}}
            }}))
        }
    }

    fn merged_response() -> String {
        json!({
            "repository": MERGE_REPO,
            "number": 8,
            "merged": true,
            "merged_at": "1970-01-01T00:00:10Z",
            "merge_commit_sha": MERGE_COMMIT
        })
        .to_string()
    }

    fn two_ticket_scope() -> (ProgramDefinition, Snapshot, AssignmentRevision) {
        let (program, mut work, mut assignment) = fixture();
        let mut document = program.scope().clone();
        document.repos.push(RepositoryRef {
            name: MERGE_REPO.into(),
            purpose: "exact test repository".into(),
        });
        let scope = work.scope.as_mut().unwrap();
        let mut second = scope.refs[0].clone();
        second.id = NEXT.into();
        scope.refs.push(second);
        let declared_scope = document.scope.as_mut().unwrap();
        let mut second = declared_scope.refs[0].clone();
        second.id = NEXT.into();
        declared_scope.refs.push(second);
        assignment.tickets.insert(NEXT.into(), 42);
        (ProgramDefinition::new(4, document), work, assignment)
    }

    #[test]
    #[trace("FR-057-AC-27")]
    fn recorded_merge_recovers_exact_close_and_verified_tracker_settlement_releases_next_duty() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = two_ticket_scope();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        let directory = protected_directory();
        let path = directory.path().join("cases.sqlite3");
        let mut store = CaseStore::open(&path, true).unwrap();
        let provider = FixtureTracker::default();
        let tracker = LinearTracker(&provider);
        let read_tracker = || tracker.exact_completion(FIRST);
        let now_ms = || {
            if provider.closed.get() {
                NOW + 4
            } else {
                NOW + 2
            }
        };
        let never_send = |_: &str, _| panic!("an unauthorized tracker update was attempted");
        let evidence = vec![
            format!("linear:{FIRST}"),
            format!("github:{MERGE_REPO}#8@{MERGE_COMMIT}"),
        ];
        let original_request = Request {
            lane: LANE,
            ticket: FIRST,
            state: "Merged",
            evidence: &evidence,
        };
        let adopted = store
            .adopt_case(policy, &program, COORDINATOR, &original_request, &target)
            .unwrap();
        store
            .adopt_case(
                policy,
                &program,
                COORDINATOR,
                &Request {
                    lane: LANE,
                    ticket: NEXT,
                    state: "Assigned",
                    evidence: &[format!("linear:{NEXT}")],
                },
                &target,
            )
            .unwrap();
        let decision = evaluate_case(policy, &adopted, None).unwrap();
        assert_eq!(decision.resolution, Resolution::OnUnknown);
        assert_eq!(
            decision.missing_fact.as_deref(),
            Some("recorded_case_triggers")
        );
        assert!(
            store
                .close_exact_case(
                    policy,
                    &adopted,
                    LANE,
                    None,
                    CloseSources {
                        check_authority: || Ok(()),
                        read_tracker,
                        complete_tracker: never_send,
                        now_ms
                    },
                )
                .is_err()
        );
        assert!(
            store
                .corroborate_merge_with(
                    &program,
                    &adopted,
                    NOW + 1,
                    |_| Ok(merged_response()),
                    || Err("fixture assignment changed".into()),
                )
                .is_err()
        );
        let corroborated = store
            .corroborate_merge_with(
                &program,
                &adopted,
                NOW + 1,
                |subject| {
                    assert_eq!(
                        subject.provider_path(),
                        "repos/agent-ix/qualification/pulls/8"
                    );
                    Ok(merged_response())
                },
                || Ok(()),
            )
            .unwrap()
            .unwrap();
        assert_eq!(corroborated.revision, 2);
        assert_eq!(corroborated.case_id, adopted.case_id);
        assert_eq!(
            corroborated.assignment_epoch_ms,
            adopted.assignment_epoch_ms
        );
        assert_eq!(corroborated.state, "Merged");
        let decision = evaluate_case(policy, &corroborated, None).unwrap();
        assert_eq!(decision.rule_id.as_deref(), Some("CL-STOP-07"));
        assert_eq!(decision.resolution, Resolution::Matched);
        assert_eq!(decision.effect.operation.as_deref(), Some("close"));
        let cases = store
            .project(
                policy,
                program.name(),
                LANE,
                &work,
                &sample,
                &assignment,
                NOW + 1,
            )
            .unwrap();
        let scope = [FIRST.into(), NEXT.into()];
        let children = crate::lead::declared_child::Projection::default();
        let evaluation = evaluate(
            policy,
            LaneEvidence {
                scope: &scope,
                projection: Some(&cases),
                children: Some(&children),
                authority_gap: None,
                halt_source_verified: true,
                wait: None,
            },
            |_, _| HaltEvidence::Missing,
        )
        .unwrap();
        let command =
            crate::lead::declared_close_command(policy, program.name(), LANE, &evaluation, &cases)
                .unwrap();
        assert_eq!(command["ticket"], FIRST);
        assert_eq!(command["case_id"], corroborated.case_id);
        assert_eq!(command["argv"][2], "case-close");
        assert!(
            store
                .corroborate_merge_with(
                    &program,
                    &adopted,
                    NOW + 2,
                    |_| Ok(merged_response()),
                    || panic!()
                )
                .is_err()
        );
        assert!(
            store
                .close_exact_case(
                    policy,
                    &corroborated,
                    LANE,
                    None,
                    CloseSources {
                        check_authority: || Err("fixture resume is pending".into()),
                        read_tracker,
                        complete_tracker: never_send,
                        now_ms,
                    }
                )
                .is_err()
        );
        provider.closed.set(true);
        assert!(
            store
                .close_exact_case(
                    policy,
                    &corroborated,
                    LANE,
                    None,
                    CloseSources {
                        check_authority: || Ok(()),
                        read_tracker,
                        complete_tracker: never_send,
                        now_ms,
                    }
                )
                .is_err()
        );
        provider.closed.set(false);
        let attempt = store.close_exact_case(
            policy,
            &corroborated,
            LANE,
            None,
            CloseSources {
                check_authority: || {
                    if provider.closed.get() {
                        return Err("fixture assignment changed after tracker action".into());
                    }
                    Ok(())
                },
                read_tracker,
                complete_tracker: |issue: &str, _: i64| {
                    let readback = CaseStore::open(&path, false).unwrap();
                    let intent_count: i64 = readback
                        .connection
                        .query_row("SELECT COUNT(*) FROM declared_close_attempt", [], |row| {
                            row.get(0)
                        })
                        .unwrap();
                    assert_eq!(intent_count, 1);
                    tracker.complete_exact_with_date(issue, FIRST)
                },
                now_ms,
            },
        );
        assert_eq!(
            attempt.unwrap_err(),
            "fixture assignment changed after tracker action"
        );
        assert_eq!(provider.updates.get(), 1);
        drop(store);
        let mut store = CaseStore::open(&path, true).unwrap();
        let closed = store
            .close_exact_case(
                policy,
                &corroborated,
                LANE,
                None,
                CloseSources {
                    check_authority: || Ok(()),
                    read_tracker,
                    complete_tracker: never_send,
                    now_ms,
                },
            )
            .unwrap();
        assert_eq!(closed.revision, 3);
        assert_eq!(closed.state, "Closed");
        assert!(verified_close_for_case(&closed));
        assert_eq!(closed.facts["close_evidence_verified"], Some(true));
        assert_eq!(closed.facts["registered_resume_settled"], Some(true));
        assert_eq!(
            store
                .close_exact_case(
                    policy,
                    &closed,
                    LANE,
                    None,
                    CloseSources {
                        check_authority: || Ok(()),
                        read_tracker,
                        complete_tracker: never_send,
                        now_ms
                    },
                )
                .unwrap(),
            closed
        );
        assert_eq!(
            store
                .adopt_case(policy, &program, COORDINATOR, &original_request, &target)
                .unwrap(),
            adopted
        );
        let view = store
            .project(
                policy,
                program.name(),
                LANE,
                &work,
                &sample,
                &assignment,
                NOW + 4,
            )
            .unwrap();
        assert!(view.missing_tickets.is_empty());
        assert_eq!(view.cases[0], closed);
        let settled = evaluate_case(policy, &closed, None).unwrap();
        assert_eq!(settled.resolution, Resolution::Matched);
        assert_eq!(settled.effect.result, EffectResult::Settled);
        assert_eq!(
            due_stop_tickets(policy, &view, true, |_| false).unwrap(),
            [NEXT]
        );
        let issue = |id: &str, ticket: &str, state: &str, kind: &str, completed_at| {
            serde_json::from_value(json!({
                "id":id,"identifier":ticket,"title":ticket,"state":state,"state_name":state,
                "state_type":kind,"team_key":"SWM","priority":1.0,"sort_order":0.0,
                "blocked_by":[],"attachments_complete":true,"attachment_urls":[],
                "completed_at":completed_at,"project_id":"p"
            }))
            .unwrap()
        };
        let tracker =
            crate::WorkspaceSnapshot {
                projects: vec![serde_json::from_value(json!({
                "id":"p","name":"Qualification","description":"","status":"Started",
                "priority":0,"sort_order":0.0,"team_keys":[],"milestones":[],"initiatives":[]
            })).unwrap()],
                issues: vec![
                    issue(
                        ISSUE,
                        FIRST,
                        "Done",
                        "completed",
                        Some("1970-01-01T00:00:10.045Z"),
                    ),
                    issue(
                        "10000000-0000-4000-8000-000000000009",
                        NEXT,
                        "Specced",
                        "unstarted",
                        None,
                    ),
                ],
                fetched_at: (NOW + 4) / 1000,
            };
        let report = crate::lead::evaluate_with_workers(
            LANE,
            program.scope(),
            &work,
            &tracker,
            NOW + 4,
            Some(&sample),
        )
        .unwrap();
        let report = serde_json::to_value(report).unwrap();
        assert_eq!(report["next"], NEXT);
        assert!(
            report["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|candidate| { candidate["ticket"] == NEXT && candidate["action"] == "START" })
        );
    }

    #[test]
    #[trace("FR-057-AC-27")]
    fn provider_and_case_identity_conflicts_cannot_supply_close_trigger() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = two_ticket_scope();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        let case = adoption_record(
            policy,
            &program,
            COORDINATOR,
            &Request {
                lane: LANE,
                ticket: FIRST,
                state: "Merged",
                evidence: &[format!("github:{MERGE_REPO}#8@{MERGE_COMMIT}")],
            },
            &target,
        )
        .unwrap();
        for (field, bad) in [
            ("number", json!(9)),
            ("repository", json!("agent-ix/wrong")),
            ("merged", json!(false)),
            ("merged_at", json!("1970-01-01T00:00:11Z")),
            ("merge_commit_sha", json!("a".repeat(40))),
        ] {
            let mut response: serde_json::Value = serde_json::from_str(&merged_response()).unwrap();
            response[field] = bad;
            assert!(verify(&program, &case, NOW, |_| Ok(response.to_string())).is_err());
        }
        let mut false_source = case.clone();
        false_source.transition.evidence[0] = format!("github:agent-ix/wrong#8@{MERGE_COMMIT}");
        assert!(verify(&program, &false_source, NOW, |_| panic!()).is_err());
        false_source
            .transition
            .evidence
            .push(case.transition.evidence[0].clone());
        assert!(verify(&program, &false_source, NOW, |_| panic!()).is_err());
        let mut replaced = case.clone();
        replaced.verified_merge = verify(&program, &case, NOW, |_| Ok(merged_response())).unwrap();
        replaced.assignment_epoch_ms += 1;
        assert!(verified_merge_for_case(&replaced).is_none());
        let decision = evaluate_case(policy, &replaced, None).unwrap();
        assert_eq!(decision.resolution, Resolution::OnUnknown);
    }

    #[test]
    #[trace("FR-057-AC-27")]
    fn tracker_done_without_a_mutation_acknowledgment_holds_an_authorized_case() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = two_ticket_scope();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        for send in [false, true] {
            let directory = protected_directory();
            let path = directory.path().join("cases.sqlite3");
            let mut store = CaseStore::open(&path, true).unwrap();
            let request = Request {
                lane: LANE,
                ticket: FIRST,
                state: "Merged",
                evidence: &[format!("github:{MERGE_REPO}#8@{MERGE_COMMIT}")],
            };
            let original = store
                .adopt_case(policy, &program, COORDINATOR, &request, &target)
                .unwrap();
            let merged = store
                .corroborate_merge_with(
                    &program,
                    &original,
                    NOW + 1,
                    |_| Ok(merged_response()),
                    || Ok(()),
                )
                .unwrap()
                .unwrap();
            let provider = FixtureTracker::default();
            let tracker = LinearTracker(&provider);
            let checks = Cell::new(0);
            let result = store.close_exact_case(
                policy,
                &merged,
                LANE,
                None,
                CloseSources {
                    check_authority: || {
                        let checked = checks.get() + 1;
                        checks.set(checked);
                        if !send && checked == 3 {
                            return Err("scope changed before the native close could send".into());
                        }
                        Ok(())
                    },
                    read_tracker: || tracker.exact_completion(FIRST),
                    complete_tracker: |issue: &str, _: i64| {
                        assert!(send);
                        tracker.complete_exact_with_date(issue, FIRST)?;
                        Err("fixture lost the tracker response".into())
                    },
                    now_ms: || NOW + 2,
                },
            );
            assert_eq!(
                result.unwrap_err(),
                if send {
                    "fixture lost the tracker response"
                } else {
                    "scope changed before the native close could send"
                },
            );
            assert_eq!(provider.updates.get(), if send { 1 } else { 0 });
            // A separate actor can produce the same issue state and timestamp.
            provider.closed.set(true);
            drop(store);
            let mut store = CaseStore::open(&path, true).unwrap();
            let retried = store.close_exact_case(
                policy,
                &merged,
                LANE,
                None,
                CloseSources {
                    check_authority: || Ok(()),
                    read_tracker: || tracker.exact_completion(FIRST),
                    complete_tracker: |_: &str, _| panic!("an unresolved close must never resend"),
                    now_ms: || NOW + 4,
                },
            );
            assert_eq!(
                retried.unwrap_err(),
                "the exact tracker close attempt has no provider acknowledgment"
            );
            let view = store
                .project(
                    policy,
                    program.name(),
                    LANE,
                    &work,
                    &sample,
                    &assignment,
                    NOW + 4,
                )
                .unwrap();
            assert_eq!(view.cases, [merged]);
        }
    }

    #[test]
    #[trace("FR-057-AC-27")]
    fn planned_close_requires_reconciliation_of_the_named_governed_operation() {
        use crate::{
            factory::{
                event::{ActivityRecorded, Event, Moved, NewEvent, Origin, Payload},
                model::{ItemId, Subject, Ticket},
            },
            plan::{
                controller::{CLOSE_AUTHORIZED, CLOSE_RECONCILED},
                handoff::{Operation, OperationSubject},
            },
        };

        let policy = embedded().unwrap();
        let (program, work, assignment) = two_ticket_scope();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        let mut case = adoption_record(
            policy,
            &program,
            COORDINATOR,
            &Request {
                lane: LANE,
                ticket: FIRST,
                state: "Merged",
                evidence: &[format!("github:{MERGE_REPO}#8@{MERGE_COMMIT}")],
            },
            &target,
        )
        .unwrap();
        case.verified_merge = verify(&program, &case, NOW, |_| Ok(merged_response())).unwrap();
        let change = serde_json::from_value(json!({
            "ticket":FIRST,"repository":MERGE_REPO,
            "status":{"lifecycle":"declared","state":"Closed","since_ms":NOW+2,"ended":true},
        }))
        .unwrap();
        let expected = Operation {
            change: FIRST.into(),
            subject: OperationSubject::Change,
            from: "Merged".into(),
            operation: "finish".into(),
            to: "Closed".into(),
        };
        let event = |id, at, payload| {
            let time = Timestamp::from_millis(at).unwrap();
            Event {
                fact: NewEvent::exact(
                    id,
                    time,
                    Subject::Change(Ticket::new(FIRST).unwrap()),
                    payload,
                )
                .unwrap(),
                observed_time: time,
            }
        };
        let activity = |name: &str, revision, at, other| {
            Payload::PlanActivityRecorded(ActivityRecorded {
                revision,
                activity: crate::plan::document::Event {
                    source: Some(name.into()),
                    item: FIRST.into(),
                    at_ms: at,
                    other,
                    ..Default::default()
                },
            })
        };
        let authorize = event(
            "authorization",
            NOW + 1,
            activity(CLOSE_AUTHORIZED, 4, NOW + 1, Some("finish".into())),
        );
        let reconcile = event(
            "reconciliation",
            NOW + 2,
            activity(CLOSE_RECONCILED, 5, NOW + 2, None),
        );
        let moved = |operation: &str| {
            event(
                "move",
                NOW + 2,
                Payload::PlanMoved(Moved {
                    revision: 5,
                    item: ItemId::new(FIRST).unwrap(),
                    operation: operation.into(),
                    from: "Merged".into(),
                    to: "Closed".into(),
                    guard_not_checked: None,
                    r#final: true,
                    origin: Origin::Command,
                    source: None,
                }),
            )
        };
        assert!(
            planned_close(
                &case,
                &change,
                &expected,
                &[authorize.clone(), reconcile.clone()]
            )
            .is_err()
        );
        assert!(
            planned_close(
                &case,
                &change,
                &expected,
                &[authorize.clone(), reconcile.clone(), moved("close")],
            )
            .is_err()
        );
        let early = event(
            "earlier-authorization",
            NOW - 100,
            activity(CLOSE_AUTHORIZED, 4, NOW - 100, Some("finish".into())),
        );
        assert!(
            planned_close(
                &case,
                &change,
                &expected,
                &[early, reconcile.clone(), moved("finish")],
            )
            .is_err()
        );
        assert!(
            planned_close(
                &case,
                &change,
                &expected,
                &[authorize, reconcile, moved("finish")]
            )
            .is_ok()
        );
    }
}
