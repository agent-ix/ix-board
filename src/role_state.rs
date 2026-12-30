// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A typed turn declaration shared by the native delivery and coordinator hooks.

use std::process::ExitCode;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

const PREFIX: &str = "ROLE_STATE ";
const MAX_PAYLOAD_BYTES: usize = 2048;

/// The factory role selected by the hook configuration.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Role {
    Coordinator,
    CodeLead,
    Coder,
    Reviewer,
}

impl Role {
    /// The role as it appears in the declaration and CLI.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Coordinator => "coordinator",
            Self::CodeLead => "code_lead",
            Self::Coder => "coder",
            Self::Reviewer => "reviewer",
        }
    }
}

/// A state name from the runtime's factory lifecycles.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum State {
    Opened,
    Working,
    Ready,
    Assigned,
    Building,
    InReview,
    Fixing,
    Requested,
    FindingsOpen,
    Resolved,
    Waiting,
    Settled,
    Blocked,
    Escalated,
    Merged,
    Closed,
    Cancelled,
    Superseded,
}

/// A move name from the runtime's factory lifecycles.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Move {
    Begin,
    RecordProgress,
    RegisterWait,
    Resume,
    Settle,
    Assign,
    StartBuild,
    RequestReview,
    FreezeForReview,
    RecordFindings,
    RecordWithFindings,
    RecordClean,
    Refreeze,
    Merge,
    Close,
    Cancel,
    Dispose,
    Supersede,
    WithdrawWait,
}

/// A result reported in the role's final message.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum TurnResult {
    Terminal,
    Move,
    Waiting,
    Blocked,
    Unknown,
    Ambiguous,
    NoApplicableTransition,
}

impl TurnResult {
    /// The stable `role-state` command exit code for this result.
    #[implements("FR-057-AC-20")]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::Terminal => 0,
            Self::Move => 10,
            Self::Waiting => 11,
            Self::Blocked => 12,
            Self::Unknown => 13,
            Self::Ambiguous => 14,
            Self::NoApplicableTransition => 15,
        }
    }

    /// Explain why a result cannot proceed to independent Stop verification.
    #[implements("FR-057-AC-20")]
    pub const fn refusal(self) -> Option<&'static str> {
        match self {
            Self::Terminal | Self::Waiting => None,
            Self::Move => Some(
                "A next move is pending. Read the current case, perform its authorized move and report the fresh state.",
            ),
            Self::Blocked => {
                Some("The case is blocked. Read the current case for its blocker and owner.")
            }
            Self::Unknown => {
                Some("The case state is unknown. Read the current case and its missing evidence.")
            }
            Self::Ambiguous => Some(
                "The case has ambiguous moves. Read the current case for the required resolution.",
            ),
            Self::NoApplicableTransition => {
                Some("No transition applies. Read the current case and its recorded event.")
            }
        }
    }
}

/// The role's report. This has no authority to verify or record a case result.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    pub role: Role,
    pub state: State,
    pub result: TurnResult,
    pub next_move: Option<Move>,
}

/// Role-state wire used only by the model-backed lead path. Its lifecycle spellings remain
/// strings until the embedded canonical policy validates them.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredDeclaration {
    pub role: Role,
    pub state: String,
    pub result: TurnResult,
    pub next_move: Option<String>,
}

/// Why the final message could not supply a declaration for the configured role.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum DeclarationError {
    #[error("Include one ROLE_STATE declaration in the final assistant message.")]
    Missing,
    #[error("Use exactly one ROLE_STATE line.")]
    Duplicate,
    #[error("Use a ROLE_STATE line with at most 2048 bytes of valid JSON.")]
    Invalid,
    #[error("The ROLE_STATE declaration must match the configured role.")]
    ForeignRole,
    #[error("A ROLE_STATE move result requires next_move, and other results leave it empty.")]
    NextMove,
    #[error("The reported role and state do not admit that ROLE_STATE result.")]
    StateResult,
}

