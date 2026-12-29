// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::Event;
use crate::role_state::{Declaration, Role, TurnResult};

pub(super) struct Check {
    status: String,
    refusal: Option<String>,
}

impl Check {
    #[implements("FR-057-AC-20")]
    pub(super) fn read(role: Role, event: Option<&Event>, sandbox: bool) -> Option<Self> {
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

        let declaration =
            Declaration::parse_final_message(event.halt.last_assistant_message(), role)
                .and_then(|declaration| declaration.line().map(|line| (declaration, line)));
        let (declaration, status) = match declaration {
            Ok(declared) => declared,
            Err(error) => return Some(Self::unavailable(role, &error.to_string())),
        };
        let refusal = declaration.refusal().or_else(|| match declaration.result {
            TurnResult::Waiting if sandbox || !event.halt.requests_wait() => {
                Some("A role wait requires a HALT waiting declaration with a verifiable resume.")
            }
            TurnResult::Terminal if event.halt.requests_wait() => {
                Some("A terminal role result cannot request a HALT wake.")
            }
            _ => None,
        });
        let next = if declaration.next_move.is_none() {
            " No next move."
        } else {
            ""
        };
        Some(Self {
            status: format!("Declared {status}.{next}"),
            refusal: refusal.map(str::to_owned),
        })
    }

    pub(super) fn unavailable(role: Role, reason: &str) -> Self {
        Self {
            status: format!(
                "Role {}, state unknown, next move unavailable.",
                role.as_str()
            ),
            refusal: Some(reason.to_owned()),
        }
    }

    pub(super) fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }

    #[implements("FR-057-AC-20")]
    pub(super) fn apply(&self, mut answer: Value) -> Value {
        if let Some(refusal) = &self.refusal {
            return json!({"decision":"block","reason":format!("{} {refusal}", self.status),
                "systemMessage":self.status});
        }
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
