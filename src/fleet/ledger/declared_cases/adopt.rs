// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Coordinator adoption of a case already in an exact native assignment.

mod build_start;
mod merge;
pub(crate) use build_start::BuildStartBinding;
#[cfg(target_os = "linux")]
pub(crate) use build_start::{BuildProvider, BuildStartCommit, BuildStartSources};
pub(crate) use merge::{VerifiedMerge, verified_merge_for_case};

mod close;
#[cfg(target_os = "linux")]
pub(crate) use close::{CloseSources, PlanClose, planned_close};
pub(crate) use close::{VerifiedClose, verified_close_for_case};

use super::*;
use crate::program_registry::ProgramDefinition;
use ix_trace_rs::implements;

pub(crate) struct Request<'a> {
    pub(crate) lane: &'a str,
    pub(crate) ticket: &'a str,
    pub(crate) state: &'a str,
    pub(crate) evidence: &'a [String],
}

pub(crate) struct VerifiedTarget<'a> {
    pub(crate) work: &'a Snapshot,
    pub(crate) native: &'a native::Evidence,
    pub(crate) assignment: &'a AssignmentRevision,
    pub(crate) now_ms: i64,
}

impl CaseStore {
    /// Create a case and its first history entry together. A retry may read back
    /// the exact prior adoption. It cannot replace a conflicting current case.
    #[implements("FR-057-AC-23")]
    pub(crate) fn adopt_case(
        &mut self,
        policy: &Policy,
        program: &ProgramDefinition,
        caller: &str,
        request: &Request<'_>,
        target: &VerifiedTarget<'_>,
    ) -> Result<CaseRecord, &'static str> {
        let record = adoption_record(policy, program, caller, request, target)?;
        let payload =
            serde_json::to_string(&record).map_err(|_| "declared case serialization failed")?;
        if payload.len() > MAX_CASE_BYTES {
            return Err("declared case exceeds its storage bound");
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "declared case adoption transaction unavailable")?;
        if let Some(fence) = target.native.case_journal_fence()? {
            let original = super::first_writer::publish(&tx, &[record], |prefix, conn| {
                fence.watch(conn, prefix, program.revision())
            })?
            .into_iter()
            .next()
            .ok_or("protected adoption result is unavailable")?;
            super::first_writer::project(&tx, &original)?;
            tx.commit()
                .map_err(|_| "declared case adoption commit failed")?;
            return Ok(original);
        }
        let current: Option<String> = tx
            .query_row(
                "SELECT payload FROM declared_case_current WHERE program=?1 AND ticket=?2",
                params![record.program, record.ticket],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| "declared case adoption readback failed")?;
        if let Some(current) = current {
            if current.len() > MAX_CASE_BYTES {
                return Err("declared case exceeds its read bound");
            }
            let latest: CaseRecord =
                serde_json::from_str(&current).map_err(|_| "declared case row is malformed")?;
            if latest.case_id != record.case_id {
                return Err("an existing case authority conflicts with this adoption");
            }
            let history: String = tx
                .query_row(
                    "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=1",
                    params![latest.case_id],
                    |row| row.get(0),
                )
                .map_err(|_| "declared adoption history read failed")?;
            if history.len() > MAX_CASE_BYTES {
                return Err("declared adoption history exceeds its read bound");
            }
            let prior: CaseRecord = serde_json::from_str(&history)
                .map_err(|_| "declared adoption history is malformed")?;
            let mut retry = record;
            retry.transition.at_ms = prior.transition.at_ms;
            if retry != prior
                || prior.transition.at_ms <= 0
                || prior.transition.at_ms > target.now_ms
                || (latest.revision == 1 && history != current)
            {
                return Err("an existing case authority conflicts with this adoption");
            }
            return Ok(prior);
        }
        tx.execute(
            "INSERT INTO declared_case_current(program,ticket,case_id,lane,
                assignment_epoch_ms,revision,payload) VALUES(?1,?2,?3,?4,?5,1,?6)",
            params![
                record.program,
                record.ticket,
                record.case_id,
                record.lane,
                record.assignment_epoch_ms,
                payload
            ],
        )
        .map_err(|_| "declared case adoption write failed")?;
        tx.execute(
            "INSERT INTO declared_case_event(case_id,revision,payload) VALUES(?1,1,?2)",
            params![record.case_id, payload],
        )
        .map_err(|_| "declared case adoption history write failed")?;
        tx.commit()
            .map_err(|_| "declared case adoption commit failed")?;
        Ok(record)
    }

    fn append_case_revision(
        &mut self,
        prior: &CaseRecord,
        next: impl FnOnce() -> Result<CaseRecord, String>,
    ) -> Result<CaseRecord, String> {
        let prior_revision = i64::try_from(prior.revision)
            .map_err(|_| "declared case revision exceeds its bound")?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "declared case revision fence unavailable")?;
        read_current_revision(&tx, prior, prior_revision)?;
        let next = write_case_revision(&tx, prior, next()?)?;
        tx.commit()
            .map_err(|_| "declared case revision commit failed")?;
        Ok(next)
    }
}

