// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One scope (FR-055): the ordered initiative, project and ticket references a program or a lane
//! covers, with an optional description and who set it when. A program keeps its scope in its
//! scope file; a lane keeps its scope in the relay.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ix_trace_rs::implements;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Error, FocusSelection, Issue, ProjectId, WorkspaceSnapshot};

/// Most candidates an unknown or ambiguous reference error lists.
const MAX_CANDIDATES: usize = 10;

/// What one scope reference names.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ScopeRefKind {
    /// A Linear initiative, by UUID.
    Initiative,
    /// A Linear project, by UUID.
    Project,
    /// A tracker ticket, by identifier such as `QSL-123`.
    Ticket,
}

impl ScopeRefKind {
    /// The wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initiative => "initiative",
            Self::Project => "project",
            Self::Ticket => "ticket",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "initiative" => Some(Self::Initiative),
            "project" => Some(Self::Project),
            "ticket" | "issue" => Some(Self::Ticket),
            _ => None,
        }
    }
}

/// One resolved reference: a stable id and the name it had when it was set.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeRef {
    /// What `id` names.
    pub kind: ScopeRefKind,
    /// The initiative or project UUID, or the ticket identifier.
    pub id: String,
    /// The name or ticket title when the reference was resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl ScopeRef {
    /// `kind:id`, the form `scope set` accepts back.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}:{}", self.kind.as_str(), self.id)
    }

    fn same(&self, other: &Self) -> bool {
        self.kind == other.kind && self.id.eq_ignore_ascii_case(&other.id)
    }
}

impl fmt::Display for ScopeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.label {
            Some(label) => write!(f, "{} ({label})", self.key()),
            None => f.write_str(&self.key()),
        }
    }
}

/// What a program or a lane covers.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// Optional plain-language description of the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The address or name of who set the scope.
    pub set_by: String,
    /// When the scope was set, RFC 3339 UTC.
    pub set_at: String,
    /// The references in order; the first ticket reference is the current ticket.
    #[serde(default)]
    pub refs: Vec<ScopeRef>,
}

impl Scope {
    /// A scope set now by `set_by`.
    #[must_use]
    pub fn new(refs: Vec<ScopeRef>, description: Option<String>, set_by: &str) -> Self {
        Self {
            description: description.filter(|text| !text.trim().is_empty()),
            set_by: set_by.to_owned(),
            set_at: rfc3339(now_ms()),
            refs,
        }
    }

    /// The ticket identifiers among the references, in order.
    #[must_use]
    pub fn tickets(&self) -> Vec<String> {
        self.refs
            .iter()
            .filter(|r| r.kind == ScopeRefKind::Ticket)
            .map(|r| r.id.clone())
            .collect()
    }

    /// The first ticket reference: the lane's current ticket.
    #[must_use]
    #[implements("FR-055-AC-6")]
    pub fn current(&self) -> Option<&str> {
        self.refs
            .iter()
            .find(|r| r.kind == ScopeRefKind::Ticket)
            .map(|r| r.id.as_str())
    }

    /// The projects the scope covers: its project references and the projects of its initiative
    /// references that the snapshot holds.
    #[must_use]
    #[implements("FR-055-AC-4")]
    pub fn project_ids(&self, snapshot: &WorkspaceSnapshot) -> BTreeSet<ProjectId> {
        let mut ids = BTreeSet::new();
        for reference in &self.refs {
            match reference.kind {
                ScopeRefKind::Project => {
                    ids.insert(ProjectId(reference.id.clone()));
                }
                ScopeRefKind::Initiative => ids.extend(
                    snapshot
                        .projects
                        .iter()
                        .filter(|p| p.initiatives.iter().any(|i| i.id == reference.id))
                        .map(|p| p.id.clone()),
                ),
                ScopeRefKind::Ticket => {}
            }
        }
        ids
    }

    /// Whether the ticket `identifier` is in scope: a ticket reference names it or one of its
    /// ancestors, or its project is a project of the scope.
    #[must_use]
    #[implements("FR-055-AC-4")]
    pub fn contains(&self, snapshot: &WorkspaceSnapshot, identifier: &str) -> bool {
        let wanted = identifier.to_ascii_uppercase();
        self.tickets().iter().any(|t| t.eq_ignore_ascii_case(&wanted))
            || self.members(snapshot).contains(&wanted)
    }

