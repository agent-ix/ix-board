// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M03. A verified-empty program can become active before the first plan exists.
//! Its authority is limited to that exact scope and does not grant a start.
use super::{ProgramDefinition, ProgramScope, ProgramStore, fetch};
use crate::factory::{
    event::{Event, NewEvent, OwnerOriginal, OwnerRecorded, Payload},
    log::candidate,
    model::{ProgramId, Source, Subject, Timestamp},
    stream::{Candidate, EventBatch},
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Validate,
    Activate,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Control {
    validation: Receipt,
    activation: Option<Receipt>,
    completion: Option<Receipt>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    program: String,
    candidate_revision: u64,
    written_revision: u64,
    document_sha256: String,
    at_ms: i64,
    decision: Decision,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
enum Decision {
    E022VerifiedEmpty {
        requested_by: String,
        stream_len: usize,
    },
    E023Active {
        planner: String,
        validation_id: String,
    },
    E324Completed {
        terminal_receipt: Completion,
    },
}

/// The original M03-CommitCompletion record, not a fresh custody assessment.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct Completion {
    program: String,
    completing_revision: u64,
    completed_revision: u64,
    activation_id: String,
    request_id: String,
    inventory_sha256: String,
    release_id: String,
}

fn message(error: impl ToString) -> String {
    error.to_string()
}

fn digest(scope: &ProgramScope) -> Result<String, String> {
    let mut bare = scope.clone();
    bare.lifecycle = None;
    let bytes = serde_json::to_vec(&bare.to_body().map_err(message)?).map_err(message)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

impl Receipt {
    fn event(&self) -> Result<Candidate, String> {
        let (operation, actor) = match &self.decision {
            Decision::E022VerifiedEmpty { .. } => ("E022", "Board"),
            Decision::E023Active { planner, .. } => ("E023", planner.as_str()),
            Decision::E324Completed { .. } => ("E324", "Board"),
        };
        let at = Timestamp::from_millis(self.at_ms).map_err(message)?;
        let new = NewEvent::exact(
            &format!(
                "program:{}:{operation}:{}",
                self.program, self.candidate_revision
            ),
            at,
            Subject::Program(ProgramId::new(&self.program).map_err(message)?),
            Payload::PlanOwnerRecorded(Box::new(OwnerRecorded {
                revision: self.written_revision,
                issuer: actor.into(),
                original: OwnerOriginal::Program(self.clone()),
            })),
        )
        .map_err(message)?;
        candidate(&new, at).map_err(message)
    }

    fn original(&self, program: &str, lines: &[String]) -> Result<usize, String> {
        let expected = self.event()?;
        if self.program != program
            || self.candidate_revision == 0
            || self.candidate_revision.checked_add(1) != Some(self.written_revision)
        {
            return Err("invalid program receipt revisions".into());
        }
        let mut index = None;
        for (i, line) in lines.iter().enumerate() {
            let event = Event::parse(line).map_err(message)?;
            if event.id.as_str() == expected.id {
                if index.is_some() || line != &expected.line {
                    return Err("conflicting program receipt".into());
                }
                index = Some(i);
            }
        }
        index.ok_or_else(|| "missing original program receipt".into())
    }
}

/// Project only the exact, retained commit. No actor or write is involved.
#[implements("FR-055-AC-19")]
pub fn project(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
) -> Result<&'static str, String> {
    let base = base_phase(store, program)?;
    if program.scope().owner_tip.is_none() {
        return Ok(base);
    }
    crate::plan::authority::coordination::project_program(store, program, base)
        .map_err(|e| format!("invalid M03 control history: {e:?}"))
}

/// Whether the program has an authoritative lifecycle or a retained owner control.
pub fn recorded(program: &ProgramDefinition) -> bool {
    program.scope().lifecycle.is_some() || program.scope().owner_tip.is_some()
}

pub(crate) fn base_phase(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
) -> Result<&'static str, String> {
    let scope = program.scope();
    if scope.lifecycle.is_none() {
        if scope.originals.is_some()
            || !crate::plan::authority::program::same(
                program,
                &fetch(store, program.name()).map_err(message)?,
            )
        {
            return Err("unverified draft".into());
        }
        return Ok("Draft");
    }
    let control = scope.lifecycle.as_ref().ok_or("missing lifecycle")?;
    let lines = store.event_lines(program.name()).map_err(message)?;
    let validation = &control.validation;
    let Decision::E022VerifiedEmpty {
        requested_by,
        stream_len,
    } = &validation.decision
    else {
        return Err("missing E022".into());
    };
    let first = validation.original(program.name(), &lines)?;
    if *stream_len != first || requested_by.trim().is_empty() {
        return Err("invalid E022 basis".into());
    }
    let (phase, last) = if let Some(activation) = &control.activation {
        let Decision::E023Active {
            planner,
            validation_id,
        } = &activation.decision
        else {
            return Err("missing E023".into());
        };
        if activation.original(program.name(), &lines)? <= first
            || planner != requested_by
            || *validation_id != validation.event()?.id
            || activation.candidate_revision != validation.written_revision
            || activation.document_sha256 != validation.document_sha256
        {
            return Err("E023 does not match E022".into());
        }
        if let Some(completion) = &control.completion {
            let Decision::E324Completed {
                terminal_receipt: terminal,
            } = &completion.decision
            else {
                return Err("missing E324".into());
            };
            if completion.original(program.name(), &lines)?
                <= activation.original(program.name(), &lines)?
                || completion.candidate_revision <= activation.written_revision
                || terminal.completing_revision != completion.candidate_revision
                || terminal.completed_revision != completion.written_revision
                || terminal.program != program.name()
                || terminal.activation_id != activation.event()?.id
                || terminal.request_id.trim().is_empty()
                || terminal.release_id.trim().is_empty()
                || terminal.inventory_sha256.len() != 64
                || !terminal
                    .inventory_sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
            {
                return Err("invalid retained terminal receipt".into());
            }
            ("Completed", completion)
        } else {
            ("Active", activation)
        }
    } else if control.completion.is_some() {
        return Err("no activation".into());
    } else {
        ("Validating", validation)
    };
    let mut candidate = scope.clone();
    if phase == "Validating"
        && program.revision() > last.written_revision
        && scope.owner_tip.is_some()
    {
        candidate.owner_tip = None;
    } else if phase == "Active" && program.revision() > last.written_revision {
        // M04 draft publication does not replace the governing roster and scope.
        candidate.plan = Default::default();
        candidate.originals = None;
        candidate.owner_tip = None;
    } else if last.written_revision != program.revision() {
        return Err("stale lifecycle revision".into());
    }
    if last.document_sha256 != digest(&candidate)?
        || !crate::plan::authority::program::same(
            program,
            &fetch(store, program.name()).map_err(message)?,
        )
    {
        return Err("stale lifecycle receipt".into());
    }
    Ok(phase)
}