pub(super) fn read_current_revision(
    tx: &rusqlite::Transaction<'_>,
    prior: &CaseRecord,
    prior_revision: i64,
) -> Result<(), String> {
    let current: String = tx
        .query_row(
            "SELECT payload FROM declared_case_current
             WHERE program=?1 AND ticket=?2 AND case_id=?3 AND revision=?4",
            params![prior.program, prior.ticket, prior.case_id, prior_revision],
            |row| row.get(0),
        )
        .map_err(|_| "the exact declared case revision changed")?;
    if current.len() > MAX_CASE_BYTES
        || serde_json::from_str::<CaseRecord>(&current).as_ref().ok() != Some(prior)
    {
        return Err("the exact declared case evidence changed".into());
    }
    let history: String = tx
        .query_row(
            "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=?2",
            params![prior.case_id, prior_revision],
            |row| row.get(0),
        )
        .map_err(|_| "declared case history read failed")?;
    if history != current {
        return Err("declared case history does not match its current revision".into());
    }
    Ok(())
}

/// One current/history update used by legacy mechanisms and new original owning commits.
/// This function does not manufacture original provenance for legacy callers.
pub(super) fn write_case_revision(
    tx: &rusqlite::Transaction<'_>,
    prior: &CaseRecord,
    mut next: CaseRecord,
) -> Result<CaseRecord, String> {
    let revision = prior
        .revision
        .checked_add(1)
        .ok_or("declared case revision exceeds its bound")?;
    let prior_revision =
        i64::try_from(prior.revision).map_err(|_| "declared case revision exceeds its bound")?;
    let next_revision =
        i64::try_from(revision).map_err(|_| "declared case revision exceeds its bound")?;
    if next.case_id != prior.case_id
        || next.program != prior.program
        || next.ticket != prior.ticket
        || next.lane != prior.lane
        || next.scope_revision != prior.scope_revision
        || next.scope_set_at_ms != prior.scope_set_at_ms
        || next.assignment_epoch_ms != prior.assignment_epoch_ms
        || next.binding != prior.binding
        || next.transition.from != prior.state
        || next.transition.to != next.state
    {
        return Err("case revision cannot replace assignment or native identity".into());
    }
    next.revision = revision;
    let payload = serde_json::to_string(&next).map_err(|_| "declared case serialization failed")?;
    if payload.len() > MAX_CASE_BYTES {
        return Err("declared case exceeds its storage bound".into());
    }
    let changed = tx
        .execute(
            "UPDATE declared_case_current SET revision=?1,payload=?2
         WHERE program=?3 AND ticket=?4 AND case_id=?5 AND revision=?6",
            params![
                next_revision,
                payload,
                prior.program,
                prior.ticket,
                prior.case_id,
                prior_revision
            ],
        )
        .map_err(|_| "declared case revision write failed")?;
    if changed != 1 {
        return Err("the exact declared case revision changed".into());
    }
    tx.execute(
        "INSERT INTO declared_case_event(case_id,revision,payload) VALUES(?1,?2,?3)",
        params![prior.case_id, next_revision, payload],
    )
    .map_err(|_| "declared case history write failed")?;
    Ok(next)
}

pub(crate) fn authorize(
    program: &ProgramDefinition,
    caller: &str,
    lane: &str,
) -> Result<(), &'static str> {
    if caller.is_empty()
        || !program
            .scope()
            .coordinator
            .as_deref()
            .is_some_and(|coordinator| coordinator.eq_ignore_ascii_case(caller))
    {
        return Err("declared case adoption requires the verified program coordinator");
    }
    if program
        .scope()
        .lanes
        .iter()
        .filter(|member| member.address.eq_ignore_ascii_case(lane))
        .count()
        != 1
    {
        return Err("adoption target is not an exact registered program lane");
    }
    Ok(())
}

