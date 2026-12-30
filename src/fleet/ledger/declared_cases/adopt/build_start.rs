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
    id: String,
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

    pub(crate) struct BuildStartSources<A, S, R, F> {
        pub(crate) check_authority: A,
        pub(crate) submit: S,
        pub(crate) read_request: R,
        pub(crate) commit_fence: F,
    }

    impl CaseStore {
        #[implements("FR-057-AC-28")]
        pub(crate) fn start_managed_build(
            &mut self,
            policy: &Policy,
            case: &CaseRecord,
            provider: BuildProvider,
            command_sha256: String,
            mut source: BuildStartSources<
                impl FnMut() -> Result<(), String>,
                impl FnOnce() -> Result<String, String>,
                impl FnOnce(&str) -> Result<RequestObservation, String>,
                impl FnOnce(&BuildStartBinding) -> Result<(), String>,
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
                    || provider != binding.attempt.provider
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
                provider,
                command_sha256,
                &mut source.check_authority,
            )?;
            let binding = if sent_already {
                self.read_build_receipt(&attempt)?.ok_or(UNKNOWN)?
            } else {
                (source.check_authority)()?;
                let request_id = (source.submit)()?;
                let binding = BuildStartBinding {
                    attempt,
                    request_id,
                };
                self.record_build_receipt(&binding)?;
                binding
            };
            let request = (source.read_request)(&binding.request_id)?;
            if !binding.matches_request(case, &request) {
                return Err(CONFLICT.into());
            }
            if matches!(request.phase, RequestPhase::Terminal { .. }) {
                return Err(INELIGIBLE.into());
            }
            let next = self.append_case_revision(case, || {
                (source.check_authority)()?;
                (source.commit_fence)(&binding)?;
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
                    at_ms: request.observed_at_ms,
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
            provider: BuildProvider,
            command_sha256: String,
            check_authority: impl FnOnce() -> Result<(), String>,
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
                    || attempt.provider != provider
                    || attempt.command_sha256 != command_sha256
                {
                    return Err(CONFLICT.into());
                }
                return Ok((attempt, true));
            }
            let attempt = Attempt {
                version: 1,
                id: format!("start_build:{}:{}", case.case_id, case.revision),
                case_id: case.case_id.clone(),
                case_revision: case.revision,
                program: case.program.clone(),
                lane: case.lane.clone(),
                ticket: case.ticket.clone(),
                binding: case.binding.clone(),
                scope_revision: case.scope_revision.clone(),
                assignment_epoch_ms: case.assignment_epoch_ms,
                provider,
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
