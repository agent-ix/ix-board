// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Stable representation and original-lookup failures, distinct from recorded E159 outcomes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Machine-readable failures. A recorded `unknown` is not one of these failures.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// No original record exists for this exact key.
    NoRecord,
    /// The original owner cannot currently be read.
    Unavailable,
    /// Original bytes cannot be decoded or verified as their declared representation.
    Unreadable,
    /// The owner protocol version is unsupported.
    UnsupportedVersion,
    /// Current peer, native permission or original custody is not authenticated.
    Unauthorized,
    /// The requested immutable scope differs from the record.
    MismatchedPins,
    /// One original identity was presented with conflicting immutable content.
    ConflictingOriginals,
    /// Caller-controlled input is structurally invalid.
    InvalidInput,
    /// A required qualified owner boundary is not implemented.
    UnsupportedBoundary,
}

impl ErrorCode {
    /// All stable codes in declaration order.
    pub const fn all() -> &'static [Self] {
        &[
            Self::NoRecord,
            Self::Unavailable,
            Self::Unreadable,
            Self::UnsupportedVersion,
            Self::Unauthorized,
            Self::MismatchedPins,
            Self::ConflictingOriginals,
            Self::InvalidInput,
            Self::UnsupportedBoundary,
        ]
    }

    /// Stable spelling for logs and wire envelopes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoRecord => "no_record",
            Self::Unavailable => "unavailable",
            Self::Unreadable => "unreadable",
            Self::UnsupportedVersion => "unsupported_version",
            Self::Unauthorized => "unauthorized",
            Self::MismatchedPins => "mismatched_pins",
            Self::ConflictingOriginals => "conflicting_originals",
            Self::InvalidInput => "invalid_input",
            Self::UnsupportedBoundary => "unsupported_boundary",
        }
    }

    /// Resolve only declared stable spellings.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|item| item.as_str() == code)
    }
}

/// Typed immutable failure envelope. Context contains no credentials or native grant material.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, thiserror::Error)]
#[error("{code:?}: {message}")]
#[serde(deny_unknown_fields)]
pub struct ContractError {
    /// Stable condition for caller branching.
    pub code: ErrorCode,
    /// Diagnostic description; callers must not branch on this text.
    pub message: Box<str>,
    /// Deterministically ordered safe diagnostic coordinates.
    pub context: BTreeMap<String, String>,
}

impl ContractError {
    /// Construct a failure without authority-bearing payloads.
    pub fn new(code: ErrorCode, message: impl Into<Box<str>>) -> Self {
        Self {
            code,
            message: message.into(),
            context: BTreeMap::new(),
        }
    }

    /// Attach a diagnostic coordinate.
    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.insert(key.into(), value.into());
        self
    }

    pub(crate) fn invalid(message: &'static str) -> Self {
        Self::new(ErrorCode::InvalidInput, message)
    }
}