pub(crate) fn ordinary_edit(
    store: &mut dyn ProgramStore,
    current: &ProgramDefinition,
    next: &ProgramScope,
) -> Result<(), String> {
    let previous = current.scope();
    if !previous.protected() && !next.protected() {
        return Ok(());
    }
    let mut draft = previous.clone();
    draft.plan = next.plan.clone();
    if draft.to_body().map_err(message)? != next.to_body().map_err(message)?
        || previous.originals.is_some()
        || project(store, current)? != "Active"
    {
        return Err("M03 successor or protected custody evidence required".into());
    }
    Ok(())
}

/// Validate or activate a revision using the verified Relay caller and live roster.
#[implements("FR-055-AC-19")]
pub fn apply(
    store: &mut dyn ProgramStore,
    name: &str,
    revision: u64,
    action: Action,
    readers_confirmed: bool,
) -> Result<ProgramDefinition, String> {
    let actor = super::caller_address()?;
    let roster = super::registered_addresses(std::time::Duration::from_secs(20))?;
    apply_as(
        store,
        name,
        revision,
        action,
        readers_confirmed,
        (&actor, &roster),
        || {
            crate::LinearGraphQlSource::from_env()
                .and_then(crate::ReadService::open_default)
                .and_then(|mut service| service.verified_workspace_snapshot(false))
                .map_err(message)
        },
    )
}

