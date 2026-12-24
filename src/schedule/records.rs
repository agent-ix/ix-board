// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Reads `review_plan` and `review_result` records (`spec-objects-quality` FR-004) from the
//! Markdown files of one directory. A file that cannot be read is listed, never fatal.

use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use serde::Deserialize;

/// A plan: what is reviewed, how often, by whom, against which criteria.
#[derive(Clone, Debug)]
pub struct Plan {
    /// Record id.
    pub id: String,
    /// `review_cadence`, as written.
    pub cadence: Option<String>,
    /// `next_review`.
    pub next_review: Option<NaiveDate>,
    /// The entries of `## Criteria`.
    pub criteria: Vec<String>,
    /// Ids of the `covers_record` targets.
    pub covers: Vec<String>,
    /// Id of the `reviewer_role` target.
    pub reviewer_role: Option<String>,
    /// Ids of the `assessed_against` targets.
    pub rubrics: Vec<String>,
}

/// The outcome of a result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Every criterion checked is met.
    Meets,
    /// Gaps were found.
    GapsFound,
    /// The review could not be done.
    NotAssessed,
}

/// One row of `## Scores`.
#[derive(Clone, Debug)]
pub struct Score {
    /// The criterion, rubric check, or `RR-001#FND-001`.
    pub check: String,
    /// `met`.
    pub met: bool,
}

/// One row of `## Findings`.
#[derive(Clone, Debug)]
pub struct Finding {
    /// `FND-` and a number.
    pub id: String,
    /// `open`, `fixed`, `accepted` or `rejected`.
    pub disposition: String,
}

/// One review that was done.
#[derive(Clone, Debug)]
pub struct ReviewResult {
    /// Record id.
    pub id: String,
    /// `reviewed_on`.
    pub reviewed_on: NaiveDate,
    /// `outcome`.
    pub outcome: Outcome,
    /// Ids of the `reviews` targets.
    pub reviews: Vec<String>,
    /// Id of the `reviewer_role` target.
    pub reviewer_role: Option<String>,
    /// Id of the `follows_review_plan` target.
    pub plan: Option<String>,
    /// `## Scores`.
    pub scores: Vec<Score>,
    /// `## Findings`.
    pub findings: Vec<Finding>,
}

/// A corrective action, as far as the review reader rules need it.
#[derive(Clone, Debug)]
pub struct CorrectiveAction {
    /// Record id.
    pub id: String,
    /// `stage`.
    pub stage: String,
    /// `Kind | Record` rows of `## Sources`.
    pub sources: Vec<(String, String)>,
    /// Ids of the `addresses` targets.
    pub addresses: Vec<String>,
    /// `Done On` of each action with state `done`.
    pub done_on: Vec<NaiveDate>,
    /// `Checked On` of each effectiveness check, in table order.
    pub checked_on: Vec<NaiveDate>,
}

/// Everything read from a directory.
#[derive(Debug, Default)]
pub struct Records {
    /// The checks of each rubric, by rubric id.
    pub rubrics: std::collections::BTreeMap<String, Vec<String>>,
    /// The corrective actions.
    pub actions: Vec<CorrectiveAction>,
    /// The plans.
    pub plans: Vec<Plan>,
    /// The results.
    pub results: Vec<ReviewResult>,
    /// Files of one of the two types that could not be read, with why.
    pub unread: Vec<String>,
}

#[derive(Deserialize)]
struct Front {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    stage: Option<String>,
    review_cadence: Option<String>,
    next_review: Option<String>,
    reviewed_on: Option<String>,
    outcome: Option<String>,
}

/// Reads every `*.md` under `dir`, to a depth of four.
///
/// # Errors
///
/// `dir` cannot be listed.
pub fn load(dir: &Path) -> Result<Records, String> {
    let mut files = Vec::new();
    collect(dir, 4, &mut files).map_err(|error| format!("{}: {error}", dir.display()))?;
    files.sort();
    let mut records = Records::default();
    for file in files {
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) => {
                records.unread.push(format!("{}: {error}", file.display()));
                continue;
            }
        };
        if let Err(error) = add(&mut records, &text) {
            records.unread.push(format!("{}: {error}", file.display()));
        }
    }
    Ok(records)
}

