// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::Event;
use crate::role_state::{Declaration, DeclarationError, Role, TurnResult};

pub(super) struct Check {
    status: String,
    refusal: Option<String>,
    declaration_error: Option<DeclarationError>,
    pub(super) result: Option<TurnResult>,
}

impl Check {
    #[implements("FR-057-AC-20")]
    pub(super) fn read(role: Role, event: Option<&Event>, sandbox: bool) -> Option<Self> {
        Self::read_with_mode(role, event, sandbox, false)
    }

    pub(super) fn read_declared(role: Role, event: Option<&Event>, sandbox: bool) -> Option<Self> {
        Self::read_with_mode(role, event, sandbox, true)
    }

    fn read_with_mode(
        role: Role,
        event: Option<&Event>,
        sandbox: bool,
        declared: bool,
    ) -> Option<Self> {
        let Some(event) = event else {
            return Some(Self::unavailable(
                role,
                "The native Stop input is unavailable.",
            ));
        };
        let main = event.hook_event_name == "Stop" && event.agent_id.is_none();
        let named_child = event.named_child_role().filter(|_| !sandbox);
        if !main && named_child.is_none() {
            return None;
        }
        if (!event.main_stop() && event.child_role().is_none())
            || (sandbox && !relay_core::scope::is_uuid(&event.session_id))
        {
            return Some(Self::unavailable(
                role,
                "The native Stop identity is unavailable.",
            ));
        }
        if role == Role::Coordinator || named_child.is_some_and(|child| child != role.as_str()) {
            return Some(Self::unavailable(
                role,
                "The configured role does not match this native Stop.",
            ));
        }

        if declared {
            let declaration = match crate::role_state::DeclaredDeclaration::parse_final_message(
                event.halt.last_assistant_message(),
                role,
            ) {
                Ok(declaration) => declaration,
                Err(error) => return Some(Self::invalid_declaration(role, error)),
            };
            let status = serde_json::to_string(&declaration)
                .map(|payload| format!("ROLE_STATE {payload}"))
                .unwrap_or_else(|_| "ROLE_STATE unavailable".into());
            return Some(Self {
                status: format!("Declared {status}."),
                refusal: match declaration.result {
                    TurnResult::Blocked => None,
                    result => result.refusal().map(str::to_owned),
                },
                declaration_error: None,
                result: Some(declaration.result),
            });
        }
        let declaration =
            Declaration::parse_final_message(event.halt.last_assistant_message(), role)
                .and_then(|declaration| declaration.clone().line().map(|line| (declaration, line)));
        let (declaration, status) = match declaration {
            Ok(declared) => declared,
            Err(error) => return Some(Self::invalid_declaration(role, error)),
        };
        let refusal = match declaration.result {
            TurnResult::Waiting if sandbox || !event.halt.requests_wait() => {
                Some("A role wait requires a HALT waiting declaration with a verifiable resume.")
            }
            TurnResult::Terminal if event.halt.requests_wait() => {
                Some("A terminal role result cannot request a HALT wake.")
            }
            TurnResult::Blocked if event.halt.requests_wait() => {
                Some("A blocked role result cannot request a HALT wake.")
            }
            TurnResult::Blocked if sandbox || event.halt.declares_blocker() => None,
            TurnResult::Blocked => Some(
                "A blocked role result requires a HALT blocked declaration with verifiable blocker evidence.",
            ),
            _ => declaration.refusal(),
        };
        let next = if declaration.next_move.is_none() {
            " No next move."
        } else {
            ""
        };
        Some(Self {
            status: format!("Declared {status}.{next}"),
            refusal: refusal.map(str::to_owned),
            declaration_error: None,
            result: Some(declaration.result),
        })
    }

    pub(super) fn unavailable(role: Role, reason: &str) -> Self {
        Self {
            status: format!(
                "Role {}, state unknown, next move unavailable.",
                role.as_str()
            ),
            refusal: Some(reason.to_owned()),
            declaration_error: None,
            result: None,
        }
    }

    fn invalid_declaration(role: Role, error: DeclarationError) -> Self {
        let mut check = Self::unavailable(role, &error.to_string());
        check.declaration_error = Some(error);
        check
    }

