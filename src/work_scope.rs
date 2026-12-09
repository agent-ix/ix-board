// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One scope (FR-055): the ordered initiative, project and ticket references a program or a lane
//! covers, with an optional description and who set it when. A program keeps its scope in its
//! document in the relay; a lane keeps its scope in the relay too.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ix_trace_rs::implements;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Error, Issue, ProjectId, ScopeSelectors, WorkspaceSnapshot};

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
    #[serde(default)]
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

/// How old a snapshot may be for a membership decision; an older one leaves it unresolved.
pub const MEMBERSHIP_MAX_AGE_SECONDS: i64 = 3600;

/// A membership decision against a snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Membership {
    /// The ticket is in scope.
    Inside,
    /// The ticket is in a fresh snapshot and outside the scope.
    Outside,
    /// The ticket is missing from the snapshot, or the snapshot is missing or too old.
    Unresolved,
}

/// What the membership rule reads about one ticket: its identifier, the identifiers of its
/// ancestors, its project and that project's initiatives.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TicketFacts {
    /// Ticket identifier, such as `QSL-12`.
    pub identifier: String,
    /// Identifiers of the ticket's ancestors, nearest first.
    #[serde(default)]
    pub ancestors: Vec<String>,
    /// The ticket's project UUID.
    #[serde(default)]
    pub project: Option<String>,
    /// The UUIDs of the initiatives that hold the ticket's project.
    #[serde(default)]
    pub initiatives: Vec<String>,
}

impl TicketFacts {
    /// The facts of `issue` as `snapshot` records them; ancestry ends at a parent the snapshot
    /// does not hold or at a cycle.
    #[must_use]
    pub fn of(snapshot: &WorkspaceSnapshot, issue: &Issue) -> Self {
        let by_id: BTreeMap<_, &Issue> = snapshot.issues.iter().map(|i| (&i.id, i)).collect();
        let mut ancestors = Vec::new();
        let mut seen = BTreeSet::new();
        let mut parent = issue.parent_id.as_ref();
        while let Some(id) = parent {
            if !seen.insert(id) {
                break;
            }
            let Some(found) = by_id.get(id) else { break };
            ancestors.push(found.identifier.clone());
            parent = found.parent_id.as_ref();
        }
        let initiatives = issue
            .project_id
            .as_ref()
            .and_then(|project| snapshot.projects.iter().find(|p| &p.id == project))
            .map(|project| project.initiatives.iter().map(|i| i.id.clone()).collect())
            .unwrap_or_default();
        Self {
            identifier: issue.identifier.clone(),
            ancestors,
            project: issue.project_id.as_ref().map(|p| p.0.clone()),
            initiatives,
        }
    }
}

/// What a program or a lane covers: the JSON shape of the relay's `LaneScope`.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// The references in order; the first ticket reference is the current ticket.
    pub refs: Vec<ScopeRef>,
    /// Optional plain-language description of the work.
    #[serde(default)]
    pub description: Option<String>,
    /// The address or name of who set the scope.
    pub set_by: String,
    /// When the scope was set, Unix milliseconds.
    pub set_at_ms: i64,
}

impl From<relay_core::ScopeRefKind> for ScopeRefKind {
    fn from(kind: relay_core::ScopeRefKind) -> Self {
        match kind {
            relay_core::ScopeRefKind::Initiative => Self::Initiative,
            relay_core::ScopeRefKind::Project => Self::Project,
            relay_core::ScopeRefKind::Ticket => Self::Ticket,
        }
    }
}

impl From<ScopeRefKind> for relay_core::ScopeRefKind {
    fn from(kind: ScopeRefKind) -> Self {
        match kind {
            ScopeRefKind::Initiative => Self::Initiative,
            ScopeRefKind::Project => Self::Project,
            ScopeRefKind::Ticket => Self::Ticket,
        }
    }
}