fn collect(dir: &Path, depth: u8, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() && depth > 0 {
            collect(&path, depth - 1, out)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
    Ok(())
}

const KINDS: [&str; 4] = [
    "review_plan",
    "review_result",
    "corrective_action",
    "Rubric",
];

/// Adds the record in `text` when it is one of the four types; any other text is skipped. A
/// record of one of the four types that does not fit is an error, never skipped.
fn add(records: &mut Records, text: &str) -> Result<(), String> {
    let Some(yaml) = crate::review::frontmatter(text) else {
        return Ok(());
    };
    let Ok(value) = serde_yaml::from_str::<serde_yaml::Value>(yaml) else {
        return Ok(());
    };
    let kind = value.get("type").and_then(|kind| kind.as_str());
    if !kind.is_some_and(|kind| KINDS.contains(&kind)) {
        return Ok(());
    }
    let front: Front = serde_yaml::from_value(value).map_err(|error| error.to_string())?;
    let sections = Sections::new(body_after(text, yaml));
    match front.kind.as_str() {
        "review_plan" => records.plans.push(plan(&front, &sections)?),
        "review_result" => records.results.push(result(&front, &sections)?),
        "corrective_action" => records.actions.push(action(&front, &sections)?),
        _ => {
            let checks = sections
                .table("Checks")
                .into_iter()
                .filter_map(|row| row.into_iter().next())
                .collect();
            records.rubrics.insert(front.id.clone(), checks);
        }
    }
    Ok(())
}

fn action(front: &Front, sections: &Sections) -> Result<CorrectiveAction, String> {
    let done_on = sections
        .table("Actions")
        .iter()
        .filter(|row| row.len() >= 5 && row[3] == "done")
        .filter_map(|row| date(&row[4]).ok())
        .collect();
    let checked_on = sections
        .table("Effectiveness Check")
        .iter()
        .filter(|row| row.len() >= 3)
        .map(|row| date(&row[2]))
        .collect::<Result<_, _>>()?;
    Ok(CorrectiveAction {
        id: front.id.clone(),
        stage: front.stage.clone().unwrap_or_default(),
        sources: sections
            .table("Sources")
            .into_iter()
            .filter(|row| row.len() >= 2)
            .map(|row| (row[0].clone(), row[1].clone()))
            .collect(),
        addresses: sections.targets("addresses"),
        done_on,
        checked_on,
    })
}

fn plan(front: &Front, sections: &Sections) -> Result<Plan, String> {
    let next_review = front.next_review.as_deref().map(date).transpose()?;
    Ok(Plan {
        id: front.id.clone(),
        cadence: front.review_cadence.clone(),
        next_review,
        criteria: sections.list("Criteria"),
        covers: sections.targets("covers_record"),
        reviewer_role: sections.targets("reviewer_role").into_iter().next(),
        rubrics: sections.targets("assessed_against"),
    })
}

fn result(front: &Front, sections: &Sections) -> Result<ReviewResult, String> {
    let reviewed_on = front
        .reviewed_on
        .as_deref()
        .ok_or("no reviewed_on")
        .map_err(str::to_owned)
        .and_then(date)?;
    let outcome = match front.outcome.as_deref() {
        Some("meets") => Outcome::Meets,
        Some("gaps-found") => Outcome::GapsFound,
        Some("not-assessed") => Outcome::NotAssessed,
        other => return Err(format!("unknown outcome {other:?}")),
    };
    Ok(ReviewResult {
        id: front.id.clone(),
        reviewed_on,
        outcome,
        reviews: sections.targets("reviews"),
        reviewer_role: sections.targets("reviewer_role").into_iter().next(),
        plan: sections.targets("follows_review_plan").into_iter().next(),
        scores: sections
            .table("Scores")
            .into_iter()
            .filter(|row| row.len() >= 2)
            .map(|row| Score {
                met: row[1] == "met",
                check: row[0].clone(),
            })
            .collect(),
        findings: sections
            .table("Findings")
            .into_iter()
            .filter(|row| row.len() >= 4)
            .map(|row| Finding {
                id: row[0].clone(),
                disposition: row[3].clone(),
            })
            .collect(),
    })
}

/// A calendar date written `YYYY-MM-DD`, with two-digit month and day.
pub(super) fn date(text: &str) -> Result<NaiveDate, String> {
    let bad = || format!("`{text}` is not a date: use YYYY-MM-DD");
    if text.len() != 10 {
        return Err(bad());
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| bad())
}

/// The `## ` sections of a body.
pub(super) struct Sections<'a> {
    sections: Vec<(&'a str, Vec<&'a str>)>,
}

impl<'a> Sections<'a> {
    pub(super) fn new(body: &'a str) -> Self {
        let mut sections: Vec<(&str, Vec<&str>)> = Vec::new();
        for line in body.lines() {
            if let Some(name) = line.strip_prefix("## ") {
                sections.push((name.trim(), Vec::new()));
            } else if let Some((_, lines)) = sections.last_mut() {
                lines.push(line);
            }
        }
        Self { sections }
    }

    fn lines(&self, name: &str) -> &[&'a str] {
        self.sections
            .iter()
            .find(|(heading, _)| *heading == name)
            .map_or(&[], |(_, lines)| lines.as_slice())
    }

    fn list(&self, name: &str) -> Vec<String> {
        self.lines(name)
            .iter()
            .filter_map(|line| line.strip_prefix("- "))
            .map(|item| item.trim().to_owned())
            .collect()
    }

    /// The header cells of the first table of a section.
    pub(super) fn header(&self, name: &str) -> Vec<String> {
        self.lines(name)
            .iter()
            .find(|line| line.starts_with('|'))
            .map(|line| crate::review::cells(line))
            .unwrap_or_default()
    }

    /// The data rows of the first table of a section, cells trimmed.
    pub(super) fn table(&self, name: &str) -> Vec<Vec<String>> {
        self.lines(name)
            .iter()
            .filter(|line| line.starts_with('|'))
            .map(|line| crate::review::cells(line))
            .filter(|row| !row[0].starts_with('-'))
            .skip(1)
            .collect()
    }

    /// The last path segment of each Relationships target with this verb.
    fn targets(&self, verb: &str) -> Vec<String> {
        self.table("Relationships")
            .into_iter()
            .filter(|row| row.len() >= 3 && row[1] == verb)
            .filter_map(|row| row[2].rsplit('/').next().map(str::to_owned))
            .collect()
    }
}

/// The text after the frontmatter `yaml`, which is a slice of `text`.
fn body_after<'a>(text: &'a str, yaml: &str) -> &'a str {
    let end = (yaml.as_ptr() as usize - text.as_ptr() as usize) + yaml.len();
    &text[end..]
}