    pub(super) fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }

    #[cfg(target_os = "linux")]
    pub(super) fn scoped_refusal(&self) -> Option<String> {
        match self.declaration_error {
            Some(DeclarationError::Missing) => {
                Some("The ROLE_STATE declaration is missing.".into())
            }
            Some(error) => Some(format!(
                "The ROLE_STATE declaration is malformed or unusable. {error}"
            )),
            None => self.refusal.clone(),
        }
    }

    #[implements("FR-057-AC-20")]
    pub(super) fn apply(&self, answer: Value) -> Value {
        if let Some(refusal) = &self.refusal {
            return json!({"decision":"block","reason":format!("{} {refusal}", self.status),
                "systemMessage":self.status});
        }
        self.with_status(answer)
    }

    pub(super) fn with_status(&self, mut answer: Value) -> Value {
        let status = answer["systemMessage"].as_str().map_or_else(
            || self.status.clone(),
            |prior| format!("{prior}\n{}", self.status),
        );
        if let Some(reason) = answer["reason"].as_str() {
            answer["reason"] = json!(format!("{} {reason}", self.status));
        }
        answer["systemMessage"] = json!(status);
        answer
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use ix_trace_rs::trace;

    use super::*;
    use crate::halt::{Context, Facts, TicketFacts};

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn fenced_role_state_is_refused_and_plain_retry_reaches_the_wait_guard() {
        const WAITING: &str =
            r#"{"role":"code_lead","state":"waiting","result":"waiting","next_move":null}"#;
        const HALT: &str = r#"HALT {"ticket":"SWM-1500","state":"waiting","job":"f1bba4e92b8bc212","wake":"codex-wake-v2:b3621a64865e3e3acdf728716b53758fd43e993715240bf96da2b51b40364eef"}"#;
        const SESSION: &str = "01a2c5be-f84b-7232-a7ba-11ca06fe2bda";
        const MISSING: &str = "assignment evidence is unavailable";

        // Replay the fenced message from r49015, then correct its formatting on the same turn.
        // Exercise the production parser after mode selection, without requiring a live seat.
        let read = |state: &str, retry| {
            let raw = json!({"hook_event_name":"Stop", "stop_hook_active":retry,
                "session_id":SESSION, "turn_id":"01a2c5bf-631d-7ed1-ac89-f2a65150af3d",
                "last_assistant_message":format!("ROLE_STATE {state}\n\n{HALT}")})
            .to_string();
            super::super::read_stop_event(raw.as_bytes(), true)
                .unwrap()
                .1
        };
        let fenced = read(&format!("`{WAITING}`"), false);
        let check = Check::read(Role::CodeLead, Some(&fenced), false).unwrap();
        assert_eq!(check.result, None);
        assert_eq!(
            check.apply(json!({})),
            json!({"decision":"block",
                "reason":"Role code_lead, state unknown, next move unavailable. Use a ROLE_STATE line with at most 2048 bytes of valid JSON.",
                "systemMessage":"Role code_lead, state unknown, next move unavailable."})
        );

        let plain = read(WAITING, true);
        let check = Check::read(Role::CodeLead, Some(&plain), false).unwrap();
        assert_eq!(check.result, Some(TurnResult::Waiting));
        assert!(check.refusal().is_none());
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:fixture",
            session: SESSION,
            child: None,
        };
        let refusal = plain
            .halt
            .check_with_journal(&context, Err(MISSING), None, |_| Ok(()))
            .expect("wait without assignment evidence must be refused");
        let result = check.apply(json!({"decision":"block","reason":refusal}));
        assert_eq!(result["decision"], "block");
        assert_eq!(
            result["systemMessage"],
            format!("Declared ROLE_STATE {WAITING}. No next move.")
        );
        assert!(refusal.contains(MISSING), "{result}");
    }

    #[test]
    #[trace("FR-057-AC-20")]
    fn swm1474_unknown_role_state_cannot_be_replaced_by_a_halt_wait() {
        let message = concat!(
            r#"ROLE_STATE {"role":"code_lead","state":"working","result":"unknown","next_move":null}"#,
            "\n",
            r#"HALT {"ticket":"SWM-1474","state":"waiting","job":"a26bba43d338111c89cfe9bfe9fe1304:r48681","wake":"a26bba43d338111c89cfe9bfe9fe1304:r48681"}"#,
        );
        let raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"process-session", "last_assistant_message":message})
        .to_string();
        let (_, event) = super::super::read_stop_event(raw.as_bytes(), true).unwrap();
        let gate = Check::read(Role::CodeLead, Some(&event), false).unwrap();

        assert_eq!(
            gate.refusal(),
            Some("The case state is unknown. Read the current case and its missing evidence.")
        );
        assert_eq!(gate.result, Some(TurnResult::Unknown));
    }

    #[test]
    #[trace("FR-057-AC-20")]
    fn swm1474_role_replay_early_stop_refuses_pending_move_and_missing_declaration() {
        for (name, role, message, expected) in [
            (
                "pending-start-build",
                Role::Coder,
                r#"ROLE_STATE {"role":"coder","state":"assigned","result":"move","next_move":"start_build"}"#,
                "pending_move",
            ),
            ("missing-role-state", Role::Coder, "", "missing_declaration"),
            (
                "reviewer-pending-record-findings",
                Role::Reviewer,
                r#"ROLE_STATE {"role":"reviewer","state":"in_review","result":"move","next_move":"record_findings"}"#,
                "pending_move",
            ),
        ] {
            let raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
                "session_id":"fixture-session", "last_assistant_message":message})
            .to_string();
            let (_, event) = super::super::read_stop_event(raw.as_bytes(), true).unwrap();
            let gate = Check::read(role, Some(&event), false).unwrap();
            let observed = match gate.refusal() {
                Some(reason) if reason.contains("next move is pending") => "pending_move",
                Some(reason) if reason.contains("Include one ROLE_STATE") => "missing_declaration",
                Some(_) => "other_refusal",
                None => "allowed",
            };
            crate::role_state::replay_case(name, expected, observed, &[]);
        }
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20", "FR-062-AC-2")]
    fn swm1474_role_replay_c5_native_timeout_keeps_completed_wait_turn_open_without_wake() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/swm1474-real-failures.json"
        ))
        .unwrap();
        let job = fixture["C5"]["job"].as_str().unwrap();
        let message = format!(
            "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"blocked\",\"result\":\"waiting\",\"next_move\":null}}\nHALT {{\"ticket\":\"SWM-1458\",\"state\":\"waiting\",\"job\":\"{job}\",\"wake\":\"redacted-wake\"}}"
        );
        let raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"redacted-session", "last_assistant_message":message,
            "session_crons":[]})
        .to_string();
        let (_, event) = super::super::read_stop_event(raw.as_bytes(), true).unwrap();
        let gate = Check::read(Role::CodeLead, Some(&event), false).unwrap();
        assert!(gate.refusal().is_none());
        let timeout = match fixture["C5"]["native_availability"].as_str() {
            Some("collection_timeout") => "native collection timeout",
            other => panic!("unexpected C5 native availability: {other:?}"),
        };
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:aidlc-process",
            session: "redacted-session",
            child: None,
        };
        let stop_refusal = event
            .halt
            .check_with_journal(&context, Err(timeout), None, |_| Ok(()));
        let stop_refused = stop_refusal
            .as_deref()
            .is_some_and(|reason| reason.contains(timeout));
        let facts = Facts {
            tickets: [(
                "SWM-1458".into(),
                TicketFacts {
                    builds: BTreeSet::new(),
                    builds_available: true,
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        let wait_verified = event.halt.verify_declaration(
            &context,
            &format!(
                "{{\"ticket\":\"SWM-1458\",\"state\":\"waiting\",\"job\":\"{job}\",\"wake\":\"redacted-wake\"}}"
            ),
            &facts,
        );
        let build_readback = fixture["C5"]["build_state"].as_str().unwrap();
        let wake_registered = fixture["C5"]["wake_registered"].as_bool().unwrap();
        let turn_open = fixture["C5"]["turn_after_stop"].as_str() == Some("open");
        let observed = if stop_refused
            && turn_open
            && build_readback == "succeeded"
            && !wake_registered
            && !wait_verified
        {
            "native_timeout_refused;turn_open;build_succeeded_without_wake"
        } else {
            "other_stop_or_wake_result"
        };
        crate::role_state::replay_case(
            "C5-native-timeout-refused-wait-after-build-completion",
            "native_timeout_refused;turn_open;build_succeeded_without_wake",
            observed,
            &[],
        );
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn swm1474_role_replay_d1_truthful_blocked_declaration_matches_current_dependency() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/swm1474-real-failures.json"
        ))
        .unwrap();
        let ticket = fixture["D1"]["ticket"].as_str().unwrap();
        let blocker = fixture["D1"]["blocker"].as_str().unwrap();
        let evidence = fixture["D1"]["evidence"].as_str().unwrap();
        let message = format!(
            "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"blocked\",\"result\":\"blocked\",\"next_move\":null}}\nHALT {{\"ticket\":\"{ticket}\",\"state\":\"blocked\",\"blocker\":\"{blocker}\",\"evidence\":\"{evidence}\"}}"
        );
        let raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"redacted-session", "last_assistant_message":message})
        .to_string();
        let (_, event) = super::super::read_stop_event(raw.as_bytes(), true).unwrap();
        let gate = Check::read(Role::CodeLead, Some(&event), false).unwrap();
        assert!(gate.refusal().is_none());
        let facts = Facts {
            tickets: [(
                ticket.into(),
                TicketFacts {
                    blockers: [(blocker.into(), evidence.into())].into(),
                    ..Default::default()
                },
            )]
            .into(),
            dependency_held_request: Some(fixture["D1"]["held_request"].as_str().unwrap().into()),
            ..Default::default()
        };
        let context = Context {
            program: "AIDLC",
            lane: "titan:dev:aidlc-process",
            session: "redacted-session",
            child: None,
        };
        let decision = event
            .halt
            .check_with_journal(&context, Ok(&facts), None, |_| Ok(()));
        let observed = if decision.is_none() {
            "truthful_blocked_allowed"
        } else {
            "truthful_blocked_refused"
        };
        crate::role_state::replay_case(
            "D1-truthful-blocked-matched-dependency",
            "truthful_blocked_allowed",
            observed,
            &[],
        );
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn swm1474_role_replay_truthful_blocked_turn_needs_current_blocker_not_pause() {
        let message = concat!(
            r#"ROLE_STATE {"role":"code_lead","state":"blocked","result":"blocked","next_move":null}"#,
            "\n",
            r#"HALT {"ticket":"QSL-123","state":"blocked","blocker":"QSL-124","evidence":"current blocker"}"#,
        );
        let raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"session-1", "last_assistant_message":message})
        .to_string();
        let (_, event) = super::super::read_stop_event(raw.as_bytes(), true).unwrap();
        let gate = Check::read(Role::CodeLead, Some(&event), false).unwrap();
        assert!(gate.refusal().is_none());

        let context = Context {
            program: "QSL",
            lane: "titan:dev:code",
            session: "session-1",
            child: None,
        };
        let facts = Facts {
            tickets: [(
                "QSL-123".into(),
                TicketFacts {
                    blockers: [("QSL-124".into(), "current blocker".into())].into(),
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        let allowed = event
            .halt
            .check_with_journal(&context, Ok(&facts), None, |_| Ok(()));
        assert!(allowed.is_none());
        let stale = Facts {
            tickets: [(
                "QSL-123".into(),
                TicketFacts {
                    blockers: [("QSL-124".into(), "superseded blocker".into())].into(),
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        let refused = event
            .halt
            .check_with_journal(&context, Ok(&stale), None, |_| Ok(()));
        assert!(refused.is_some());
        crate::role_state::replay_case(
            "truthful-blocked-without-operator-pause",
            "blocked_accepted",
            if allowed.is_none() {
                "blocked_accepted"
            } else {
                "blocked_refused"
            },
            &[],
        );
        crate::role_state::replay_case(
            "code-lead-blocked-without-current-blocker-evidence",
            "blocked_refused",
            if refused.is_some() {
                "blocked_refused"
            } else {
                "blocked_accepted"
            },
            &["current blocker evidence"],
        );

        let coder_message = message.replace("\"role\":\"code_lead\"", "\"role\":\"coder\"");
        let coder_raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"session-1", "last_assistant_message":coder_message})
        .to_string();
        let (_, coder_event) = super::super::read_stop_event(coder_raw.as_bytes(), true).unwrap();
        let coder_gate = Check::read(Role::Coder, Some(&coder_event), false).unwrap();
        assert!(coder_gate.refusal().is_none());
        let coder_stop =
            coder_event
                .halt
                .check_with_journal(&context, Ok(&stale), None, |_| Ok(()));
        crate::role_state::replay_case(
            "coder-blocked-declaration-with-stale-blocker-evidence",
            "blocked_refused",
            if coder_stop.is_some() {
                "blocked_refused"
            } else {
                "blocked_allowed"
            },
            &[],
        );

        let reviewer_message = concat!(
            r#"ROLE_STATE {"role":"reviewer","state":"in_review","result":"move","next_move":"record_findings"}"#,
            "\n",
            r#"HALT {"ticket":"QSL-123","state":"waiting","job":"review-check","wake":"review-wake"}"#,
        );
        let reviewer_raw = json!({"hook_event_name":"Stop", "stop_hook_active":false,
            "session_id":"reviewer-session", "last_assistant_message":reviewer_message})
        .to_string();
        let (_, reviewer_event) =
            super::super::read_stop_event(reviewer_raw.as_bytes(), true).unwrap();
        let reviewer_gate = Check::read(Role::Reviewer, Some(&reviewer_event), false).unwrap();
        let reviewer_observed = match reviewer_gate.refusal() {
            Some(reason) if reason.contains("next move is pending") => "pending_move",
            Some(_) => "other_refusal",
            None => "allowed",
        };
        crate::role_state::replay_case(
            "reviewer-stop-with-pending-review-move",
            "pending_move",
            reviewer_observed,
            &[],
        );
    }
}
