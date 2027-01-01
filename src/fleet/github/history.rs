// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Closed department history projections. The department selects source subjects.
//! The transport revalidates that selection before reading a credential.
use super::changes::repository_parts;
use crate::retro::department::{PR_DETAILS, PR_FILES, PR_REVIEWS, PR_TIMELINE, RAW_CONTENT};
use crate::source::operation::Port;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug)]
pub(crate) enum History<'a> {
    Pulls {
        closed: bool,
        after: Option<&'a str>,
    },
    Pull(u64),
    Commits {
        branch: &'a str,
        since: &'a str,
    },
    Checks(&'a str),
    Department(Department<'a>),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Department<'a> {
    path: &'a str,
    projection: &'a str,
}

pub(super) fn revision(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.bytes().all(|b| b.is_ascii_hexdigit())
}

impl<'a> History<'a> {
    pub(super) fn port(self) -> Port {
        match self {
            Self::Pulls { .. } => Port::HistoryPulls,
            Self::Pull(_) => Port::HistoryPull,
            Self::Commits { .. } | Self::Checks(_) => Port::HistoryCommits,
            Self::Department(_) => Port::HistoryDepartment,
        }
    }
    pub(super) fn path(self, page: usize) -> Result<String, String> {
        match self {
            Self::Pulls { .. } => Ok("graphql".into()),
            Self::Pull(n) if n > 0 => Ok(format!("pulls/{n}")),
            Self::Commits { branch, since } if !branch.is_empty() && !since.is_empty() => {
                Ok(format!("commits?per_page=100&page={page}"))
            }
            Self::Checks(sha) if revision(sha) => {
                Ok(format!("commits/{sha}/check-runs?per_page=100&page={page}"))
            }
            Self::Department(d) => Ok(d.path.into()),
            _ => Err("invalid history subject".into()),
        }
    }
    pub(super) fn raw(self) -> bool {
        matches!(self,Self::Department(d) if d.projection==RAW_CONTENT)
    }
    pub(crate) fn department(
        endpoint: &'a str,
        projection: &'a str,
    ) -> Result<(&'a str, Self), String> {
        let rest = endpoint
            .strip_prefix("repos/")
            .ok_or("invalid repository")?;
        let (owner, rest_path) = rest.split_once('/').ok_or("missing owner")?;
        let (name, path) = rest_path.split_once('/').ok_or("missing repository")?;
        let repo = &rest[..owner.len() + 1 + name.len()];
        repository_parts(repo)?;
        let (base, query) = path.split_once('?').unwrap_or((path, ""));
        let parts = base.split('/').collect::<Vec<_>>();
        let page = query
            .strip_prefix("per_page=100&page=")
            .and_then(|s| s.parse::<usize>().ok())
            .is_some_and(|n| (1..=crate::retro::sources::PAGE_LIMIT).contains(&n));
        let number = |s: &str| s.parse::<u64>().is_ok_and(|n| n > 0);
        let valid = match (parts.as_slice(), projection) {
            (["pulls", n], PR_DETAILS) => number(n) && query.is_empty(),
            (["pulls", n, "reviews"], PR_REVIEWS)
            | (["issues", n, "timeline"], PR_TIMELINE)
            | (["pulls", n, "files"], PR_FILES) => number(n) && page,
            (["compare", range], "compare") => {
                query.is_empty() && range.strip_suffix("...HEAD").is_some_and(revision)
            }
            (["contents", "Cargo.lock"], RAW_CONTENT) if query.is_empty() => true,
            (["contents", files @ ..], RAW_CONTENT) => {
                matches!(files.last(), Some(&"Cargo.lock" | &"Cargo.toml"))
                    && files.iter().all(|part| {
                        !matches!(*part, "" | "." | "..")
                            && part
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    })
                    && query.strip_prefix("ref=").is_some_and(revision)
            }
            _ => false,
        };
        if !valid {
            return Err("undeclared department GitHub projection".into());
        }
        Ok((repo, Self::Department(Department { path, projection })))
    }

    pub(super) fn project(self, row: Value) -> Result<Value, String> {
        let Self::Department(d) = self else {
            return Ok(row);
        };
        let count = |v: &Value| v.as_array().map(Vec::len).ok_or("missing review metadata");
        match d.projection {
            "compare" => Ok(json!({"status":row["status"]})),
            PR_DETAILS => Ok(
                json!({"base_sha":row["base"]["sha"],"head_sha":row["head"]["sha"],
                "requested_reviewers":count(&row["requested_reviewers"])?,"requested_teams":count(&row["requested_teams"])?}),
            ),
            shape => {
                let rows = row.as_array().ok_or("missing history page")?;
                if rows.len() > 100 {
                    return Err("oversized history page".into());
                }
                Ok(Value::Array(rows.iter().map(|r|match shape{
                    PR_REVIEWS=>json!({"id":r["id"],"state":r["state"],"submitted_at":r["submitted_at"]}),
                    PR_TIMELINE=>json!({"id":r["id"],"event":r["event"],"created_at":r["created_at"]}),
                    _=>json!({"filename":r["filename"],"status":r["status"]}),
                }).collect()))
            }
        }
    }
}