    /// The upper-case identifiers of every snapshot ticket in scope, as [`Scope::contains`]
    /// decides, computed in one pass.
    #[must_use]
    #[implements("FR-055-AC-4")]
    pub fn members(&self, snapshot: &WorkspaceSnapshot) -> BTreeSet<String> {
        let tickets: BTreeSet<String> = self
            .tickets()
            .iter()
            .map(|t| t.to_ascii_uppercase())
            .collect();
        let projects = self.project_ids(snapshot);
        let by_id: BTreeMap<_, &Issue> = snapshot.issues.iter().map(|i| (&i.id, i)).collect();
        let mut members = BTreeSet::new();
        for issue in &snapshot.issues {
            let upper = issue.identifier.to_ascii_uppercase();
            let mut inside = tickets.contains(&upper)
                || issue.project_id.as_ref().is_some_and(|p| projects.contains(p));
            let mut seen = BTreeSet::new();
            let mut parent = issue.parent_id.as_ref();
            while !inside && let Some(id) = parent {
                if !seen.insert(id) {
                    break;
                }
                let Some(found) = by_id.get(id) else { break };
                inside = tickets.contains(&found.identifier.to_ascii_uppercase());
                parent = found.parent_id.as_ref();
            }
            if inside {
                members.insert(upper);
            }
        }
        members
    }

    /// The project and initiative references this scope shares with `other`.
    #[must_use]
    #[implements("FR-055-AC-7")]
    pub fn shared_refs(&self, other: &Self) -> Vec<ScopeRef> {
        self.refs
            .iter()
            .filter(|r| r.kind != ScopeRefKind::Ticket)
            .filter(|r| other.refs.iter().any(|o| o.same(r)))
            .cloned()
            .collect()
    }

    /// The report selection the scope stands for.
    #[must_use]
    #[implements("FR-055-AC-5")]
    pub fn selection(&self) -> FocusSelection {
        let ids = |kind| {
            self.refs
                .iter()
                .filter(|r| r.kind == kind)
                .map(|r| r.id.clone())
                .collect()
        };
        FocusSelection {
            initiatives: ids(ScopeRefKind::Initiative),
            projects: ids(ScopeRefKind::Project),
            milestones: Vec::new(),
            issues: ids(ScopeRefKind::Ticket),
        }
    }
}

/// Whether `text` has the shape of a ticket identifier, such as `QSL-123`.
#[must_use]
pub fn is_ticket_identifier(text: &str) -> bool {
    let Some((key, number)) = text.rsplit_once('-') else {
        return false;
    };
    key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && key.chars().all(|c| c.is_ascii_alphanumeric())
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
}

/// One initiative or project a name may match.
struct Candidate {
    reference: ScopeRef,
    aliases: Vec<String>,
}

fn candidates(snapshot: &WorkspaceSnapshot, kinds: &[ScopeRefKind]) -> Vec<Candidate> {
    let mut found = Vec::new();
    if kinds.contains(&ScopeRefKind::Initiative) {
        let mut seen = BTreeSet::new();
        for initiative in snapshot.projects.iter().flat_map(|p| &p.initiatives) {
            if seen.insert(initiative.id.clone()) {
                found.push(Candidate {
                    reference: ScopeRef {
                        kind: ScopeRefKind::Initiative,
                        id: initiative.id.clone(),
                        label: Some(initiative.name.clone()),
                    },
                    aliases: vec![
                        initiative.id.clone(),
                        initiative.identifier.clone(),
                        initiative.name.clone(),
                    ],
                });
            }
        }
    }
    if kinds.contains(&ScopeRefKind::Project) {
        for project in &snapshot.projects {
            let mut aliases = vec![project.id.0.clone(), project.name.clone()];
            aliases.extend(project.identifier.clone());
            found.push(Candidate {
                reference: ScopeRef {
                    kind: ScopeRefKind::Project,
                    id: project.id.0.clone(),
                    label: Some(project.name.clone()),
                },
                aliases,
            });
        }
    }
    found
}

fn listed(references: impl IntoIterator<Item = ScopeRef>) -> String {
    let all: Vec<String> = references.into_iter().map(|r| r.to_string()).collect();
    if all.is_empty() {
        return "none".to_owned();
    }
    let mut shown = all.iter().take(MAX_CANDIDATES).cloned().collect::<Vec<_>>();
    if all.len() > MAX_CANDIDATES {
        shown.push(format!("and {} more", all.len() - MAX_CANDIDATES));
    }
    shown.join("; ")
}