fn apply_as(
    store: &mut dyn ProgramStore,
    name: &str,
    revision: u64,
    action: Action,
    readers_confirmed: bool,
    (actor, roster): (&str, &[String]),
    workspace: impl FnOnce() -> Result<crate::WorkspaceSnapshot, String>,
) -> Result<ProgramDefinition, String> {
    let current = fetch(store, name).map_err(message)?;
    let mut scope = current.scope().clone();
    if scope.planner.as_deref() != Some(actor) || actor.trim().is_empty() {
        return Err("only the named planner may request this operation".into());
    }
    if let Some(control) = &scope.lifecycle {
        let phase = project(store, &current)?;
        if (action == Action::Validate
            && revision == control.validation.candidate_revision
            && phase == "Validating")
            || (action == Action::Activate
                && control
                    .activation
                    .as_ref()
                    .is_some_and(|r| revision == r.candidate_revision)
                && phase == "Active")
        {
            return Ok(current);
        }
        if action != Action::Activate || phase != "Validating" {
            return Err("M03 successor publication requires current custody evidence".into());
        }
    } else if scope.owner_tip.is_some() || action != Action::Validate {
        return Err("missing E022".into());
    }
    if !readers_confirmed {
        return Err("program.lifecycle reader capability must be confirmed".into());
    }
    if revision != current.revision() || revision == 0 {
        return Err("program revision changed".into());
    }
    if scope.coordinator.is_none()
        || scope.assigner().is_none()
        || scope
            .roles()
            .map(|(_, address)| address)
            .chain(scope.lanes.iter().map(|l| l.address.as_str()))
            .any(|addr| !roster.iter().any(|r| r == addr))
    {
        return Err("unresolved program scope or roster".into());
    }
    let lines = store.event_lines(name).map_err(message)?;
    if scope.originals.is_some()
        || !scope.plan.is_empty()
        || !scope.automation.is_empty()
        || scope
            .lanes
            .iter()
            .any(|l| l.binding.as_ref().is_some_and(|b| b.request.is_some()))
    {
        return Err("governing or staged work requires M04 E325".into());
    }
    let original = scope
        .lifecycle
        .as_ref()
        .map(|c| c.validation.event())
        .transpose()?;
    for line in &lines {
        let event = Event::parse(line).map_err(message)?;
        if event.source() == Source::Plan && original.as_ref().is_none_or(|e| e.line != *line) {
            return Err("unresolved M04 plan history requires E325".into());
        }
    }
    let selected = &scope.scope.as_ref().ok_or("missing program scope")?.refs;
    let keys = selected
        .iter()
        .map(crate::work_scope::ScopeRef::key)
        .collect::<Vec<_>>();
    let snapshot = workspace()?;
    let age = (crate::work_scope::now_ms() / 1000).saturating_sub(snapshot.fetched_at);
    if !(0..=crate::work_scope::MEMBERSHIP_MAX_AGE_SECONDS).contains(&age) {
        return Err("stale program scope authority".into());
    }
    let resolved = crate::work_scope::resolve_refs(&snapshot, &keys).map_err(message)?;
    if resolved.iter().zip(selected).any(|(actual, expected)| {
        actual.kind != expected.kind
            || actual.id != expected.id
            || (actual.kind == crate::work_scope::ScopeRefKind::Ticket
                && !snapshot
                    .issues
                    .iter()
                    .any(|issue| issue.identifier == expected.id))
    }) {
        return Err("unresolved program scope identity".into());
    }
    let written_revision = revision.checked_add(1).ok_or("revision exhausted")?;
    let receipt = Receipt {
        program: name.into(),
        candidate_revision: revision,
        written_revision,
        document_sha256: digest(&scope)?,
        at_ms: crate::work_scope::now_ms(),
        decision: match original {
            None => Decision::E022VerifiedEmpty {
                requested_by: actor.into(),
                stream_len: lines.len(),
            },
            Some(e) => Decision::E023Active {
                planner: actor.into(),
                validation_id: e.id,
            },
        },
    };
    let batch = EventBatch {
        events: vec![receipt.event()?],
        read_len: Some(lines.len()),
    };
    if let Some(control) = &mut scope.lifecycle {
        control.activation = Some(receipt)
    } else {
        scope.lifecycle = Some(Control {
            validation: receipt,
            activation: None,
            completion: None,
        })
    }
    let body = scope.to_body().map_err(message)?;
    let write = store.put_with_events(name, Some(revision), &body, actor, &batch);
    let observed = fetch(store, name).map_err(message)?;
    if !crate::plan::authority::program::same(
        &ProgramDefinition::new(written_revision, scope),
        &observed,
    ) {
        return Err(write
            .err()
            .map_or_else(|| "program readback mismatch".into(), message));
    }
    project(store, &observed)?;
    Ok(observed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        program_store::MemoryStore,
        work_scope::{Scope, ScopeRef, ScopeRefKind},
    };
    use ix_trace_rs::trace;
    const ACTOR: &str = "host:work:planner";
    fn roster() -> Vec<String> {
        vec![ACTOR.into(), "host:work:coord".into()]
    }
    fn snapshot() -> Result<crate::WorkspaceSnapshot, String> {
        let project = serde_json::from_value(serde_json::json!({
            "id":"project-id","identifier":null,"name":"Project","updated_at":null,"description":"",
            "content":null,"status":"Started","priority":0,"sort_order":0.0,"target_date":null,
            "team_keys":[],"milestones":[],"initiatives":[]
        }))
        .unwrap();
        Ok(crate::WorkspaceSnapshot {
            projects: vec![project],
            issues: vec![],
            fetched_at: crate::work_scope::now_ms() / 1000,
        })
    }
    fn scope() -> ProgramScope {
        let mut s = ProgramScope::new("swm");
        s.planner = Some(ACTOR.into());
        s.feedback_project = Some("feedback".into());
        s.coordinator = Some(roster()[1].clone());
        s.scope = Some(Scope::new(
            vec![ScopeRef {
                kind: ScopeRefKind::Project,
                id: "project-id".into(),
                label: None,
            }],
            None,
            ACTOR,
        ));
        s
    }
    fn store(s: &ProgramScope) -> MemoryStore {
        let mut db = MemoryStore::default();
        assert!(s.to_body().unwrap().get("lifecycle").is_none());
        super::super::create(&mut db, s, ACTOR).unwrap();
        db
    }
    pub(super) fn active() -> (MemoryStore, ProgramDefinition) {
        let mut s = scope();
        s.lanes.push(crate::program_review::LaneRef {
            address: "host:work:lane".into(),
            slots: None,
            binding: None,
        });
        let mut r = roster();
        r.push("host:work:lane".into());
        s.lanes.push(crate::program_review::LaneRef {
            address: "host:work:second".into(),
            slots: None,
            binding: None,
        });
        r.push("host:work:second".into());
        let mut db = store(&s);
        apply_as(
            &mut db,
            "swm",
            1,
            Action::Validate,
            true,
            (ACTOR, &r),
            snapshot,
        )
        .unwrap();
        let p = apply_as(
            &mut db,
            "swm",
            2,
            Action::Activate,
            true,
            (ACTOR, &r),
            snapshot,
        )
        .unwrap();
        (db, p)
    }
    fn run(db: &mut MemoryStore, r: u64, a: Action) -> Result<ProgramDefinition, String> {
        apply_as(db, "swm", r, a, true, (ACTOR, &roster()), snapshot)
    }

    #[test]
    #[trace("FR-055-AC-19", "FR-055-AC-2")]
    fn selected_scope_and_live_assignment_role_are_required_before_publication() {
        for id in ["  ", "unknown", "Project"] {
            let mut s = scope();
            s.scope.as_mut().unwrap().refs[0].id = id.into();
            let mut db = store(&s);
            assert!(run(&mut db, 1, Action::Validate).is_err());
            assert!(db.event_lines("swm").unwrap().is_empty());
        }
        let mut s = scope();
        s.orchestrator = Some("host:work:orchestrator".into());
        let mut db = store(&s);
        assert!(run(&mut db, 1, Action::Validate).is_err());
        let mut live = roster();
        live.push(s.assigner().unwrap().into());
        assert!(
            apply_as(
                &mut db,
                "swm",
                1,
                Action::Validate,
                true,
                (ACTOR, &live),
                || Err("source unavailable".into())
            )
            .is_err()
        );
        assert!(db.event_lines("swm").unwrap().is_empty());
        apply_as(
            &mut db,
            "swm",
            1,
            Action::Validate,
            true,
            (ACTOR, &live),
            snapshot,
        )
        .unwrap();
        assert!(run(&mut db, 2, Action::Activate).is_err());
        assert!(
            apply_as(
                &mut db,
                "swm",
                2,
                Action::Activate,
                true,
                (ACTOR, &live),
                || Err("source unavailable".into())
            )
            .is_err()
        );
        assert_eq!(db.event_lines("swm").unwrap().len(), 1);
        apply_as(
            &mut db,
            "swm",
            2,
            Action::Activate,
            true,
            (ACTOR, &live),
            snapshot,
        )
        .unwrap();
        assert_eq!(db.event_lines("swm").unwrap().len(), 2);
    }

    #[test]
    #[trace("FR-055-AC-19")]
    fn pinned_empty_program_requires_planner_readers_and_original_receipts() {
        let mut db = store(&scope());
        assert!(
            apply_as(
                &mut db,
                "swm",
                1,
                Action::Validate,
                false,
                (ACTOR, &roster()),
                snapshot
            )
            .is_err()
        );
        assert!(
            apply_as(
                &mut db,
                "swm",
                1,
                Action::Validate,
                true,
                ("host:work:coord", &roster()),
                snapshot
            )
            .is_err()
        );
        assert!(
            apply_as(
                &mut db,
                "swm",
                1,
                Action::Validate,
                true,
                (ACTOR, &[]),
                snapshot
            )
            .is_err()
        );
        assert!(run(&mut db, 1, Action::Activate).is_err());
        db.conflicts = 1;
        assert!(run(&mut db, 1, Action::Validate).is_err());
        assert!(db.event_lines("swm").unwrap().is_empty());
        assert_eq!(fetch(&mut db, "swm").unwrap().revision(), 2);
        assert!(run(&mut db, 1, Action::Validate).is_err());
        let mut db = store(&scope());
        let program = run(&mut db, 1, Action::Validate).unwrap();
        assert_eq!(project(&mut db, &program).unwrap(), "Validating");
        assert_eq!(run(&mut db, 1, Action::Validate).unwrap().revision(), 2);
        assert!(run(&mut db, 1, Action::Activate).is_err());
        let active = run(&mut db, 2, Action::Activate).unwrap();
        assert_eq!(project(&mut db, &active).unwrap(), "Active");
        assert!(
            crate::problem_report::feedback_project(&active)
                .unwrap_err()
                .message
                .contains("M31")
        );
        let dirs = crate::plan::rules::PackDirs {
            change_pack: None,
            batch_pack: None,
            landing_pack: None,
            fsl: Default::default(),
        };
        assert!(
            crate::plan::assign::record(&mut db, &active, &dirs, ACTOR, &Default::default())
                .unwrap_err()
                .to_string()
                .contains("M12")
        );
        assert!(
            super::super::edit(&mut db, "swm", ACTOR, |s| {
                s.planner = None;
                Ok(())
            })
            .is_err()
        );
        assert!(super::super::delete(&mut db, "swm", Some(3)).is_err());
        assert_eq!(run(&mut db, 2, Action::Activate).unwrap().revision(), 3);
        assert_eq!(db.event_lines("swm").unwrap().len(), 2);
        let mut missing = store(&scope());
        missing
            .put("swm", Some(1), &program.scope().to_body().unwrap(), ACTOR)
            .unwrap();
        assert!(run(&mut missing, 2, Action::Activate).is_err());
        let mut staged = scope();
        staged.plan = crate::factory::tests::plan();
        assert!(
            run(&mut store(&staged), 1, Action::Validate)
                .unwrap_err()
                .contains("E325")
        );
    }

    #[test]
    #[trace("FR-055-AC-19")]
    fn terminal_projection_needs_both_revisions_and_the_retained_original() {
        let mut db = store(&scope());
        run(&mut db, 1, Action::Validate).unwrap();
        let active = run(&mut db, 2, Action::Activate).unwrap();
        let mut s = active.scope().clone();
        db.put("swm", Some(3), &s.to_body().unwrap(), ACTOR)
            .unwrap();
        let terminal = Receipt {
            program: "swm".into(),
            candidate_revision: 4,
            written_revision: 5,
            at_ms: crate::work_scope::now_ms(),
            document_sha256: digest(&s).unwrap(),
            decision: Decision::E324Completed {
                terminal_receipt: Completion {
                    program: "swm".into(),
                    completing_revision: 4,
                    completed_revision: 5,
                    activation_id: s
                        .lifecycle
                        .as_ref()
                        .unwrap()
                        .activation
                        .as_ref()
                        .unwrap()
                        .event()
                        .unwrap()
                        .id,
                    request_id: "request-4".into(),
                    inventory_sha256: "a".repeat(64),
                    release_id: "verified-absence-4".into(),
                },
            },
        };
        s.lifecycle.as_mut().unwrap().completion = Some(terminal.clone());
        db.put_with_events(
            "swm",
            Some(4),
            &s.to_body().unwrap(),
            "Board",
            &vec![terminal.event().unwrap()].into(),
        )
        .unwrap();
        let p = fetch(&mut db, "swm").unwrap();
        let before = db.event_lines("swm").unwrap();
        assert_eq!(project(&mut db, &p).unwrap(), "Completed");
        assert_eq!(db.event_lines("swm").unwrap(), before);
        s.lifecycle
            .as_mut()
            .unwrap()
            .completion
            .as_mut()
            .unwrap()
            .candidate_revision = 3;
        assert!(project(&mut db, &ProgramDefinition::new(5, s)).is_err());
    }
}

#[cfg(test)]
pub(crate) fn test_active() -> (crate::program_store::MemoryStore, ProgramDefinition) {
    tests::active()
}
