// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded Linear overlap and independently advancing pagination cursors.

use crate::Error;
use ix_trace_rs::implements;
use std::collections::BTreeSet;

pub(crate) const LINEAR_OVERLAP: i64 = 60;

#[implements("FR-088-AC-6")]
pub(crate) fn continuation(
    seen: &mut BTreeSet<String>,
    cursor: Option<String>,
    resource: &str,
) -> Result<String, Error> {
    let cursor = cursor.ok_or(Error::MissingCursor)?;
    if cursor.trim().is_empty() || !seen.insert(cursor.clone()) {
        return Err(Error::InvalidCursor {
            resource: resource.into(),
        });
    }
    Ok(cursor)
}
