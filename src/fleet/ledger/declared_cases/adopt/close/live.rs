// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use crate::{
    factory::event::{Event, Origin, Payload},
    lead::{
        declared_lane::evaluate_case,
        declared_policy::{EffectResult, Owner, Resolution},
    },
    plan::{
        controller::{CLOSE_AUTHORIZED, CLOSE_RECONCILED, close_deadline},
        document::Change,
    },
    tracker::ExactCompletion,
};

use super::*;

const CLOSE_WINDOW_MS: i64 = 5_000;

pub(crate) struct CloseSources<A, R, W, C> {
    pub(crate) check_authority: A,
    pub(crate) read_tracker: R,
    pub(crate) complete_tracker: W,
    pub(crate) now_ms: C,
}

/// Join the recorded plan authorization, reconciliation, and governed move.
pub(crate) fn planned_close(
    case: &CaseRecord,
    change: &Change,
    events: &[Event],
) -> Result<PlanClose, String> {
    if change.ticket != case.ticket || !change.status.ended {
        return Err("the current planned change has no verified terminal move".into());
    }
    let (index, authorizer, authorization) = events
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, event)| {
            let Payload::PlanActivityRecorded(entry) = &event.payload else {
                return None;
            };
            (entry.activity.item == case.ticket
                && entry.activity.source.as_deref() == Some(CLOSE_AUTHORIZED))
            .then_some((index, event, entry))
        })
        .ok_or("the current plan has no recorded tracker close authorization")?;
    let authorized = &authorization.activity;
    let operation = authorized
        .other
        .as_deref()
        .ok_or("the recorded plan authorization has no named governed close operation")?;
    let deadline = close_deadline(authorized);
    let after = &events[index + 1..];
    let (reconciliation, moved) = after
        .iter()
        .enumerate()
        .find_map(|(index, event)| {
            let Payload::PlanActivityRecorded(entry) = &event.payload else {
                return None;
            };
            let activity = &entry.activity;
            if activity.item != case.ticket
                || activity.source.as_deref() != Some(CLOSE_RECONCILED)
                || entry.revision <= authorization.revision
                || activity.at_ms < authorized.at_ms
            {
                return None;
            }
            let moved = after[index + 1..].iter().find(|event| {
                matches!(&event.payload, Payload::PlanMoved(moved)
                    if moved.item.as_str() == case.ticket
                        && moved.revision == entry.revision
                        && moved.operation == operation
                        && moved.to == change.status.state
                        && moved.r#final
                        && moved.guard_not_checked.is_none()
                        && moved.origin == Origin::Command)
            })?;
            Some((event, moved))
        })
        .ok_or("the recorded plan authorization has no exact close reconciliation and move")?;
    if authorized.at_ms < case.assignment_epoch_ms || deadline <= authorized.at_ms {
        return Err("the recorded plan authorization is outside the exact case assignment".into());
    }
    Ok(PlanClose {
        authorization_id: authorizer.id.as_str().into(),
        reconciliation_id: reconciliation.id.as_str().into(),
        move_id: moved.id.as_str().into(),
        authorized_at_ms: authorized.at_ms,
        expires_at_ms: deadline,
    })
}

impl CaseStore {
    #[ix_trace_rs::implements("FR-057-AC-27")]
    pub(crate) fn close_exact_case(
        &mut self,
        policy: &Policy,
        case: &CaseRecord,
        caller: &str,
        plan: Option<PlanClose>,
        mut source: CloseSources<
            impl FnMut() -> Result<(), String>,
            impl FnMut() -> Result<ExactCompletion, String>,
            impl FnOnce(&str, i64) -> Result<i64, String>,
            impl Fn() -> i64,
        >,
    ) -> Result<CaseRecord, String> {
        if !caller.eq_ignore_ascii_case(&case.lane) {
            return Err("case closure requires the verified assigned code lead".into());
        }
        if verified_close_for_case(case) {
            (source.check_authority)()?;
            return Ok(case.clone());
        }
        let decision = evaluate_case(policy, case, None).map_err(|error| error.to_string())?;
        let merged = verified_merge_for_case(case)
            .ok_or("the current exact case has no verified merge for closure")?;
        if decision.resolution != Resolution::Matched
            || decision.effect.result != EffectResult::Move
            || decision.effect.operation.as_deref() != Some("close")
            || decision.effect.owner != Some(Owner::CodeLead)
            || policy
                .canonical_transition(&case.state, "close", "Closed")
                .is_none()
            || case.facts.get("registered_resume_settled") == Some(&Some(false))
        {
            return Err("the current exact case has no verified declared close move".into());
        }
        (source.check_authority)()?;
        let initial = (source.read_tracker)()?;
        let now_ms = (source.now_ms)();
        let (attempt, send) = if let Some(plan) = plan {
            (
                CloseAttempt::new(case, initial.issue_id.clone(), now_ms, Some(plan))?,
                false,
            )
        } else {
            self.reserve_close(case, &initial, now_ms, &mut source.check_authority)?
        };
        let (confirmed, update_time) = if send {
            (source.check_authority)()?;
            let response = (source.complete_tracker)(&attempt.issue_id, attempt.expires_at_ms)?;
            ((source.read_tracker)()?, Some(response))
        } else {
            (initial, None)
        };
        let completed_at_ms = confirmed
            .completed_at_ms
            .ok_or("the authorized tracker close has no completed readback")?;
        let at_ms = (source.now_ms)();
        if confirmed.issue_id != attempt.issue_id
            || update_time.is_some_and(|time| time != completed_at_ms)
            || !(attempt.authorized_at_ms..attempt.expires_at_ms).contains(&completed_at_ms)
            || completed_at_ms < merged.completed_at_ms()
            || completed_at_ms > at_ms
        {
            return Err("tracker completion conflicts with the exact authorized closure".into());
        }
        self.append_case_revision(case, || {
            (source.check_authority)()?;
            let mut next = case.clone();
            next.state = "Closed".into();
            next.facts
                .insert("close_evidence_verified".into(), Some(true));
            next.facts
                .insert("registered_resume_settled".into(), Some(true));
            let mut evidence = case.transition.evidence.clone();
            evidence.push(format!(
                "linear-close:{}@{completed_at_ms}",
                attempt.issue_id
            ));
            next.verified_close = Some(VerifiedClose {
                attempt,
                completed_at_ms,
            });
            next.transition = CaseTransition {
                operation: "close".into(),
                from: case.state.clone(),
                to: next.state.clone(),
                actor: caller.into(),
                evidence,
                at_ms,
            };
            Ok(next)
        })
    }