impl From<relay_core::LaneScope> for Scope {
    fn from(scope: relay_core::LaneScope) -> Self {
        Self {
            refs: scope
                .refs
                .into_iter()
                .map(|r| ScopeRef {
                    kind: r.kind.into(),
                    id: r.id,
                    label: r.label,
                })
                .collect(),
            description: scope.description,
            set_by: scope.set_by,
            set_at_ms: scope.set_at_ms,
        }
    }
}

impl From<&Scope> for relay_core::LaneScope {
    fn from(scope: &Scope) -> Self {
        Self {
            refs: scope
                .refs
                .iter()
                .map(|r| relay_core::ScopeRef {
                    kind: r.kind.into(),
                    id: r.id.clone(),
                    label: r.label.clone(),
                })
                .collect(),
            description: scope.description.clone(),
            set_by: scope.set_by.clone(),
            set_at_ms: scope.set_at_ms,
        }
    }
}

/// The description a `scope set` or `fleet assign` writes: without `--description` (`edit` is
/// `None`) the current scope's description is kept; `--description ""` clears it; any other
/// text replaces it.
#[must_use]
#[implements("FR-055-AC-23")]
pub fn edited_description(edit: Option<String>, current: Option<&Scope>) -> Option<String> {
    match edit {
        None => current.and_then(|scope| scope.description.clone()),
        Some(text) if text.trim().is_empty() => None,
        Some(text) => Some(text),
    }
}

impl Scope {
    /// A scope set now by `set_by`.
    #[must_use]
    pub fn new(refs: Vec<ScopeRef>, description: Option<String>, set_by: &str) -> Self {
        Self {
            description: description.filter(|text| !text.trim().is_empty()),
            set_by: set_by.to_owned(),
            set_at_ms: now_ms(),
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
        let facts = snapshot
            .issues
            .iter()
            .find(|issue| issue.identifier.eq_ignore_ascii_case(identifier))
            .map_or_else(
                || TicketFacts {
                    identifier: identifier.to_owned(),
                    ..TicketFacts::default()
                },
                |issue| TicketFacts::of(snapshot, issue),
            );
        self.admits(&facts)
    }

    /// Whether `identifier` is in scope when it must be decided against `snapshot` at `now_ms`:
    /// an explicit ticket reference decides alone; otherwise a ticket absent from the snapshot,
    /// or a snapshot older than [`MEMBERSHIP_MAX_AGE_SECONDS`] or missing, is
    /// [`Membership::Unresolved`], never outside (FR-037-AC-6).
    #[must_use]
    #[implements("FR-055-AC-7", "FR-037-AC-6")]
    pub fn membership(
        &self,
        snapshot: Option<&WorkspaceSnapshot>,
        now_ms: i64,
        identifier: &str,
    ) -> Membership {
        if self
            .tickets()
            .iter()
            .any(|ticket| ticket.eq_ignore_ascii_case(identifier))
        {
            return Membership::Inside;
        }
        let Some(snapshot) = snapshot
            .filter(|snapshot| now_ms / 1000 - snapshot.fetched_at <= MEMBERSHIP_MAX_AGE_SECONDS)
        else {
            return Membership::Unresolved;
        };
        let Some(issue) = snapshot
            .issues
            .iter()
            .find(|issue| issue.identifier.eq_ignore_ascii_case(identifier))
        else {
            return Membership::Unresolved;
        };
        if self.admits(&TicketFacts::of(snapshot, issue)) {
            Membership::Inside
        } else {
            Membership::Outside
        }
    }

    /// The membership rule over a ticket's facts: a ticket reference names the ticket or one of
    /// its ancestors, a project reference is its project, or an initiative reference holds its
    /// project.
    #[must_use]
    #[implements("FR-055-AC-4", "FR-033-AC-17")]
    pub fn admits(&self, facts: &TicketFacts) -> bool {
        self.refs.iter().any(|reference| {
            let id = reference.id.as_str();
            match reference.kind {
                ScopeRefKind::Ticket => std::iter::once(&facts.identifier)
                    .chain(&facts.ancestors)
                    .any(|ticket| ticket.eq_ignore_ascii_case(id)),
                ScopeRefKind::Project => facts.project.as_deref() == Some(id),
                ScopeRefKind::Initiative => facts.initiatives.iter().any(|i| i == id),
            }
        })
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
                || issue
                    .project_id
                    .as_ref()
                    .is_some_and(|p| projects.contains(p));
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
    pub fn selection(&self) -> ScopeSelectors {
        let ids = |kind| {
            self.refs
                .iter()
                .filter(|r| r.kind == kind)
                .map(|r| r.id.clone())
                .collect()
        };
        ScopeSelectors {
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
    relay_core::scope::is_ticket_id(&text.to_ascii_uppercase())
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
        Some((kind, value)) if ScopeRefKind::parse(kind).is_some() => (
            vec![ScopeRefKind::parse(kind).unwrap_or(ScopeRefKind::Ticket)],
            value.trim(),
        ),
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
        if candidate
            .aliases
            .iter()
            .any(|a| a.eq_ignore_ascii_case(value))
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
            Err(Error::UnresolvedScopeRef(Box::new(Unresolved {
                error: UnresolvedKind::Unknown,
                input: input.to_owned(),
                candidates: near.take(MAX_CANDIDATES).collect(),
            })))
        }
        _ => Err(Error::UnresolvedScopeRef(Box::new(Unresolved {
            error: UnresolvedKind::Ambiguous,
            input: input.to_owned(),
            candidates: exact.into_iter().take(MAX_CANDIDATES).collect(),
        }))),
    }
}

/// Most candidates an unknown or ambiguous reference lists.
const MAX_CANDIDATES: usize = 10;

/// Why a name did not resolve to one reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnresolvedKind {
    /// Nothing matches exactly.
    Unknown,
    /// More than one initiative or project matches exactly.
    Ambiguous,
}

/// A name that did not resolve, with the references it may have meant.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Unresolved {
    /// `unknown` or `ambiguous`.
    pub error: UnresolvedKind,
    /// The name as given.
    pub input: String,
    /// Near or exact matches, at most ten.
    pub candidates: Vec<ScopeRef>,
}