/// Emit a redacted replay row; unexplained differences fail the offline run.
#[cfg(test)]
pub(crate) fn replay_case(case: &str, expected: &str, observed: &str, missing_evidence: &[&str]) {
    let row = serde_json::json!({
        "case": case,
        "expected_transition": expected,
        "observed_transition": observed,
        "missing_evidence": missing_evidence,
    });
    println!("ROLE_REPLAY {row}");
    assert!(
        expected == observed || !missing_evidence.is_empty(),
        "ROLE_REPLAY unexplained mismatch: {row}"
    );
}

impl Declaration {
    #[implements("FR-057-AC-20")]
    fn validate(self) -> Result<Self, DeclarationError> {
        if (self.result == TurnResult::Move) != self.next_move.is_some() {
            return Err(DeclarationError::NextMove);
        }
        use Role::{CodeLead, Coder, Coordinator, Reviewer};
        use State::{Blocked, Closed, Escalated, Merged, Resolved, Settled, Waiting};
        let possible = match self.result {
            TurnResult::Terminal => matches!(
                (self.role, self.state),
                (Coordinator, Settled) | (CodeLead, Merged | Closed) | (Coder | Reviewer, Resolved)
            ),
            TurnResult::Waiting => matches!(
                (self.role, self.state),
                (Coordinator, Waiting)
                    | (CodeLead, Waiting | Blocked | Escalated)
                    | (Coder, Blocked | Escalated)
            ),
            _ => true,
        };
        possible
            .then_some(self)
            .ok_or(DeclarationError::StateResult)
    }

    /// Read one declaration from the native event's final assistant message.
    ///
    /// # Errors
    /// The declaration must be unique, well-formed and for `expected`.
    #[implements("FR-057-AC-20")]
    pub fn parse_final_message(
        message: Option<&str>,
        expected: Role,
    ) -> Result<Self, DeclarationError> {
        let payload = final_payload(message)?;
        let declaration: Self =
            serde_json::from_str(payload).map_err(|_| DeclarationError::Invalid)?;
        if declaration.role != expected {
            return Err(DeclarationError::ForeignRole);
        }
        declaration.validate()
    }

    /// Format the declaration for the final message or as a native Stop status.
    ///
    /// # Errors
    /// An invalid result or a serialization failure produces no declaration.
    #[implements("FR-057-AC-20")]
    pub fn line(self) -> Result<String, DeclarationError> {
        let payload =
            serde_json::to_string(&self.validate()?).map_err(|_| DeclarationError::Invalid)?;
        Ok(format!("{PREFIX}{payload}"))
    }

    /// Explain why a result cannot proceed to independent Stop verification.
    #[implements("FR-057-AC-20")]
    pub const fn refusal(self) -> Option<&'static str> {
        self.result.refusal()
    }
}

impl DeclaredDeclaration {
    /// Parse a transport declaration without applying lifecycle policy.
    ///
    /// State, operation and disposition authorization belongs to the canonical
    /// declared-lane policy; this parser only bounds and validates the wire shape.
    #[implements("FR-057-AC-20")]
    pub fn parse_final_message(
        message: Option<&str>,
        expected: Role,
    ) -> Result<Self, DeclarationError> {
        let payload = final_payload(message)?;
        let declaration: Self =
            serde_json::from_str(payload).map_err(|_| DeclarationError::Invalid)?;
        if declaration.role != expected {
            return Err(DeclarationError::ForeignRole);
        }
        if (declaration.result == TurnResult::Move) != declaration.next_move.is_some() {
            return Err(DeclarationError::NextMove);
        }
        if declaration.state.is_empty()
            || declaration.state.len() > 128
            || declaration.state.chars().any(char::is_control)
            || declaration.next_move.as_ref().is_some_and(|operation| {
                operation.is_empty()
                    || operation.len() > 128
                    || !operation.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    })
            })
        {
            return Err(DeclarationError::Invalid);
        }
        Ok(declaration)
    }
}

fn final_payload(message: Option<&str>) -> Result<&str, DeclarationError> {
    let mut payloads = message
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.strip_prefix(PREFIX));
    let payload = payloads.next().ok_or(DeclarationError::Missing)?;
    if payloads.next().is_some() {
        return Err(DeclarationError::Duplicate);
    }
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(DeclarationError::Invalid);
    }
    Ok(payload)
}

