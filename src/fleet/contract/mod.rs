// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Source contracts (FR-053): one adapter per outside source the fleet reads.
//!
//! Each adapter is the only code that parses its source. Output that fits the contract becomes
//! typed facts; output that breaks it becomes a [`Violation`] naming the source and rule. A
//! violation turns every fact it covers into [`Fact::Unknown`]; it never yields a default, a
//! false or a zero.

pub mod check;
pub mod herdr;
pub mod ixbuild;
pub mod pane;
pub mod relay;
pub mod rollout;
pub mod transcript;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

/// Maximum characters kept in a violation sample.
pub const SAMPLE_CHARS: usize = 160;

/// An outside source with one adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// `herdr agent|tab|workspace|machine list` JSON.
    HerdrList,
    /// `herdr agent read` text.
    HerdrPane,
    /// Codex rollout JSONL.
    CodexRollout,
    /// Claude Code transcript JSONL.
    ClaudeTranscript,
    /// `ix-build status` JSON.
    IxBuild,
    /// Relay registrations, activity events and series.
    Relay,
}

impl Source {
    /// Stable wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HerdrList => "herdr_list",
            Self::HerdrPane => "herdr_pane",
            Self::CodexRollout => "codex_rollout",
            Self::ClaudeTranscript => "claude_transcript",
            Self::IxBuild => "ix_build",
            Self::Relay => "relay",
        }
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A named contract rule. Each rule belongs to exactly one source.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// Herdr list JSON does not decode or lacks a required field.
    HerdrListDecode,
    /// A Herdr `agent_status` outside the declared set.
    HerdrAgentStatusUnknown,
    /// A status-region pane line that fits no declared kind.
    PaneGrammarViolation,
    /// A pane with no prompt, dialog or queued-input anchor.
    PaneAnchorMissing,
    /// A rollout line that is not a typed JSON object.
    RolloutRecordDecode,
    /// A head window without a first `session_meta` record.
    RolloutSessionMetaMissing,
    /// A turn close whose turn was not opened.
    RolloutTurnCloseWithoutOpen,
    /// A transcript line that is not a typed JSON object.
    TranscriptRecordDecode,
    /// A user or assistant record without session id or timestamp.
    TranscriptIdentityMissing,
    /// A `turn_duration` close with no open prompt.
    TranscriptTurnCloseWithoutOpen,
    /// `ix-build status` JSON that does not decode.
    IxbuildStatusDecode,
    /// An ix-build owner that is not `user@host:label`.
    IxbuildOwnerShape,
    /// A relay record that does not decode.
    RelayRecordDecode,
}

impl Rule {
    /// Stable wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HerdrListDecode => "herdr_list_decode",
            Self::HerdrAgentStatusUnknown => "herdr_agent_status_unknown",
            Self::PaneGrammarViolation => "pane_grammar_violation",
            Self::PaneAnchorMissing => "pane_anchor_missing",
            Self::RolloutRecordDecode => "rollout_record_decode",
            Self::RolloutSessionMetaMissing => "rollout_session_meta_missing",
            Self::RolloutTurnCloseWithoutOpen => "rollout_turn_close_without_open",
            Self::TranscriptRecordDecode => "transcript_record_decode",
            Self::TranscriptIdentityMissing => "transcript_identity_missing",
            Self::TranscriptTurnCloseWithoutOpen => "transcript_turn_close_without_open",
            Self::IxbuildStatusDecode => "ixbuild_status_decode",
            Self::IxbuildOwnerShape => "ixbuild_owner_shape",
            Self::RelayRecordDecode => "relay_record_decode",
        }
    }

    /// The source whose contract declares this rule.
    pub fn source(self) -> Source {
        match self {
            Self::HerdrListDecode | Self::HerdrAgentStatusUnknown => Source::HerdrList,
            Self::PaneGrammarViolation | Self::PaneAnchorMissing => Source::HerdrPane,
            Self::RolloutRecordDecode
            | Self::RolloutSessionMetaMissing
            | Self::RolloutTurnCloseWithoutOpen => Source::CodexRollout,
            Self::TranscriptRecordDecode
            | Self::TranscriptIdentityMissing
            | Self::TranscriptTurnCloseWithoutOpen => Source::ClaudeTranscript,
            Self::IxbuildStatusDecode | Self::IxbuildOwnerShape => Source::IxBuild,
            Self::RelayRecordDecode => Source::Relay,
        }
    }
}

impl std::fmt::Display for Rule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Output that broke its source's contract.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Violation {
    /// Source whose adapter rejected the output.
    pub source: Source,
    /// Rule that was broken.
    pub rule: Rule,
    /// Bounded, redacted excerpt of the offending output or decode diagnostic.
    pub sample: String,
}

impl Violation {
    /// A violation of `rule`, with `sample` bounded and redacted.
    #[implements("FR-053-AC-7")]
    pub fn new(rule: Rule, sample: &str) -> Self {
        Self {
            source: rule.source(),
            rule,
            sample: redact(sample),
        }
    }
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "contract_violation source={} rule={} sample={:?}",
            self.source, self.rule, self.sample
        )
    }
}

