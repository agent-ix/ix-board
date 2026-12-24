// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The review methods a repository's own assurance profiles require: the frontmatter of its
//! `AssuranceProfile` records, which the engineering-assurance module defines.

use ix_trace_rs::implements;
use serde::Deserialize;

use crate::fleet::github::MarkdownFile;

/// Where a repository keeps its typed records.
pub(super) const RECORDS: &str = "spec";
const PROFILE_TYPE: &str = "AssuranceProfile";

/// The members of the record that decide its review methods. The module's schema owns the rest.
#[derive(Deserialize)]
struct Profile {
    status: Status,
    #[serde(default)]
    review_policy: Option<ReviewPolicy>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Status {
    Proposed,
    Active,
    Retired,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewPolicy {
    mode: Mode,
    operations: Vec<String>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Recommend,
    Require,
}

/// The YAML between the first two `---` lines.
pub(crate) fn frontmatter(text: &str) -> Option<&str> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest
        .match_indices("\n---")
        .find(|(at, _)| matches!(rest.as_bytes().get(at + 4), None | Some(b'\n' | b'\r')))?;
    rest.get(..end.0)
}

/// The operations the profile in `text` requires; none when it is another record, not active or
/// only recommends.
#[implements("FR-067-AC-11")]
fn operations(text: &str) -> Result<Vec<String>, String> {
    let Some(front) = frontmatter(text) else {
        return Ok(Vec::new());
    };
    let value: serde_yaml::Value = match serde_yaml::from_str(front) {
        Ok(value) => value,
        // A record that names the type and cannot be parsed may require something.
        Err(error) if front.contains(PROFILE_TYPE) => return Err(error.to_string()),
        Err(_) => return Ok(Vec::new()),
    };
    if value.get("type").and_then(serde_yaml::Value::as_str) != Some(PROFILE_TYPE) {
        return Ok(Vec::new());
    }
    let profile: Profile = serde_yaml::from_value(value).map_err(|error| error.to_string())?;
    Ok(match profile.review_policy {
        Some(policy) if profile.status == Status::Active && policy.mode == Mode::Require => {
            policy.operations
        }
        _ => Vec::new(),
    })
}

/// The operations every active profile in `require` mode among `files` names, each once.
///
/// # Errors
///
/// A profile cannot be parsed; the message names the file.
#[implements("FR-067-AC-11")]
pub(super) fn required_operations(files: &[MarkdownFile]) -> Result<Vec<String>, String> {
    let mut required = Vec::new();
    for file in files {
        for operation in
            operations(&file.text).map_err(|error| format!("{}: {error}", file.path))?
        {
            if !required.contains(&operation) {
                required.push(operation);
            }
        }
    }
    Ok(required)
}