/// Inputs for the `role-state` CLI.
#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(long, value_enum)]
    role: Role,
    #[arg(long, value_enum)]
    state: State,
    #[arg(long, value_enum)]
    result: TurnResult,
    #[arg(long, value_enum)]
    next_move: Option<Move>,
}

/// Print the declaration and return the stable command exit code.
#[implements("FR-057-AC-20")]
pub fn run(args: Args) -> ExitCode {
    let declaration = Declaration {
        role: args.role,
        state: args.state,
        result: args.result,
        next_move: args.next_move,
    };
    match declaration.line() {
        Ok(line) => {
            println!("{line}");
            ExitCode::from(args.result.exit_code())
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-20")]
    fn code_lead_can_declare_the_exact_waiting_state_for_a_registered_build() {
        let declaration = Declaration::parse_final_message(
            Some("ROLE_STATE {\"role\":\"code_lead\",\"state\":\"waiting\",\"result\":\"waiting\",\"next_move\":null}"),
            Role::CodeLead,
        )
        .unwrap();
        assert_eq!(declaration.state, State::Waiting);
        assert_eq!(declaration.result, TurnResult::Waiting);
    }

    fn declared_line(state: &str, result: TurnResult, next_move: Option<&str>) -> String {
        let value = serde_json::json!({
            "role":"code_lead",
            "state":state,
            "result":result,
            "next_move":next_move,
        });
        format!("ROLE_STATE {value}")
    }

    #[test]
    #[trace("FR-057-AC-20")]
    fn declared_wire_accepts_policy_owned_lifecycle_values() {
        for (state, result) in [
            ("Building", TurnResult::Waiting),
            ("Fixing", TurnResult::Waiting),
            ("Cancelled", TurnResult::Terminal),
            ("policy_extension_state", TurnResult::Waiting),
        ] {
            let line = declared_line(state, result, None);
            let declaration =
                DeclaredDeclaration::parse_final_message(Some(&line), Role::CodeLead).unwrap();
            assert_eq!(declaration.state, state);
            assert_eq!(declaration.result, result);
        }
        let move_line = declared_line("Building", TurnResult::Move, Some("start_build"));
        let declaration =
            DeclaredDeclaration::parse_final_message(Some(&move_line), Role::CodeLead).unwrap();
        assert_eq!(declaration.next_move.as_deref(), Some("start_build"));
    }

    #[test]
    #[trace("FR-057-AC-20")]
    fn declared_wire_requires_one_bounded_line_matching_the_role_and_shape() {
        let valid = declared_line("Building", TurnResult::Waiting, None);
        assert_eq!(
            DeclaredDeclaration::parse_final_message(Some(&valid), Role::Coder),
            Err(DeclarationError::ForeignRole)
        );
        assert_eq!(
            DeclaredDeclaration::parse_final_message(
                Some(&format!("{valid}\n{valid}")),
                Role::CodeLead,
            ),
            Err(DeclarationError::Duplicate)
        );
        assert_eq!(
            DeclaredDeclaration::parse_final_message(
                Some(&declared_line("Building", TurnResult::Move, None)),
                Role::CodeLead,
            ),
            Err(DeclarationError::NextMove)
        );
        assert_eq!(
            DeclaredDeclaration::parse_final_message(
                Some(&declared_line(
                    "Building",
                    TurnResult::Waiting,
                    Some("start_build")
                )),
                Role::CodeLead,
            ),
            Err(DeclarationError::NextMove)
        );
        assert!(
            DeclaredDeclaration::parse_final_message(
                Some(&format!("ROLE_STATE {}", " ".repeat(MAX_PAYLOAD_BYTES + 1))),
                Role::CodeLead,
            )
            .is_err()
        );
        assert!(
            DeclaredDeclaration::parse_final_message(Some("ROLE_STATE {broken}"), Role::CodeLead,)
                .is_err()
        );
        assert!(DeclaredDeclaration::parse_final_message(
            Some("ROLE_STATE {\"role\":\"code_lead\",\"state\":\"Building\",\"result\":\"waiting\",\"next_move\":null,\"extra\":true}"),
            Role::CodeLead,
        )
        .is_err());
    }
}