impl std::error::Error for Violation {}

/// Bounds a sample to [`SAMPLE_CHARS`], replaces control characters and hides home paths.
#[implements("FR-053-AC-7")]
pub fn redact(text: &str) -> String {
    let line = relay_core::text::sanitise_line(text.trim_end());
    let mut out = String::with_capacity(line.len().min(SAMPLE_CHARS * 4));
    let mut rest = line.as_str();
    while !rest.is_empty() {
        let next = ["/Users/", "/home/"]
            .iter()
            .filter_map(|prefix| rest.find(prefix).map(|at| (at, prefix.len())))
            .min();
        let Some((at, len)) = next else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..at]);
        out.push('~');
        let after = &rest[at + len..];
        let user_end = after.find('/').unwrap_or(after.len());
        rest = &after[user_end..];
    }
    let mut chars = out.chars();
    let bounded: String = chars.by_ref().take(SAMPLE_CHARS).collect();
    if chars.next().is_some() {
        format!("{bounded}…")
    } else {
        bounded
    }
}

/// Why a fact is not known.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UnknownReason {
    /// The source output broke its contract.
    ContractViolation {
        /// The violation, with source, rule and sample.
        violation: Violation,
    },
    /// The source could not be read or did not cover the fact.
    Unavailable {
        /// Reason text.
        reason: String,
    },
}

impl std::fmt::Display for UnknownReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContractViolation { violation } => violation.fmt(f),
            Self::Unavailable { reason } => f.write_str(reason),
        }
    }
}

/// One fact from one source: known with its observation time, or unknown with a reason.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum Fact<T> {
    /// The value, observed at `observed_at` (Unix seconds).
    Known {
        /// Observed value.
        value: T,
        /// Observation time, Unix seconds.
        observed_at: u64,
    },
    /// Not known; never read as false or zero.
    Unknown {
        /// Why the value is not known.
        reason: UnknownReason,
    },
}

impl<T> Fact<T> {
    /// A known value.
    pub fn known(value: T, observed_at: u64) -> Self {
        Self::Known { value, observed_at }
    }

    /// An unknown value with a free-text reason.
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self::Unknown {
            reason: UnknownReason::Unavailable {
                reason: reason.into(),
            },
        }
    }

    /// An unknown value caused by a contract violation.
    #[implements("FR-053-AC-7")]
    pub fn violated(violation: Violation) -> Self {
        Self::Unknown {
            reason: UnknownReason::ContractViolation { violation },
        }
    }

    /// Adapter result to fact: `Ok` is known at `observed_at`, `Err` is a violation.
    #[implements("FR-053-AC-7")]
    pub fn from_result(result: Result<T, Violation>, observed_at: u64) -> Self {
        match result {
            Ok(value) => Self::known(value, observed_at),
            Err(violation) => Self::violated(violation),
        }
    }

    /// The value, when known.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Known { value, .. } => Some(value),
            Self::Unknown { .. } => None,
        }
    }

    /// Maps a known value; an unknown reason is kept.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Fact<U> {
        match self {
            Self::Known { value, observed_at } => Fact::Known {
                value: f(value),
                observed_at,
            },
            Self::Unknown { reason } => Fact::Unknown { reason },
        }
    }
}

/// Producer versions each contract's fixtures were captured from.
pub const FIXTURE_VERSIONS: &[(Source, &str)] = &[
    (Source::HerdrList, "0.9.1"),
    (Source::HerdrPane, "herdr-0.9.1"),
    (Source::HerdrPane, "codex-0.171.0"),
    (Source::HerdrPane, "codex-0.172.0"),
    (Source::HerdrPane, "codex-0.174.0"),
    (Source::HerdrPane, "claude-2.1.187"),
    (Source::HerdrPane, "claude-2.1.332"),
    (Source::HerdrPane, "claude-2.1.337"),
    (Source::CodexRollout, "0.171.0"),
    (Source::CodexRollout, "0.172.0"),
    (Source::ClaudeTranscript, "2.1.332"),
    (Source::IxBuild, "0.2.0"),
];

/// Whether `version` of `source` has a contract fixture directory.
#[implements("FR-053-AC-8")]
pub fn version_listed(source: Source, version: &str) -> bool {
    FIXTURE_VERSIONS
        .iter()
        .any(|(listed, listed_version)| *listed == source && *listed_version == version)
}

/// Extracts the first dotted version number (`0.9.1`) from a `--version` line.
#[implements("FR-053-AC-8")]
pub fn version_number(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',')
        .map(|word| word.trim_start_matches('v'))
        .find(|word| {
            word.contains('.')
                && word.split('.').count() >= 2
                && word
                    .split('.')
                    .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
        })
        .map(str::to_owned)
}

/// Parses an RFC 3339 timestamp to Unix seconds.
pub(crate) fn unix_seconds(text: &str) -> Option<u64> {
    u64::try_from(chrono::DateTime::parse_from_rfc3339(text).ok()?.timestamp()).ok()
}

#[cfg(test)]
mod tests;
