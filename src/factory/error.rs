// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The stable error codes of the factory contracts and the envelope that carries them (FR-089).
//! A caller tells errors apart by [`FactoryErrorCode`] and never by the sentence.

use serde::{Deserialize, Serialize};

use super::model::Source;

/// Why a factory contract refused something. The spelling is the code a reader of the JSON
/// envelope sees.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
pub enum FactoryErrorCode {
    /// The `format` is not the one expected.
    #[serde(rename = "FE_FORMAT")]
    Format,
    /// A field the type does not name.
    #[serde(rename = "FE_UNKNOWN_FIELD")]
    UnknownField,
    /// An event kind that is not declared.
    #[serde(rename = "FE_UNKNOWN_KIND")]
    UnknownKind,
    /// The payload does not match its kind.
    #[serde(rename = "FE_PAYLOAD")]
    Payload,
    /// A line over the limit.
    #[serde(rename = "FE_TOO_LARGE")]
    TooLarge,
    /// The same event id with another payload.
    #[serde(rename = "FE_CONFLICT")]
    Conflict,
    /// A source could not be read.
    #[serde(rename = "FE_SOURCE_UNREADABLE")]
    SourceUnreadable,
    /// No declared move from the state for the event.
    #[serde(rename = "FE_NO_MOVE")]
    NoMove,
    /// The move's guard did not hold.
    #[serde(rename = "FE_GUARD")]
    Guard,
    /// The log lock was not obtained.
    #[serde(rename = "FE_LOG_LOCKED")]
    LogLocked,
    /// A store could not be read or written.
    #[serde(rename = "FE_STORE")]
    Store,
    /// A figure is not given; the reason is in the envelope.
    #[serde(rename = "FE_NO_ESTIMATE")]
    NoEstimate,
}

impl FactoryErrorCode {
    /// The spelling of the code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Format => "FE_FORMAT",
            Self::UnknownField => "FE_UNKNOWN_FIELD",
            Self::UnknownKind => "FE_UNKNOWN_KIND",
            Self::Payload => "FE_PAYLOAD",
            Self::TooLarge => "FE_TOO_LARGE",
            Self::Conflict => "FE_CONFLICT",
            Self::SourceUnreadable => "FE_SOURCE_UNREADABLE",
            Self::NoMove => "FE_NO_MOVE",
            Self::Guard => "FE_GUARD",
            Self::LogLocked => "FE_LOG_LOCKED",
            Self::Store => "FE_STORE",
            Self::NoEstimate => "FE_NO_ESTIMATE",
        }
    }

    /// The process exit status of a command that stops on this code, per the exit table of
    /// FR-088: 4 for a log or source that cannot be read or written, or an event that was
    /// refused.
    #[must_use]
    pub fn exit(self) -> u8 {
        match self {
            Self::SourceUnreadable => 1,
            Self::NoMove | Self::Guard | Self::NoEstimate | Self::Conflict => 2,
            Self::Format
            | Self::UnknownField
            | Self::UnknownKind
            | Self::Payload
            | Self::TooLarge
            | Self::LogLocked
            | Self::Store => 4,
        }
    }
}

impl std::fmt::Display for FactoryErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failure with its stable code, the source it is about and a sentence for a person.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, thiserror::Error)]
#[error("{code}: {message}")]
pub struct FactoryError {
    /// The stable code.
    pub code: FactoryErrorCode,
    /// The source the failure is about, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Source>,
    /// What happened.
    pub message: String,
}

impl FactoryError {
    /// A failure of `code` with `message`.
    #[must_use]
    pub fn new(code: FactoryErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            origin: None,
            message: message.into(),
        }
    }

    /// The same failure, naming the source it is about.
    #[must_use]
    pub fn from_source(mut self, source: Source) -> Self {
        self.origin = Some(source);
        self
    }

    /// A store that could not be read or written.
    #[must_use]
    pub fn store(message: impl Into<String>) -> Self {
        Self::new(FactoryErrorCode::Store, message)
    }
}