    fn reserve_close(
        &mut self,
        case: &CaseRecord,
        tracker: &ExactCompletion,
        now_ms: i64,
        check_authority: impl FnOnce() -> Result<(), String>,
    ) -> Result<(CloseAttempt, bool), String> {
        let revision =
            i64::try_from(case.revision).map_err(|_| "declared case revision exceeds its bound")?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "declared close authorization fence unavailable")?;
        read_current_revision(&tx, case, revision)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS declared_close_attempt(
                 case_id TEXT NOT NULL,
                 case_revision INTEGER NOT NULL,
                 authorized_at_ms INTEGER NOT NULL,
                 payload TEXT NOT NULL,
                 PRIMARY KEY(case_id,case_revision,authorized_at_ms));",
        )
        .map_err(|_| "protected close authorization storage is unavailable")?;
        let previous: Option<String> = tx
            .query_row(
                "SELECT payload FROM declared_close_attempt
                 WHERE case_id=?1 AND case_revision=?2
                   AND (?3 IS NULL OR authorized_at_ms<=?3)
                 ORDER BY authorized_at_ms DESC LIMIT 1",
                params![case.case_id, revision, tracker.completed_at_ms],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| "protected close authorization read failed")?;
        if let Some(previous) = previous {
            let attempt: CloseAttempt = serde_json::from_str(&previous)
                .map_err(|_| "protected close authorization is malformed")?;
            if !attempt.same_case(case)
                || attempt.case_revision != case.revision
                || attempt.issue_id != tracker.issue_id
                || attempt.plan.is_some()
            {
                return Err("protected close authorization conflicts with the exact case".into());
            }
            if tracker.completed_at_ms.is_some() {
                return Ok((attempt, false));
            }
            if now_ms < attempt.expires_at_ms {
                return Err("the exact tracker close attempt is still unconfirmed".into());
            }
        } else if tracker.completed_at_ms.is_some() {
            return Err("tracker completion has no protected authorization for this case".into());
        }
        let attempt = CloseAttempt::new(case, tracker.issue_id.clone(), now_ms, None)?;
        check_authority()?;
        tx.execute(
            "INSERT INTO declared_close_attempt(case_id,case_revision,authorized_at_ms,payload)
             VALUES(?1,?2,?3,?4)",
            params![
                case.case_id,
                revision,
                attempt.authorized_at_ms,
                serde_json::to_string(&attempt)
                    .map_err(|_| "protected close authorization serialization failed")?,
            ],
        )
        .map_err(|_| "protected close authorization write failed")?;
        tx.commit()
            .map_err(|_| "protected close authorization commit failed")?;
        Ok((attempt, true))
    }
}

impl CloseAttempt {
    fn new(
        case: &CaseRecord,
        issue_id: String,
        now_ms: i64,
        plan: Option<PlanClose>,
    ) -> Result<Self, String> {
        if !crate::tracker::valid_linear_issue_id(&issue_id) || now_ms < case.transition.at_ms {
            return Err("close authorization lacks a current case or exact tracker issue".into());
        }
        let (authorized_at_ms, expires_at_ms) = plan
            .as_ref()
            .map(|evidence| (evidence.authorized_at_ms, evidence.expires_at_ms))
            .unwrap_or_else(|| (now_ms, now_ms.saturating_add(CLOSE_WINDOW_MS)));
        Ok(Self {
            case_id: case.case_id.clone(),
            ticket: case.ticket.clone(),
            program: case.program.clone(),
            lane: case.lane.clone(),
            scope_revision: case.scope_revision.clone(),
            assignment_epoch_ms: case.assignment_epoch_ms,
            binding: case.binding.clone(),
            case_revision: case.revision,
            issue_id,
            authorized_at_ms,
            expires_at_ms,
            plan,
        })
    }
}