/// Resolves one input to a reference. `kind:value` fixes the kind; a bare ticket identifier is a
/// ticket; any other bare value is an exact initiative or project UUID, identifier or name,
/// ignoring case.
///
/// # Errors
///
/// [`Error::ScopeRef`] for an unknown or ambiguous value, listing the candidates.
#[implements("FR-055-AC-2")]
pub fn resolve_ref(snapshot: &WorkspaceSnapshot, input: &str) -> Result<ScopeRef, Error> {
    let input = input.trim();
    let (kinds, value) = match input.split_once(':') {
        Some((kind, value)) if ScopeRefKind::parse(kind).is_some() => {
            (vec![ScopeRefKind::parse(kind).unwrap_or(ScopeRefKind::Ticket)], value.trim())
        }
        _ if is_ticket_identifier(input) => (vec![ScopeRefKind::Ticket], input),
        _ => (vec![ScopeRefKind::Initiative, ScopeRefKind::Project], input),
    };
    if value.is_empty() {
        return Err(Error::ScopeRef {
            message: format!("{input:?} names nothing"),
        });
    }
    if kinds == [ScopeRefKind::Ticket] {
        let issue = snapshot
            .issues
            .iter()
            .find(|i| i.identifier.eq_ignore_ascii_case(value) || i.id.0 == value);
        if issue.is_none() && !is_ticket_identifier(value) {
            return Err(Error::ScopeRef {
                message: format!("ticket {value:?} is not a ticket identifier"),
            });
        }
        return Ok(ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: issue.map_or_else(|| value.to_ascii_uppercase(), |i| i.identifier.clone()),
            label: issue.map(|i| i.title.clone()),
        });
    }
    let all = candidates(snapshot, &kinds);
    let mut exact: Vec<ScopeRef> = Vec::new();
    for candidate in &all {
        if candidate.aliases.iter().any(|a| a.eq_ignore_ascii_case(value))
            && !exact.iter().any(|r| r.same(&candidate.reference))
        {
            exact.push(candidate.reference.clone());
        }
    }
    match exact.len() {
        1 => Ok(exact.remove(0)),
        0 => {
            let needle = value.to_lowercase();
            let near = all
                .iter()
                .filter(|c| c.aliases.iter().any(|a| a.to_lowercase().contains(&needle)))
                .map(|c| c.reference.clone());
            Err(Error::ScopeRef {
                message: format!(
                    "{input:?} matches no initiative, project or ticket exactly; candidates: {}",
                    listed(near)
                ),
            })
        }
        _ => Err(Error::ScopeRef {
            message: format!(
                "{input:?} is ambiguous; name one with kind:id from: {}",
                listed(exact)
            ),
        }),
    }
}

/// Resolves every input in order, refusing a reference named twice.
///
/// # Errors
///
/// No input, an unresolvable input, or a duplicate reference.
#[implements("FR-055-AC-2")]
pub fn resolve_refs(snapshot: &WorkspaceSnapshot, inputs: &[String]) -> Result<Vec<ScopeRef>, Error> {
    if inputs.is_empty() {
        return Err(Error::ScopeRef {
            message: "a scope needs at least one initiative, project or ticket".to_owned(),
        });
    }
    let mut refs: Vec<ScopeRef> = Vec::new();
    for input in inputs {
        let reference = resolve_ref(snapshot, input)?;
        if refs.iter().any(|r| r.same(&reference)) {
            return Err(Error::ScopeRef {
                message: format!("{reference} is named twice"),
            });
        }
        refs.push(reference);
    }
    Ok(refs)
}

/// The projects named by selectors: `initiative:<id>` gives the initiative's projects,
/// `project:<id>` the project, and any other value a project UUID, identifier or exact name.
/// Returns the project ids and the selectors that matched nothing.
#[must_use]
#[implements("FR-055-AC-4")]
pub fn expand_selectors(
    snapshot: &WorkspaceSnapshot,
    selectors: &[String],
) -> (BTreeSet<ProjectId>, Vec<String>) {
    let mut ids = BTreeSet::new();
    let mut missing = Vec::new();
    for selector in selectors {
        let found: Vec<ProjectId> = match selector.split_once(':') {
            Some(("initiative", id)) => snapshot
                .projects
                .iter()
                .filter(|p| p.initiatives.iter().any(|i| i.id == id))
                .map(|p| p.id.clone())
                .collect(),
            Some(("project", id)) => snapshot
                .projects
                .iter()
                .filter(|p| p.id.0 == id)
                .map(|p| p.id.clone())
                .collect(),
            _ => snapshot
                .projects
                .iter()
                .filter(|p| {
                    p.id.0 == *selector
                        || p.name.eq_ignore_ascii_case(selector)
                        || p.identifier
                            .as_deref()
                            .is_some_and(|i| i.eq_ignore_ascii_case(selector))
                })
                .map(|p| p.id.clone())
                .collect(),
        };
        if found.is_empty() {
            missing.push(selector.clone());
        }
        ids.extend(found);
    }
    (ids, missing)
}