pub(crate) fn validate_request(policy: &Policy, request: &Request<'_>) -> Result<(), &'static str> {
    if !policy.case_states().any(|state| state == request.state) {
        return Err("adoption state is outside the pinned lifecycle");
    }
    if !crate::work_scope::is_ticket_identifier(request.ticket) {
        return Err("case adoption requires an exact ticket identifier");
    }
    if request.evidence.is_empty()
        || request.evidence.len() > 16
        || request
            .evidence
            .iter()
            .any(|reference| !valid_reference(reference))
        || request.evidence.iter().collect::<BTreeSet<_>>().len() != request.evidence.len()
    {
        return Err("case adoption requires unique traceable evidence references");
    }
    Ok(())
}

fn valid_reference(reference: &str) -> bool {
    reference.len() <= 512
        && !reference
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
        && reference.split_once(':').is_some_and(|(source, identity)| {
            !source.is_empty()
                && !identity.is_empty()
                && source
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        })
}

fn adoption_record(
    policy: &Policy,
    program: &ProgramDefinition,
    caller: &str,
    request: &Request<'_>,
    target: &VerifiedTarget<'_>,
) -> Result<CaseRecord, &'static str> {
    authorize(program, caller, request.lane)?;
    validate_request(policy, request)?;
    let VerifiedTarget {
        work,
        native,
        assignment,
        now_ms,
    } = *target;
    let scope = work
        .scope
        .as_ref()
        .ok_or("adoption target has no current assignment")?;
    if work.version != relay_work_wire::SNAPSHOT_VERSION
        || !work.binding.address.eq_ignore_ascii_case(request.lane)
        || work.binding.session.trim().is_empty()
        || work.binding.pane.trim().is_empty()
        || work.binding.process_id == 0
        || work.observed_at_ms <= 0
        || !(-250..=10_000).contains(&now_ms.saturating_sub(work.observed_at_ms))
        || !native.matches(work, now_ms)
        || native.unavailable().is_some()
    {
        return Err("adoption target native binding is unavailable or changed");
    }
    if scope.set_at_ms <= 0
        || scope.set_at_ms > now_ms
        || scope.set_at_ms != assignment.set_at_ms
        || assignment.revision.is_empty()
        || assignment.revision.len() > 128
        || assignment.revision.chars().any(char::is_control)
    {
        return Err("adoption target assignment revision is unavailable or changed");
    }
    let scoped: BTreeSet<_> = scope
        .refs
        .iter()
        .map(|reference| {
            if reference.kind != ScopeRefKind::Ticket
                || !crate::work_scope::is_ticket_identifier(&reference.id)
            {
                return Err("case adoption requires explicit ticket scope");
            }
            Ok(reference.id.to_ascii_uppercase())
        })
        .collect::<Result<_, _>>()?;
    if scoped.len() != scope.refs.len()
        || !scoped.iter().eq(assignment.tickets.keys())
        || !assignment
            .tickets
            .values()
            .all(|epoch| (1..=scope.set_at_ms).contains(epoch))
    {
        return Err("adoption ticket generations do not match current scope");
    }
    let ticket = request.ticket.to_ascii_uppercase();
    let epoch = assignment
        .tickets
        .get(&ticket)
        .copied()
        .ok_or("adoption ticket is outside target scope")?;
    let lane = &work.binding.address;
    let case_id = case_id(program.name(), &ticket, lane, epoch, &work.binding)?;
    Ok(CaseRecord {
        schema: 1,
        case_id,
        program: program.name().into(),
        ticket,
        lane: lane.clone(),
        scope_revision: assignment.revision.clone(),
        scope_set_at_ms: assignment.set_at_ms,
        assignment_epoch_ms: epoch,
        binding: work.binding.clone(),
        revision: 1,
        state: request.state.into(),
        dependencies: Vec::new(),
        facts: Facts::new(),
        triggers: Facts::new(),
        verified_merge: None,
        verified_close: None,
        build_start: None,
        transition: CaseTransition {
            operation: "adopt".into(),
            from: String::new(),
            to: request.state.into(),
            actor: caller.into(),
            evidence: request.evidence.to_vec(),
            at_ms: now_ms,
        },
    })
}

