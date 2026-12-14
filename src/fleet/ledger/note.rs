// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Ad hoc coordinator notes and problem reports (FR-039, FR-068): rows of their own kind that
//! never become an action or an escalation rung.

use super::{Ledger, LedgerError};
use ix_trace_rs::implements;
use rusqlite::params;
use serde::Serialize;

/// The kind of a `note` row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteKind {
    /// Free text from `fleet ledger note`.
    Note,
    /// A broken tool, credential or host, or tool output that contradicts an artifact.
    ProblemReport,
}

impl NoteKind {
    /// The stored `kind` value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::ProblemReport => "problem_report",
        }
    }
}

/// One note as it is written to the ledger and read back from the `note_rows` view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Note {
    /// The row kind.
    pub kind: NoteKind,
    /// Relay server time of the note, in milliseconds.
    pub at_ms: i64,
    /// Verified address of the session that wrote it; `None` for a caller with no session.
    pub author_addr: Option<String>,
    /// The lane the note concerns, `server:workspace:tab`.
    pub lane: Option<String>,
    /// The ticket the note concerns or, for a problem report, the ticket filed or linked.
    pub ticket: Option<String>,
    /// The note text.
    pub text: String,
    /// Structured detail, stored as JSON (a problem report's invocation and results).
    pub detail: Option<serde_json::Value>,
}

impl Ledger {
    /// Appends one note and returns its id. It writes no action, rung, defect or send row.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Note`] for empty text, an empty ticket or a lane that is not
    /// `server:workspace:tab`; a database failure.
    #[implements("FR-039-AC-23", "FR-068-AC-4")]
    pub fn record_note(&mut self, note: &Note) -> Result<i64, LedgerError> {
        if note.text.trim().is_empty() {
            return Err(LedgerError::Note("the note text is empty".into()));
        }
        if let Some(lane) = &note.lane
            && !crate::relay_address::is_valid(lane)
        {
            return Err(LedgerError::Note(format!(
                "lane {lane:?} needs a server:workspace:tab address"
            )));
        }
        if note.ticket.as_deref().is_some_and(|t| t.trim().is_empty()) {
            return Err(LedgerError::Note("the ticket is empty".into()));
        }
        let detail = note
            .detail
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        self.connection.execute(
            "INSERT INTO note(kind,at_ms,author_addr,lane,ticket,text,detail)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                note.kind.as_str(),
                note.at_ms,
                note.author_addr,
                note.lane,
                note.ticket,
                note.text,
                detail
            ],
        )?;
        Ok(self.connection.last_insert_rowid())
    }
}