impl std::fmt::Display for Unresolved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let listed = if self.candidates.is_empty() {
            "none".to_owned()
        } else {
            self.candidates
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        };
        match self.error {
            UnresolvedKind::Unknown => write!(
                f,
                "{:?} matches no initiative, project or ticket exactly; candidates: {listed}",
                self.input
            ),
            UnresolvedKind::Ambiguous => write!(
                f,
                "{:?} is ambiguous; name one with kind:id from: {listed}",
                self.input
            ),
        }
    }
}

/// Resolves every input in order, refusing a reference named twice.
///
/// # Errors
///
/// No input, an unresolvable input, or a duplicate reference.
#[implements("FR-055-AC-2")]
pub fn resolve_refs(
    snapshot: &WorkspaceSnapshot,
    inputs: &[String],
) -> Result<Vec<ScopeRef>, Error> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Project;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-055-AC-23")]
    fn scope_set_keeps_the_description_without_one_clears_on_empty_and_replaces_otherwise() {
        let current = Scope::new(Vec::new(), Some("old".to_owned()), "x");
        assert_eq!(
            edited_description(None, Some(&current)).as_deref(),
            Some("old")
        );
        assert_eq!(edited_description(None, None), None);
        assert_eq!(
            edited_description(Some(String::new()), Some(&current)),
            None
        );
        assert_eq!(
            edited_description(Some("  ".to_owned()), Some(&current)),
            None
        );
        assert_eq!(
            edited_description(Some("new".to_owned()), Some(&current)).as_deref(),
            Some("new")
        );
    }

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
            &[
                "parser".into(),
                "QSL-1".into(),
                "QSL-999".into(),
                "initiative:Language".into(),
            ],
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
        assert!(
            error.contains("ambiguous") && error.contains("initiative:i-1"),
            "{error}"
        );
        assert!(error.contains("project:p-3"), "{error}");
        let error = resolve_ref(&snapshot, "Pars").unwrap_err().to_string();
        assert!(error.contains("project:p-1 (Parser)"), "{error}");
        let error = resolve_refs(&snapshot, &["Docs".into(), "project:p-4".into()]).unwrap_err();
        assert!(error.to_string().contains("named twice"), "{error}");
    }

    #[test]
    #[trace("FR-055-AC-12")]
    fn unresolved_names_serialize_error_input_and_candidates() {
        let snapshot = snapshot();
        let Err(Error::UnresolvedScopeRef(ambiguous)) = resolve_ref(&snapshot, "Language") else {
            panic!("Language is ambiguous")
        };
        let value = serde_json::to_value(&*ambiguous).unwrap();
        assert_eq!(value["error"], "ambiguous");
        assert_eq!(value["input"], "Language");
        let kinds: Vec<_> = value["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| format!("{}:{}:{}", c["kind"], c["id"], c["label"]))
            .collect();
        assert_eq!(
            kinds,
            [
                "\"initiative\":\"i-1\":\"Language\"",
                "\"project\":\"p-3\":\"Language\""
            ]
        );
        let Err(Error::UnresolvedScopeRef(unknown)) = resolve_ref(&snapshot, "Nothing") else {
            panic!("Nothing is unknown")
        };
        assert_eq!(serde_json::to_value(&*unknown).unwrap()["error"], "unknown");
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
        assert!(
            lane.contains(&snapshot, "QSL-1"),
            "initiative project member"
        );
        assert!(lane.contains(&snapshot, "qsl-2"), "explicit ticket");
        assert!(
            lane.contains(&snapshot, "QSL-3"),
            "descendant of a ticket ref"
        );
        assert!(!lane.contains(&snapshot, "QSL-404"));
        assert_eq!(lane.current(), Some("QSL-2"));
        let other = Scope::new(
            resolve_refs(&snapshot, &["Docs".into(), "initiative:i-1".into()]).unwrap(),
            None,
            "h:w:u",
        );
        assert_eq!(lane.shared_refs(&other)[0].key(), "initiative:i-1");
        assert_eq!(lane.shared_refs(&other).len(), 1);
    }

    #[test]
    #[trace("FR-055-AC-7", "FR-037-AC-6")]
    fn a_ticket_missing_from_a_fresh_snapshot_or_read_against_an_old_one_is_unresolved() {
        let mut snapshot = snapshot();
        snapshot.fetched_at = 10_000;
        let now = 10_000 * 1000;
        let project = Scope::new(
            resolve_refs(&snapshot, &["project:p-1".into()]).unwrap(),
            None,
            "h:w:t",
        );
        let initiative = Scope::new(
            resolve_refs(&snapshot, &["initiative:i-1".into()]).unwrap(),
            None,
            "h:w:t",
        );
        let tickets = Scope::new(
            resolve_refs(&snapshot, &["QSL-2".into()]).unwrap(),
            None,
            "h:w:t",
        );
        for scope in [&project, &initiative] {
            assert_eq!(
                scope.membership(Some(&snapshot), now, "QSL-1"),
                Membership::Inside
            );
            assert_eq!(
                scope.membership(Some(&snapshot), now, "QSL-2"),
                Membership::Outside
            );
            // A ticket created after the snapshot, perhaps inside the scope.
            assert_eq!(
                scope.membership(Some(&snapshot), now, "QSL-77"),
                Membership::Unresolved
            );
            let old = now + (MEMBERSHIP_MAX_AGE_SECONDS + 1) * 1000;
            assert_eq!(
                scope.membership(Some(&snapshot), old, "QSL-2"),
                Membership::Unresolved
            );
            assert_eq!(scope.membership(None, now, "QSL-2"), Membership::Unresolved);
        }
        assert_eq!(tickets.membership(None, now, "qsl-2"), Membership::Inside);
        assert_eq!(
            tickets.membership(Some(&snapshot), now, "QSL-3"),
            Membership::Inside
        );
        assert_eq!(
            tickets.membership(Some(&snapshot), now, "QSL-1"),
            Membership::Outside
        );
        assert_eq!(
            tickets.membership(Some(&snapshot), now, "QSL-88"),
            Membership::Unresolved
        );
    }
}