/// Unix milliseconds now.
#[must_use]
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// RFC 3339 UTC text of Unix milliseconds.
#[must_use]
pub fn rfc3339(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Unix milliseconds of RFC 3339 text, or zero when it does not parse.
#[must_use]
pub fn parse_rfc3339_ms(text: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(text).map_or(0, |t| t.timestamp_millis())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Project;
    use ix_trace_rs::trace;

    fn project(id: &str, name: &str, initiative: Option<(&str, &str)>) -> Project {
        let initiatives: Vec<_> = initiative
            .map(|(id, name)| serde_json::json!({"id": id, "identifier": "", "name": name}))
            .into_iter()
            .collect();
        serde_json::from_value(serde_json::json!({
            "id": id, "identifier": null, "name": name, "updated_at": null, "description": "",
            "content": null, "status": "Started", "priority": 0, "sort_order": 0.0,
            "target_date": null, "team_keys": [], "milestones": [], "initiatives": initiatives,
        }))
        .unwrap()
    }

    fn issue(identifier: &str, project: Option<&str>, parent: Option<&str>) -> Issue {
        serde_json::from_value(serde_json::json!({
            "id": format!("id-{identifier}"), "identifier": identifier,
            "title": format!("title {identifier}"), "description": null, "state": "Todo",
            "state_name": "Todo", "state_type": "unstarted",
            "parent_id": parent.map(|p| format!("id-{p}")), "team_key": "QSL",
            "assignee_id": null, "assignee_name": null, "project_id": project,
            "project_milestone_id": null, "priority": 0.0, "sort_order": 0.0, "blocked_by": [],
            "created_at": null, "updated_at": null, "attachment_urls": [],
            "attachments_complete": true,
        }))
        .unwrap()
    }

    fn snapshot() -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            projects: vec![
                project("p-1", "Parser", Some(("i-1", "Language"))),
                project("p-2", "Checker", Some(("i-1", "Language"))),
                project("p-3", "Language", None),
                project("p-4", "Docs", None),
            ],
            issues: vec![
                issue("QSL-1", Some("p-1"), None),
                issue("QSL-2", Some("p-4"), None),
                issue("QSL-3", None, Some("QSL-2")),
            ],
            fetched_at: 0,
        }
    }

    #[test]
    #[trace("FR-055-AC-2")]
    fn names_resolve_exactly_and_tickets_pass_through() {
        let snapshot = snapshot();
        let refs = resolve_refs(
            &snapshot,
            &["parser".into(), "QSL-1".into(), "QSL-999".into(), "initiative:Language".into()],
        )
        .unwrap();
        assert_eq!(refs[0].key(), "project:p-1");
        assert_eq!(refs[0].label.as_deref(), Some("Parser"));
        assert_eq!(refs[1].label.as_deref(), Some("title QSL-1"));
        assert_eq!(refs[2].key(), "ticket:QSL-999");
        assert_eq!(refs[3].key(), "initiative:i-1");
    }

    #[test]
    #[trace("FR-055-AC-2")]
    fn ambiguous_and_unknown_names_list_candidates() {
        let snapshot = snapshot();
        let error = resolve_ref(&snapshot, "Language").unwrap_err().to_string();
        assert!(error.contains("ambiguous") && error.contains("initiative:i-1"), "{error}");
        assert!(error.contains("project:p-3"), "{error}");
        let error = resolve_ref(&snapshot, "Pars").unwrap_err().to_string();
        assert!(error.contains("project:p-1 (Parser)"), "{error}");
        let error = resolve_refs(&snapshot, &["Docs".into(), "project:p-4".into()]).unwrap_err();
        assert!(error.to_string().contains("named twice"), "{error}");
    }

    #[test]
    #[trace("FR-055-AC-4", "FR-055-AC-6", "FR-055-AC-7")]
    fn membership_current_ticket_and_overlap() {
        let snapshot = snapshot();
        let lane = Scope::new(
            resolve_refs(&snapshot, &["initiative:i-1".into(), "QSL-2".into()]).unwrap(),
            None,
            "h:w:t",
        );
        assert!(lane.contains(&snapshot, "QSL-1"), "initiative project member");
        assert!(lane.contains(&snapshot, "qsl-2"), "explicit ticket");
        assert!(lane.contains(&snapshot, "QSL-3"), "descendant of a ticket ref");
        assert!(!lane.contains(&snapshot, "QSL-404"));
        assert_eq!(lane.current(), Some("QSL-2"));
        let other = Scope::new(
            resolve_refs(&snapshot, &["Docs".into(), "initiative:i-1".into()]).unwrap(),
            None,
            "h:w:u",
        );
        assert_eq!(lane.shared_refs(&other)[0].key(), "initiative:i-1");
        assert_eq!(lane.shared_refs(&other).len(), 1);
        assert_eq!(parse_rfc3339_ms(&rfc3339(1_700_000_000_000)), 1_700_000_000_000);
    }
}
