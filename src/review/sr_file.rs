// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The parts of a quire SpecReview (SR) file that a review record is built from.

use std::collections::BTreeMap;

use ix_trace_rs::implements;

/// One row of a findings table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub fnd: String,
    pub severity: String,
    pub summary: String,
}

/// A parsed SR file.
#[derive(Clone, Debug)]
pub(crate) struct SrFile {
    pub text: String,
    pub id: String,
    /// Body of each `## ` section by heading, outside code fences.
    pub sections: BTreeMap<String, String>,
}

/// The section headings a disposition round reads.
pub(crate) fn dispositions_heading(round: u64) -> String {
    format!("Dispositions (round {round})")
}

/// The new-findings table heading a disposition round reads.
pub(crate) fn new_findings_heading(round: u64) -> String {
    format!("New findings (disposition pass {round})")
}

/// The data section heading a review reads.
pub(crate) const REVIEW_DATA: &str = "Review data";

impl SrFile {
    /// Parse frontmatter and sections; refuse anything but a SpecReview.
    #[implements("FR-066-AC-1")]
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let rest = text
            .strip_prefix("---\n")
            .ok_or("SR file has no frontmatter")?;
        let (front, body) = rest
            .split_once("\n---\n")
            .ok_or("SR file frontmatter is not closed")?;
        let front: serde_yaml::Value =
            serde_yaml::from_str(front).map_err(|e| format!("SR file frontmatter: {e}"))?;
        if front.get("type").and_then(serde_yaml::Value::as_str) != Some("SpecReview") {
            return Err("SR file is not a SpecReview".into());
        }
        let id = front
            .get("id")
            .and_then(serde_yaml::Value::as_str)
            .ok_or("SR file frontmatter has no id")?
            .to_owned();
        let mut sections = BTreeMap::new();
        let mut current: Option<(String, String)> = None;
        let mut fence: Option<usize> = None;
        for line in body.lines() {
            let ticks = line.trim_start().bytes().take_while(|b| *b == b'`').count();
            if ticks >= 3 {
                fence = match fence {
                    None => Some(ticks),
                    Some(open) if ticks >= open => None,
                    open => open,
                };
            }
            if fence.is_none()
                && ticks < 3
                && let Some(heading) = line.strip_prefix("## ")
            {
                if let Some((h, b)) = current.take()
                    && sections.insert(h.clone(), b).is_some()
                {
                    return Err(format!("SR file repeats section {h}"));
                }
                current = Some((heading.trim().to_owned(), String::new()));
                continue;
            }
            if let Some((_, b)) = current.as_mut() {
                b.push_str(line);
                b.push('\n');
            }
        }
        if let Some((h, b)) = current
            && sections.insert(h.clone(), b).is_some()
        {
            return Err(format!("SR file repeats section {h}"));
        }
        Ok(Self {
            text: text.to_owned(),
            id,
            sections,
        })
    }

    /// The trimmed body of a section, if present and non-empty.
    pub(crate) fn section(&self, heading: &str) -> Option<&str> {
        self.sections
            .get(heading)
            .map(|b| b.trim())
            .filter(|b| !b.is_empty())
    }

    /// Rows of the findings-shaped table in `heading`.
    #[implements("FR-066-AC-1")]
    pub(crate) fn table(&self, heading: &str) -> Result<Vec<Row>, String> {
        let body = self
            .section(heading)
            .ok_or_else(|| format!("SR file has no ## {heading} section"))?;
        let mut rows = Vec::new();
        let mut columns: Option<(usize, usize, usize)> = None;
        for line in body.lines().map(str::trim).filter(|l| l.starts_with('|')) {
            let cells = cells(line);
            let Some((id, severity, summary)) = columns else {
                let find = |names: &[&str]| {
                    cells
                        .iter()
                        .position(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n)))
                };
                columns = Some((
                    find(&["ID", "FND"]).ok_or_else(|| format!("## {heading} has no ID column"))?,
                    find(&["Severity"])
                        .ok_or_else(|| format!("## {heading} has no Severity column"))?,
                    find(&["Summary"])
                        .ok_or_else(|| format!("## {heading} has no Summary column"))?,
                ));
                continue;
            };
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| matches!(ch, '-' | ':')))
            {
                continue;
            }
            let cell = |i: usize| cells.get(i).cloned().unwrap_or_default();
            rows.push(Row {
                fnd: cell(id),
                severity: cell(severity),
                summary: cell(summary),
            });
        }
        Ok(rows)
    }

    /// The text with the frontmatter `id` replaced.
    #[implements("FR-066-AC-2")]
    pub(crate) fn with_id(&self, id: &str) -> String {
        let mut out = String::with_capacity(self.text.len());
        let mut in_front = false;
        let mut done = false;
        for (index, line) in self.text.split_inclusive('\n').enumerate() {
            let bare = line.trim_end_matches(['\n', '\r']);
            if bare == "---" {
                in_front = index == 0;
            }
            if in_front && !done && bare.starts_with("id:") {
                out.push_str(&format!("id: {id}"));
                out.push_str(&line[bare.len()..]);
                done = true;
                continue;
            }
            out.push_str(line);
        }
        out
    }
}

/// Whether a findings-table row is the clean-review placeholder.
pub(crate) fn is_placeholder(row: &Row) -> bool {
    row.summary.contains("(placeholder)")
}

pub(crate) fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for c in inner.chars() {
        if c == '|' && !escaped {
            cells.push(cell.trim().to_owned());
            cell.clear();
        } else {
            cell.push(c);
        }
        escaped = c == '\\' && !escaped;
    }
    cells.push(cell.trim().to_owned());
    cells
}