#[cfg(all(test, feature = "declared-lead-policy", unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::lead::declared_policy::embedded;
    use ix_trace_rs::trace;
    use serde_json::json;

    pub(super) const NOW: i64 = 10_042;
    pub(super) const COORDINATOR: &str = "titan:dev:coord";
    pub(super) const LANE: &str = "titan:dev:lead";

    pub(super) fn protected_directory() -> tempfile::TempDir {
        tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap()
    }

    pub(super) fn fixture() -> (ProgramDefinition, Snapshot, AssignmentRevision) {
        let program = serde_json::from_value(json!({
            "version":1,"program":"AIDLC","coordinator":COORDINATOR,
            "lanes":[{"address":LANE,"slots":1}],
            "scope":{"refs":[{"kind":"ticket","id":"SWM-1389"}],"set_by":COORDINATOR,"set_at_ms":42}
        }))
        .unwrap();
        let work = serde_json::from_value(json!({
            "version":3,"observed_at_ms":NOW,
            "binding":{"machine":"titan","pane":"pane","session":"session","process_id":11,
                "kind":"codex","address":LANE},
            "assignments":[],"paused":null,
            "scope":{"refs":[{"kind":"ticket","id":"SWM-1389"}],"set_by":COORDINATOR,"set_at_ms":42}
        }))
        .unwrap();
        (
            ProgramDefinition::new(4, program),
            work,
            AssignmentRevision {
                revision: "generation-1".into(),
                set_at_ms: 42,
                tickets: BTreeMap::from([("SWM-1389".into(), 42)]),
            },
        )
    }

    pub(super) fn read_target<'a>(
        work: &'a Snapshot,
        sample: &'a native::Evidence,
        assignment: &'a AssignmentRevision,
    ) -> VerifiedTarget<'a> {
        VerifiedTarget {
            work,
            native: sample,
            assignment,
            now_ms: NOW,
        }
    }

    fn request(evidence: &[String]) -> Request<'_> {
        Request {
            lane: LANE,
            ticket: "SWM-1389",
            state: "Building",
            evidence,
        }
    }

    #[test]
    #[trace("FR-057-AC-23")]
    fn exact_coordinator_adopts_a_building_case_and_retry_reads_one_receipt() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = fixture();
        let sample = native::fixture(&work, Vec::new());
        let mut target = read_target(&work, &sample, &assignment);
        let evidence = vec![
            "ix-build:fixture-store:r42".to_string(),
            "relay:fixture-receipt".to_string(),
        ];
        let request = request(&evidence);
        let directory = protected_directory();
        let mut store = CaseStore::open(&directory.path().join("cases.sqlite3"), true).unwrap();

        let adopted = store
            .adopt_case(policy, &program, COORDINATOR, &request, &target)
            .unwrap();
        assert_eq!(adopted.state, "Building");
        assert_eq!(adopted.transition.operation, "adopt");
        assert_eq!(adopted.transition.actor, COORDINATOR);
        assert_eq!(adopted.transition.evidence, evidence);
        assert_eq!(adopted.assignment_epoch_ms, 42);
        assert!(adopted.facts.is_empty() && adopted.triggers.is_empty());
        let view = store
            .project(policy, "AIDLC", LANE, &work, &sample, &assignment, NOW)
            .unwrap();
        assert_eq!(view.cases, [adopted.clone()]);
        assert!(view.missing_tickets.is_empty());

        target.now_ms += 1;
        assert_eq!(
            store
                .adopt_case(policy, &program, COORDINATOR, &request, &target)
                .unwrap(),
            adopted
        );
        let conflicting = Request {
            state: "Fixing",
            ..request
        };
        assert!(
            store
                .adopt_case(policy, &program, COORDINATOR, &conflicting, &target)
                .is_err()
        );
        assert_eq!(
            store
                .connection
                .query_row("SELECT COUNT(*) FROM declared_case_event", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            1
        );
    }

    #[test]
    #[trace("FR-057-AC-23")]
    fn adoption_refuses_foreign_callers_tickets_native_sessions_and_untraceable_input() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = fixture();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        let evidence = vec!["ix-build:fixture-store:r42".into()];
        let original = request(&evidence);
        assert!(adoption_record(policy, &program, LANE, &original, &target).is_err());
        let outside = Request {
            ticket: "SWM-1390",
            ..original
        };
        assert!(adoption_record(policy, &program, COORDINATOR, &outside, &target).is_err());
        let made_up = Request {
            state: "made-up",
            ..original
        };
        assert!(adoption_record(policy, &program, COORDINATOR, &made_up, &target).is_err());
        let blank = Request {
            evidence: &[" ".into()],
            ..original
        };
        assert!(adoption_record(policy, &program, COORDINATOR, &blank, &target).is_err());
        let mut foreign = work.clone();
        foreign.binding.session = "replacement-session".into();
        let replacement = read_target(&foreign, &sample, &assignment);
        assert!(adoption_record(policy, &program, COORDINATOR, &original, &replacement).is_err());
    }

    #[test]
    #[trace("FR-057-AC-23")]
    fn adoption_rolls_back_the_current_row_if_the_history_insert_fails() {
        let policy = embedded().unwrap();
        let (program, work, assignment) = fixture();
        let sample = native::fixture(&work, Vec::new());
        let target = read_target(&work, &sample, &assignment);
        let evidence = vec!["relay:fixture-receipt".into()];
        let directory = protected_directory();
        let mut store = CaseStore::open(&directory.path().join("cases.sqlite3"), true).unwrap();
        store
            .connection
            .execute_batch(
                "CREATE TRIGGER test_refuse_adoption BEFORE INSERT ON declared_case_event
             BEGIN SELECT RAISE(ABORT,'test receipt refusal'); END;",
            )
            .unwrap();
        assert!(
            store
                .adopt_case(policy, &program, COORDINATOR, &request(&evidence), &target)
                .is_err()
        );
        let view = store
            .project(policy, "AIDLC", LANE, &work, &sample, &assignment, NOW)
            .unwrap();
        assert!(view.cases.is_empty());
        assert_eq!(view.missing_tickets, ["SWM-1389"]);
    }
}
