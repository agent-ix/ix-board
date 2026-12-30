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
    use ix_trace_rs::trace;
    use serde_json::json;

    use crate::{
        lead::{
            declared_lane::{due_stop_tickets, evaluate_case},
            declared_policy::{EffectResult, Resolution, embedded},
        },
        program_review::RepositoryRef,
    };

    use super::super::tests::{COORDINATOR, LANE, NOW, fixture, protected_directory, read_target};
    use super::*;

    const MERGE_COMMIT: &str = "489aab3934df97088a55bea2eee58f288b7ddf6a";
    const MERGE_REPO: &str = "agent-ix/qualification";
    const FIRST: &str = "SWM-1389";
    const NEXT: &str = "SWM-1390";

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
        let mut store = CaseStore::open(&directory.path().join("cases.sqlite3"), true).unwrap();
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
                .close_exact_case(policy, &adopted, LANE, || Ok(()), || panic!())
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
                    || Ok(()),
                    || { Err("fixture has no verified tracker closure".into()) }
                )
                .is_err()
        );
        assert!(
            store
                .close_exact_case(
                    policy,
                    &corroborated,
                    LANE,
                    || Err("fixture resume is pending".into()),
                    || panic!(),
                )
                .is_err()
        );
        let closed = store
            .close_exact_case(policy, &corroborated, LANE, || Ok(()), || Ok(NOW + 2))
            .unwrap();
        assert_eq!(closed.revision, 3);
        assert_eq!(closed.state, "Closed");
        assert_eq!(closed.facts["close_evidence_verified"], Some(true));
        assert_eq!(closed.facts["registered_resume_settled"], Some(true));
        assert_eq!(
            store
                .close_exact_case(policy, &closed, LANE, || Ok(()), || panic!())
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
                NOW + 2,
            )
            .unwrap();
        assert!(view.missing_tickets.is_empty());
        assert_eq!(view.cases[0], closed);
        let settled = evaluate_case(policy, &closed, None).unwrap();
        assert_eq!(settled.resolution, Resolution::Matched);
        assert_eq!(settled.effect.result, EffectResult::Settled);
        assert_eq!(due_stop_tickets(policy, &view).unwrap(), [NEXT]);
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
}
