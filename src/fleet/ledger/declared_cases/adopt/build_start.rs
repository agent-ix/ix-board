// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The protected result of one managed submission against an Assigned revision.

use super::*;
use crate::fleet::contract::ixbuild::RequestObservation;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildProvider {
    pub(crate) host: String,
    pub(crate) store_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    version: u8,
    submission_attempt_id: String,
    case_id: String,
    case_revision: u64,
    program: String,
    lane: String,
    ticket: String,
    binding: Binding,
    scope_revision: String,
    assignment_epoch_ms: i64,
    provider: BuildProvider,
    command_sha256: String,
    reserved_at_ms: i64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildStartBinding {
    attempt: Attempt,
    request_id: String,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildStartCommit {
    pub(crate) binding: BuildStartBinding,
    pub(crate) observation: RequestObservation,
}

impl Attempt {
    fn matches_case(&self, case: &CaseRecord) -> bool {
        self.version == 1
            && self.case_id == case.case_id
            && self.program == case.program
            && self.lane == case.lane
            && self.ticket == case.ticket
            && self.binding == case.binding
            && self.scope_revision == case.scope_revision
            && self.assignment_epoch_ms == case.assignment_epoch_ms
    }
}

impl BuildStartBinding {
    pub(crate) fn matches_request(&self, case: &CaseRecord, source: &RequestObservation) -> bool {
        self.attempt.matches_case(case)
            && self.request_id == source.request_id
            && self.attempt.provider.host == source.host
            && self.attempt.provider.store_id == source.store_id
            && self.attempt.lane == source.owner
            && self.attempt.ticket == source.ticket
            && self.attempt.reserved_at_ms <= source.queued_at_ms
    }

    pub(crate) fn request_id(&self) -> &str {
        &self.request_id
    }

    pub(crate) fn provider(&self) -> &BuildProvider {
        &self.attempt.provider
    }
}

#[cfg(target_os = "linux")]
mod live {
    use super::*;
    use crate::fleet::contract::ixbuild::RequestPhase;

    const UNKNOWN: &str = "build_start_evidence_required";
    const CONFLICT: &str = "build_start_request_conflict";
    const INELIGIBLE: &str = "build_start_request_ineligible";

    pub(crate) struct BuildStartSources<A, G, P, S, R, H, F> {
        pub(crate) check_authority: A,
        pub(crate) check_handoff: G,
        pub(crate) read_provider: P,
        pub(crate) submit: S,
        pub(crate) read_request: R,
        pub(crate) read_commit: H,
        pub(crate) commit_fence: F,
    }

    impl CaseStore {
        #[implements("FR-057-AC-29")]
        pub(crate) fn start_managed_build(
            &mut self,
            policy: &Policy,
            case: &CaseRecord,
            command_sha256: String,
            mut source: BuildStartSources<
                impl FnMut() -> Result<(), String>,
                impl FnMut() -> Result<(), String>,
                impl FnOnce() -> Result<BuildProvider, String>,
                impl FnOnce() -> Result<String, String>,
                impl FnOnce(&str) -> Result<RequestObservation, String>,
                impl FnOnce(&BuildStartBinding) -> Result<Option<BuildStartCommit>, String>,
                impl FnOnce(&BuildStartCommit) -> Result<(), String>,
            >,
        ) -> Result<CaseRecord, String> {
            if !policy.has_managed_build_start() {
                return Err(UNKNOWN.into());
            }
            (source.check_authority)()?;
            if let Some(binding) = &case.build_start {
                if case.state != "Building"
                    || case.transition.operation != "start_build"
                    || binding.attempt.case_revision.checked_add(1) != Some(case.revision)
                    || !binding.attempt.matches_case(case)
                    || command_sha256 != binding.attempt.command_sha256
                {
                    return Err(CONFLICT.into());
                }
                let revision = i64::try_from(case.revision).map_err(|_| CONFLICT)?;
                let tx = self.connection.transaction().map_err(|_| UNKNOWN)?;
                read_current_revision(&tx, case, revision).map_err(|_| CONFLICT)?;
                return Ok(case.clone());
            }
            if case.state != "Assigned" {
                return Err(INELIGIBLE.into());
            }
            let (attempt, sent_already) = self.reserve_build_attempt(
                case,
                source.read_provider,
                command_sha256,
                &mut source.check_authority,
                &mut source.check_handoff,
            )?;
            let binding = if sent_already {
                self.read_build_receipt(&attempt)?.ok_or(UNKNOWN)?
            } else {
                (source.check_authority)()?;
                (source.check_handoff)()?;
                let request_id = (source.submit)()?;
                let binding = BuildStartBinding {
                    attempt,
                    request_id,
                };
                self.record_build_receipt(&binding)?;
                binding
            };
            let published = (source.read_commit)(&binding)?;
            let recovering = published.is_some();
            let commit = match published {
                Some(commit) => commit,
                None => BuildStartCommit {
                    observation: (source.read_request)(&binding.request_id)?,
                    binding: binding.clone(),
                },
            };
            if commit.binding != binding || !binding.matches_request(case, &commit.observation) {
                return Err(CONFLICT.into());
            }
            if matches!(commit.observation.phase, RequestPhase::Terminal { .. }) {
                return Err(INELIGIBLE.into());
            }
            let next = self.append_case_revision(case, || {
                (source.check_authority)()?;
                if !recovering {
                    (source.check_handoff)()?;
                }
                (source.commit_fence)(&commit)?;
                let mut next = case.clone();
                next.state = "Building".into();
                next.transition = CaseTransition {
                    operation: "start_build".into(),
                    from: "Assigned".into(),
                    to: "Building".into(),
                    actor: case.lane.clone(),
                    evidence: case
                        .transition
                        .evidence
                        .iter()
                        .cloned()
                        .chain([format!("ix-build:{}", binding.request_id)])
                        .collect(),
                    at_ms: commit.observation.observed_at_ms,
                };
                next.build_start = Some(binding);
                Ok(next)
            })?;
            let revision = i64::try_from(next.revision).map_err(|_| CONFLICT)?;
            let tx = self.connection.transaction().map_err(|_| UNKNOWN)?;
            read_current_revision(&tx, &next, revision).map_err(|_| CONFLICT)?;
            Ok(next)
        }

        fn reserve_build_attempt(
            &mut self,
            case: &CaseRecord,
            read_provider: impl FnOnce() -> Result<BuildProvider, String>,
            command_sha256: String,
            check_authority: impl FnOnce() -> Result<(), String>,
            check_handoff: impl FnOnce() -> Result<(), String>,
        ) -> Result<(Attempt, bool), String> {
            let tx = self
                .connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(|_| UNKNOWN)?;
            let revision = i64::try_from(case.revision).map_err(|_| CONFLICT)?;
            read_current_revision(&tx, case, revision).map_err(|_| CONFLICT)?;
            check_authority()?;
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS declared_build_start (
                case_id TEXT NOT NULL, revision INTEGER NOT NULL, attempt TEXT NOT NULL,
                receipt TEXT, PRIMARY KEY(case_id,revision))",
            )
            .map_err(|_| UNKNOWN)?;
            let previous = tx
                .query_row(
                    "SELECT attempt FROM declared_build_start WHERE case_id=?1 AND revision=?2",
                    params![case.case_id, revision],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .map_err(|_| UNKNOWN)?;
            if let Some(previous) = previous {
                let attempt: Attempt = serde_json::from_str(&previous).map_err(|_| UNKNOWN)?;
                if !attempt.matches_case(case)
                    || attempt.case_revision != case.revision
                    || attempt.command_sha256 != command_sha256
                {
                    return Err(CONFLICT.into());
                }
                return Ok((attempt, true));
            }
            check_handoff()?;
            let attempt = Attempt {
                version: 1,
                submission_attempt_id: format!("start_build:{}:{}", case.case_id, case.revision),
                case_id: case.case_id.clone(),
                case_revision: case.revision,
                program: case.program.clone(),
                lane: case.lane.clone(),
                ticket: case.ticket.clone(),
                binding: case.binding.clone(),
                scope_revision: case.scope_revision.clone(),
                assignment_epoch_ms: case.assignment_epoch_ms,
                provider: read_provider()?,
                command_sha256,
                reserved_at_ms: crate::work_scope::now_ms(),
            };
            tx.execute(
                "INSERT INTO declared_build_start(case_id,revision,attempt) VALUES(?1,?2,?3)",
                params![
                    case.case_id,
                    revision,
                    serde_json::to_string(&attempt).map_err(|_| UNKNOWN)?
                ],
            )
            .map_err(|_| UNKNOWN)?;
            tx.commit().map_err(|_| UNKNOWN)?;
            Ok((attempt, false))
        }

        fn read_build_receipt(
            &self,
            attempt: &Attempt,
        ) -> Result<Option<BuildStartBinding>, String> {
            let receipt: Option<String> = self
                .connection
                .query_row(
                    "SELECT receipt FROM declared_build_start WHERE case_id=?1 AND revision=?2",
                    params![attempt.case_id, attempt.case_revision],
                    |row| row.get(0),
                )
                .map_err(|_| UNKNOWN)?;
            receipt
                .map(|receipt| {
                    let binding: BuildStartBinding =
                        serde_json::from_str(&receipt).map_err(|_| UNKNOWN)?;
                    if &binding.attempt != attempt {
                        return Err(CONFLICT.into());
                    }
                    Ok(binding)
                })
                .transpose()
        }

        fn record_build_receipt(&mut self, binding: &BuildStartBinding) -> Result<(), String> {
            let attempt = &binding.attempt;
            let written = self
                .connection
                .execute(
                    "UPDATE declared_build_start SET receipt=?1 WHERE case_id=?2 AND revision=?3
                    AND attempt=?4 AND receipt IS NULL",
                    params![
                        serde_json::to_string(binding).map_err(|_| UNKNOWN)?,
                        attempt.case_id,
                        attempt.case_revision,
                        serde_json::to_string(attempt).map_err(|_| UNKNOWN)?
                    ],
                )
                .map_err(|_| UNKNOWN)?;
            if written != 1 {
                return Err(CONFLICT.into());
            }
            Ok(())
        }
    }
}

#[cfg(target_os = "linux")]
pub(crate) use live::BuildStartSources;

#[cfg(all(test, target_os = "linux", feature = "declared-lead-policy"))]
mod tests {
    use std::cell::Cell;

    use super::super::tests::{COORDINATOR, LANE, fixture, protected_directory, read_target};
    use super::*;
    use crate::{
        fleet::contract::ixbuild::RequestPhase,
        lead::declared_policy::{
            self, BuildPhase, EffectResult, Input, RequestBuildIdentity, Resolution,
        },
    };
    use ix_trace_rs::trace;

    const ID: &str = "provider-store:r42";
    const TICKET: &str = "SWM-1389";

    fn provider() -> BuildProvider {
        BuildProvider {
            host: "titan".into(),
            store_id: "provider-store".into(),
        }
    }

    fn row(state: RequestPhase) -> RequestObservation {
        let at = crate::work_scope::now_ms();
        RequestObservation {
            host: "titan".into(),
            store_id: "provider-store".into(),
            owner: LANE.into(),
            ticket: TICKET.into(),
            request_id: ID.into(),
            observed_at_ms: at,
            next_event_sequence: 4,
            queued_at_ms: at,
            admitted_at_ms: None,
            running_at_ms: None,
            phase: state,
        }
    }

    fn assigned(policy: &Policy) -> (tempfile::TempDir, CaseStore, CaseRecord) {
        assigned_subject(policy, LANE, TICKET)
    }

    fn assigned_subject(
        policy: &Policy,
        lane: &str,
        ticket: &str,
    ) -> (tempfile::TempDir, CaseStore, CaseRecord) {
        let (program, mut work, mut assignment) = fixture();
        let mut scope = program.scope().clone();
        scope.lanes[0].address = lane.into();
        scope.scope.as_mut().unwrap().refs[0].id = ticket.into();
        let program = ProgramDefinition::new(program.revision(), scope);
        work.binding.address = lane.into();
        work.scope.as_mut().unwrap().refs[0].id = ticket.into();
        assignment.tickets = [(ticket.into(), assignment.set_at_ms)].into();
        let native = native::fixture(&work, Vec::new());
        let target = read_target(&work, &native, &assignment);
        let directory = protected_directory();
        let mut store = CaseStore::open(&directory.path().join("cases.sqlite3"), true).unwrap();
        let case = store
            .adopt_case(
                policy,
                &program,
                COORDINATOR,
                &Request {
                    lane,
                    ticket,
                    state: "Assigned",
                    evidence: &["relay:exact-assignment".into()],
                },
                &target,
            )
            .unwrap();
        (directory, store, case)
    }

    #[test]
    #[trace("FR-057-AC-29", "FR-058-AC-2")]
    fn assigned_to_building_binds_the_exact_request_and_can_register_its_wait() {
        let policy = declared_policy::embedded().unwrap();
        if !policy.has_managed_build_start() {
            return;
        }
        for phase in [
            RequestPhase::Queued,
            RequestPhase::Admitted,
            RequestPhase::Running,
        ] {
            let (_directory, mut store, case) = assigned(policy);
            let provider_observation = Cell::new(None);
            let building = store
                .start_managed_build(
                    policy,
                    &case,
                    "checkout-and-command".into(),
                    BuildStartSources {
                        check_authority: || Ok(()),
                        check_handoff: || Ok(()),
                        read_provider: || Ok(provider()),
                        submit: || Ok(ID.into()),
                        read_request: |request: &str| {
                            assert_eq!(request, ID);
                            let mut observed = row(phase.clone());
                            if phase != RequestPhase::Queued {
                                observed.admitted_at_ms = Some(observed.queued_at_ms);
                            }
                            if phase == RequestPhase::Running {
                                observed.running_at_ms = Some(observed.queued_at_ms);
                            }
                            provider_observation.set(Some(observed.clone()));
                            Ok(observed)
                        },
                        read_commit: |_: &BuildStartBinding| Ok(None),
                        commit_fence: |commit: &BuildStartCommit| {
                            assert_eq!(commit.binding.request_id(), ID);
                            Ok(())
                        },
                    },
                )
                .unwrap();
            assert_eq!((&*building.state, building.revision), ("Building", 2));
            let binding = building.build_start.as_ref().unwrap();
            let observed = provider_observation.take().unwrap();
            assert!(binding.matches_request(&building, &observed));
            let expected = RequestBuildIdentity {
                case_id: building.case_id.clone(),
                ticket: building.ticket.clone(),
                parent_session: building.binding.session.clone(),
                assignment_generation: building.scope_revision.clone(),
                request_id: binding.request_id().into(),
                job_id: None,
                attempt_id: None,
            };
            let decision = policy
                .evaluate(&Input::RequestBuild {
                    phase: BuildPhase::Register,
                    state: building.state.clone(),
                    expected: expected.clone(),
                    observed: expected,
                    facts: [
                        (
                            "accepted_nonterminal_build_request_verified".to_string(),
                            Some(true),
                        ),
                        ("registration_binding_matches".to_string(), Some(true)),
                    ]
                    .into(),
                })
                .unwrap();
            assert_eq!(decision.resolution, Resolution::Matched);
            assert_eq!(decision.effect.result, EffectResult::RegisterWait);
            let foreign = RequestObservation {
                request_id: "other-request".into(),
                ..observed
            };
            assert!(!binding.matches_request(&building, &foreign));
            let replay = store
                .start_managed_build(
                    policy,
                    &building,
                    "checkout-and-command".into(),
                    BuildStartSources {
                        check_authority: || Ok(()),
                        check_handoff: || panic!("historical replay rechecked handoff"),
                        read_provider: || panic!("historical replay read provider identity"),
                        submit: || panic!("replay submitted again"),
                        read_request: |_: &str| panic!("historical replay sampled provider"),
                        read_commit: |_: &BuildStartBinding| {
                            panic!("projected replay read publication again")
                        },
                        commit_fence: |_: &BuildStartCommit| {
                            panic!("historical replay committed again")
                        },
                    },
                )
                .unwrap();
            assert_eq!(replay, building);
        }
    }

    #[test]
    #[trace("FR-057-AC-29")]
    fn uncertainty_terminal_and_changed_authority_leave_one_assigned_revision() {
        let policy = declared_policy::embedded().unwrap();
        if !policy.has_managed_build_start() {
            return;
        }
        for (sent, failure) in [
            (false, "build_start_evidence_required"),
            (true, "build_start_request_ineligible"),
            (true, "build_start_request_conflict"),
            (true, "build_start_request_ambiguous"),
        ] {
            let (_directory, mut store, case) = assigned(policy);
            let attempts = Cell::new(0);
            for _ in 0..2 {
                let result = store.start_managed_build(
                    policy,
                    &case,
                    "same-checkout".into(),
                    BuildStartSources {
                        check_authority: || Ok(()),
                        check_handoff: || Ok(()),
                        read_provider: || Ok(provider()),
                        submit: || {
                            attempts.set(attempts.get() + 1);
                            sent.then(|| ID.into())
                                .ok_or_else(|| "build_start_evidence_required".into())
                        },
                        read_request: |_: &str| {
                            if failure == "build_start_request_ambiguous" {
                                return Err(failure.into());
                            }
                            let phase = if failure == "build_start_request_ineligible" {
                                RequestPhase::Terminal {
                                    state: "cancelled".into(),
                                    finished_at_ms: crate::work_scope::now_ms(),
                                    event_sequence: Some(3),
                                }
                            } else {
                                RequestPhase::Queued
                            };
                            Ok(row(phase))
                        },
                        read_commit: |_: &BuildStartBinding| Ok(None),
                        commit_fence: |_: &BuildStartCommit| {
                            Err("build_start_request_conflict".into())
                        },
                    },
                );
                assert_eq!(result.unwrap_err(), failure);
            }
            assert_eq!(attempts.get(), 1);
            let tx = store.connection.transaction().unwrap();
            read_current_revision(&tx, &case, 1).unwrap();
        }
    }

    #[test]
    #[trace("FR-057-AC-29")]
    fn lost_local_projection_recovers_the_published_observation_after_terminal() {
        let policy = declared_policy::embedded().unwrap();
        if !policy.has_managed_build_start() {
            return;
        }
        let (_directory, mut store, case) = assigned(policy);
        let publication = std::cell::RefCell::new(None);
        let first = store.start_managed_build(
            policy,
            &case,
            "checkout".into(),
            BuildStartSources {
                check_authority: || Ok(()),
                check_handoff: || Ok(()),
                read_provider: || Ok(provider()),
                submit: || Ok(ID.into()),
                read_request: |_: &str| Ok(row(RequestPhase::Queued)),
                read_commit: |_: &BuildStartBinding| Ok(None),
                commit_fence: |commit: &BuildStartCommit| {
                    publication.replace(Some(commit.clone()));
                    Err("publication reply lost".into())
                },
            },
        );
        assert_eq!(first.unwrap_err(), "publication reply lost");
        {
            let tx = store.connection.transaction().unwrap();
            read_current_revision(&tx, &case, 1).unwrap();
        }
        let observation = row(RequestPhase::Terminal {
            state: "succeeded".into(),
            finished_at_ms: crate::work_scope::now_ms(),
            event_sequence: Some(3),
        });
        let read_live = Cell::new(0);
        let scope_matches = Cell::new(false);
        let replay = |store: &mut CaseStore| {
            store.start_managed_build(
                policy,
                &case,
                "checkout".into(),
                BuildStartSources {
                    check_authority: || {
                        scope_matches
                            .get()
                            .then_some(())
                            .ok_or("build_start_request_conflict".into())
                    },
                    check_handoff: || panic!("already published move checked expired handoff"),
                    read_provider: || panic!("already published move looked up provider identity"),
                    submit: || panic!("already published move was submitted twice"),
                    read_request: |_: &str| {
                        read_live.set(read_live.get() + 1);
                        Ok(observation.clone())
                    },
                    read_commit: |_: &BuildStartBinding| Ok(publication.borrow().clone()),
                    commit_fence: |commit: &BuildStartCommit| {
                        assert_eq!(publication.borrow().as_ref(), Some(commit));
                        Ok(())
                    },
                },
            )
        };
        assert_eq!(
            replay(&mut store).unwrap_err(),
            "build_start_request_conflict"
        );
        scope_matches.set(true);
        let built = replay(&mut store).unwrap();
        assert_eq!((built.revision, &*built.state), (2, "Building"));
        assert_eq!(built.build_start.as_ref().unwrap().request_id(), ID);
        assert_eq!(
            built.transition.at_ms,
            publication
                .borrow()
                .as_ref()
                .unwrap()
                .observation
                .observed_at_ms
        );
        assert_eq!(read_live.get(), 0);
    }

    #[test]
    #[ignore = "runs a real build request in an explicitly private ix-build provider"]
    #[trace("FR-057-AC-29", "FR-058-AC-2")]
    fn normal_adapter_joins_a_real_private_provider_accepted_request() {
        let policy = declared_policy::embedded().unwrap();
        assert!(policy.has_managed_build_start());
        let executable = PathBuf::from(std::env::var_os("IX_BOARD_PRIVATE_BUILD_TOOL").unwrap());
        let worktree = PathBuf::from(std::env::var_os("IX_BOARD_PRIVATE_BUILD_WORKTREE").unwrap())
            .canonicalize()
            .unwrap();
        assert!(worktree.starts_with("/mnt/build/aidlc-swm-1389"));
        let lane = format!("titan:aidlc-build-control:run-{}", std::process::id());
        let ticket = "SWM-1510";
        let (_directory, mut store, case) = assigned_subject(policy, &lane, ticket);
        let (provider, submit, request) =
            crate::lead::private_test_provider(&executable, &worktree, &lane, ticket).unwrap();
        let observed = Cell::new(None);
        let built = store
            .start_managed_build(
                policy,
                &case,
                "private-real-provider".into(),
                BuildStartSources {
                    check_authority: || Ok(()),
                    check_handoff: || Ok(()),
                    read_provider: || Ok(provider),
                    submit,
                    read_request: |id: &str| {
                        let source = request(id)?;
                        observed.set(Some(source.clone()));
                        Ok(source)
                    },
                    read_commit: |_: &BuildStartBinding| Ok(None),
                    commit_fence: |_: &BuildStartCommit| Ok(()),
                },
            )
            .unwrap();
        let binding = built.build_start.as_ref().unwrap();
        let source = observed.take().unwrap();
        let current = request(binding.request_id()).unwrap();
        assert_eq!((built.revision, built.state.as_str()), (2, "Building"));
        assert_eq!(source.request_id, binding.request_id());
        assert!(binding.matches_request(&built, &source));
        let live = !matches!(current.phase, RequestPhase::Terminal { .. });
        let bound = binding.matches_request(&built, &current);
        assert!(live && bound && current.observed_at_ms >= source.observed_at_ms);
        let expected = RequestBuildIdentity {
            case_id: built.case_id.clone(),
            ticket: built.ticket.clone(),
            parent_session: built.binding.session.clone(),
            assignment_generation: built.scope_revision.clone(),
            request_id: binding.request_id().into(),
            job_id: None,
            attempt_id: None,
        };
        let wait = policy
            .evaluate(&Input::RequestBuild {
                phase: BuildPhase::Register,
                state: built.state.clone(),
                expected: expected.clone(),
                observed: expected,
                facts: [
                    (
                        "accepted_nonterminal_build_request_verified".to_owned(),
                        Some(live),
                    ),
                    ("registration_binding_matches".to_owned(), Some(bound)),
                ]
                .into(),
            })
            .unwrap();
        assert_eq!(wait.rule_id.as_deref(), Some("BuildWaitRegister"));
        assert_eq!(wait.effect.result, EffectResult::RegisterWait);
        eprintln!(
            "{}",
            serde_json::json!({"previous_case_revision":1,"case_revision":2,
            "request_id":binding.request_id(),"provider":binding.provider(),"phase":current.phase,
            "wait_rule":wait.rule_id,"wait_result":wait.effect.result})
        );
        let output = std::process::Command::new(executable)
            .args(["cancel", binding.request_id()])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "retire exact disposable build: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    #[ignore = "payload executed by the explicitly private provider fixture"]
    fn private_provider_workload() {
        std::thread::sleep(std::time::Duration::from_secs(15));
    }
}
