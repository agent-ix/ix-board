// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `problem report` (FR-068): any lane reports a broken tool, credential or host, or tool output
//! that contradicts an artifact. One ticket per open problem is filed in the program's feedback
//! project, or the open one is linked with a comment, and the ledger records a row.
//!
//! The command sends no relay message: the ticket and the ledger row are how a coordinator learns
//! of it (`fleet ledger query note_rows --kind problem_report`).

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use thiserror::Error as ThisError;

use crate::fleet::ledger::{Note, NoteKind};
use crate::tracker::{GraphQl, LinearTracker, Tracker};

/// What is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum ProblemKind {
    /// A command or tool fails or misbehaves.
    Tool,
    /// A credential is missing, expired or refused.
    Credential,
    /// A host is down, full or unreachable.
    Host,
    /// Tool output contradicts an artifact (a ticket, PR, spec or file).
    Contradiction,
}

impl ProblemKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Tool => "tool",
            Self::Credential => "credential",
            Self::Host => "host",
            Self::Contradiction => "contradiction",
        }
    }
}

/// One report as the reporting lane gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProblemReport {
    /// What is broken.
    pub kind: ProblemKind,
    /// The tool, credential or host, such as `ix-build` or `linear-api-key`.
    pub tool: String,
    /// The exact invocation that showed the problem.
    pub invocation: String,
    /// The expected result.
    pub expected: String,
    /// The actual result.
    pub actual: String,
    /// A short stable phrase for the problem, chosen by the caller; the dedup key.
    pub symptom: String,
    /// Verified address of the reporting session, when it has one.
    pub reporter: Option<String>,
}

/// A stable refusal or failure of `problem report`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemCode {
    /// The program sets no `feedback_project`.
    NoFeedbackProject,
    /// An input is empty or the feedback project cannot take a ticket.
    Invalid,
    /// The tracker could not be read or written; nothing was filed.
    Tracker,
    /// The ticket was filed or linked but the ledger row was not written.
    Ledger,
}

impl ProblemCode {
    /// The stable code name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoFeedbackProject => "no_feedback_project",
            Self::Invalid => "invalid",
            Self::Tracker => "tracker",
            Self::Ledger => "ledger",
        }
    }
}

/// A refusal or failure with its code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ThisError)]
#[error("{}: {message}", .code.as_str())]
pub struct ProblemError {
    /// Stable code.
    #[serde(rename = "error")]
    pub code: ProblemCode,
    /// What happened.
    pub message: String,
}

impl ProblemError {
    fn new(code: ProblemCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Whether the report opened a ticket or linked the open one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Filing {
    /// A new ticket was filed.
    Filed,
    /// An open ticket for the same tool and symptom got this occurrence as a comment.
    Linked,
}

/// The result of one report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProblemReportOutcome {
    /// Filed or linked.
    pub filing: Filing,
    /// Ticket identifier, such as `TEAM-12`.
    pub ticket: String,
    /// Ticket URL, when the tracker returns one.
    pub url: Option<String>,
    /// The feedback project.
    pub project: String,
    /// The dedup key: tool, kind and symptom.
    pub fingerprint: String,
    /// The ledger note id, once written.
    pub note_id: Option<i64>,
}

impl ProblemReportOutcome {
    /// One line for the text output.
    #[must_use]
    pub fn render_text(&self) -> String {
        let verb = match self.filing {
            Filing::Filed => "filed",
            Filing::Linked => "linked",
        };
        let mut line = format!(
            "{verb} {} in {} (fingerprint {})",
            self.ticket, self.project, self.fingerprint
        );
        if let Some(url) = &self.url {
            line.push_str(&format!(" {url}"));
        }
        if let Some(id) = self.note_id {
            line.push_str(&format!("; ledger note {id}"));
        }
        line
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl ProblemReport {
    /// The symptom the dedup key reads, whitespace collapsed.
    #[must_use]
    pub fn symptom(&self) -> String {
        collapse(&self.symptom)
    }

    /// The dedup key: the first 16 hex digits of SHA-256 over the kind, the tool and the symptom,
    /// each without case.
    #[must_use]
    #[implements("FR-068-AC-3")]
    pub fn fingerprint(&self) -> String {
        let key = format!(
            "{}\n{}\n{}",
            self.kind.as_str(),
            collapse(&self.tool).to_lowercase(),
            self.symptom().to_lowercase()
        );
        let digest = Sha256::digest(key.as_bytes());
        digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
    }

    fn marker(&self) -> String {
        format!("ix-board-problem:{}", self.fingerprint())
    }

    fn title(&self) -> String {
        let title = format!(
            "{} problem: {}: {}",
            self.kind.as_str(),
            collapse(&self.tool),
            self.symptom()
        );
        title.chars().take(120).collect()
    }

    fn body(&self) -> String {
        format!(
            "Invocation:\n\n```text\n{}\n```\n\nExpected:\n\n```text\n{}\n```\n\nActual:\n\n```text\n{}\n```\n\nReported by: {}",
            self.invocation.trim(),
            self.expected.trim(),
            self.actual.trim(),
            self.reporter.as_deref().unwrap_or("an unverified caller"),
        )
    }

    fn description(&self) -> String {
        format!("<!-- {} -->\n\n{}", self.marker(), self.body())
    }

    #[implements("FR-068-AC-2")]
    fn validate(&self) -> Result<(), ProblemError> {
        for (name, value) in [
            ("--tool", &self.tool),
            ("--invocation", &self.invocation),
            ("--expected", &self.expected),
            ("--actual", &self.actual),
        ] {
            if value.trim().is_empty() {
                return Err(ProblemError::new(
                    ProblemCode::Invalid,
                    format!("{name} is empty"),
                ));
            }
        }
        if self.symptom().is_empty() {
            return Err(ProblemError::new(
                ProblemCode::Invalid,
                "--symptom is empty",
            ));
        }
        Ok(())
    }

    /// The ledger row that records the report and the ticket it went to.
    #[must_use]
    #[implements("FR-068-AC-4")]
    pub fn note(&self, outcome: &ProblemReportOutcome, at_ms: i64) -> Note {
        Note {
            kind: NoteKind::ProblemReport,
            at_ms,
            author_addr: self.reporter.clone(),
            lane: None,
            ticket: Some(outcome.ticket.clone()),
            text: self.title(),
            detail: Some(json!({
                "kind": self.kind,
                "tool": self.tool,
                "invocation": self.invocation,
                "expected": self.expected,
                "actual": self.actual,
                "fingerprint": outcome.fingerprint,
                "filing": outcome.filing,
                "project": outcome.project,
            })),
        }
    }
}

/// A feedback project and the teams that can own its tickets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackProject {
    /// Native project id.
    pub id: String,
    /// Project name.
    pub name: String,
    /// `(native team id, team key)` of each team of the project.
    pub teams: Vec<(String, String)>,
}

/// One tracker ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssueRef {
    /// Native issue id.
    pub id: String,
    /// Identifier such as `TEAM-12`.
    pub identifier: String,
    /// Issue URL.
    pub url: Option<String>,
}

/// The tracker operations a problem report needs, behind a seam tests replace.
pub trait FeedbackTracker {
    /// The project with this name.
    fn project(&self, name: &str) -> Result<FeedbackProject, String>;
    /// An open (not completed or canceled) ticket of the project whose description holds
    /// `marker`.
    fn open_issue_with(&self, project_id: &str, marker: &str) -> Result<Option<IssueRef>, String>;
    /// File a ticket.
    fn create_issue(
        &self,
        team_id: &str,
        project_id: &str,
        title: &str,
        description: &str,
    ) -> Result<IssueRef, String>;
    /// Comment on a ticket.
    fn comment(&self, issue_id: &str, body: &str) -> Result<(), String>;
}

const PROJECT_FIND: &str = r#"
query ProblemProject($name: String!) {
  projects(first: 5, filter: { name: { eqIgnoreCase: $name } }) {
    nodes { id name teams(first: 20) { nodes { id key } } }
  }
}"#;

const OPEN_ISSUE_FIND: &str = r#"
query ProblemOpenIssue($project: ID!, $marker: String!, $after: String) {
  issues(first: 50, after: $after, filter: {
    project: { id: { eq: $project } }
    state: { type: { nin: ["completed", "canceled"] } }
    description: { contains: $marker }
  }) { nodes { id identifier url createdAt } pageInfo { hasNextPage endCursor } }
}"#;

/// The most pages of open duplicates the dedup search reads.
const OPEN_ISSUE_PAGES: usize = 20;

const ISSUE_CREATE: &str = r#"
mutation ProblemIssueCreate($teamId: String!, $projectId: String!, $title: String!, $description: String!) {
  issueCreate(input: { teamId: $teamId, projectId: $projectId, title: $title, description: $description }) {
    success issue { id identifier url }
  }
}"#;

#[derive(Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}
#[derive(Deserialize)]
struct TeamNode {
    id: String,
    key: String,
}
#[derive(Deserialize)]
struct ProjectNode {
    id: String,
    name: String,
    teams: Nodes<TeamNode>,
}
#[derive(Deserialize)]
struct ProjectData {
    projects: Nodes<ProjectNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IssueNode {
    id: String,
    identifier: String,
    url: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IssuePage {
    nodes: Vec<IssueNode>,
    page_info: PageInfo,
}
#[derive(Deserialize)]
struct IssueData {
    issues: IssuePage,
}
#[derive(Deserialize)]
struct Created {
    success: bool,
    issue: Option<IssueNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateData {
    issue_create: Created,
}

fn decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| format!("unexpected tracker response: {e}"))
}

fn issue_ref(node: IssueNode) -> IssueRef {
    IssueRef {
        id: node.id,
        identifier: node.identifier,
        url: node.url,
    }
}

impl<G: GraphQl> FeedbackTracker for LinearTracker<G> {
    fn project(&self, name: &str) -> Result<FeedbackProject, String> {
        let data: ProjectData = decode(self.0.call(PROJECT_FIND, json!({"name": name}))?)?;
        let mut found = data.projects.nodes.into_iter();
        let (Some(project), None) = (found.next(), found.next()) else {
            return Err(format!(
                "feedback project {name:?} names no single Linear project"
            ));
        };
        Ok(FeedbackProject {
            id: project.id,
            name: project.name,
            teams: project
                .teams
                .nodes
                .into_iter()
                .map(|t| (t.id, t.key))
                .collect(),
        })
    }

    fn open_issue_with(&self, project_id: &str, marker: &str) -> Result<Option<IssueRef>, String> {
        let mut nodes = Vec::new();
        let mut after: Option<String> = None;
        let mut coverage = crate::plan::authority::intake::Search::default();
        for _ in 0..OPEN_ISSUE_PAGES {
            let data: IssueData = decode(self.0.call(
                OPEN_ISSUE_FIND,
                json!({"project": project_id, "marker": marker, "after": after}),
            )?)?;
            nodes.extend(data.issues.nodes);
            let PageInfo {
                has_next_page,
                end_cursor,
            } = data.issues.page_info;
            after = coverage.page(has_next_page, end_cursor)?;
            if after.is_none() {
                break;
            }
        }
        coverage.finish()?;
        if nodes.iter().any(|n| {
            n.id.trim().is_empty()
                || n.identifier.trim().is_empty()
                || n.created_at.as_deref().is_none_or(|s| s.trim().is_empty())
        }) {
            return Err("incomplete matching issue identity or creation evidence".into());
        }
        // The oldest open ticket is the one every later occurrence links to.
        nodes.sort_by(|a, b| {
            (a.created_at.as_deref(), a.identifier.as_str())
                .cmp(&(b.created_at.as_deref(), b.identifier.as_str()))
        });
        Ok(nodes.into_iter().next().map(issue_ref))
    }

    fn create_issue(
        &self,
        team_id: &str,
        project_id: &str,
        title: &str,
        description: &str,
    ) -> Result<IssueRef, String> {
        let data: CreateData = decode(self.0.call(
            ISSUE_CREATE,
            json!({"teamId": team_id, "projectId": project_id, "title": title,
                   "description": description}),
        )?)?;
        match data.issue_create {
            Created {
                success: true,
                issue: Some(issue),
            } => Ok(issue_ref(issue)),
            _ => Err("tracker did not create the ticket".into()),
        }
    }

    fn comment(&self, issue_id: &str, body: &str) -> Result<(), String> {
        self.post_comment(issue_id, body).map(|_| ())
    }
}

/// Files the report in `project`, or links the open ticket that has its fingerprint. The ticket's
/// team is the project's only team when it has one; a project with several teams uses the one keyed
/// `team_key` (the program's Linear team).
///
/// # Errors
///
/// An empty input or a project whose team cannot be chosen ([`ProblemCode::Invalid`]), or a
/// tracker failure ([`ProblemCode::Tracker`]). Nothing is filed then.
#[implements("FR-068-AC-2", "FR-068-AC-3")]
pub fn file(
    tracker: &impl FeedbackTracker,
    project: &str,
    team_key: Option<&str>,
    report: &ProblemReport,
) -> Result<ProblemReportOutcome, ProblemError> {
    report.validate()?;
    let tracker_error = |e: String| ProblemError::new(ProblemCode::Tracker, e);
    let found = tracker.project(project).map_err(tracker_error)?;
    let fingerprint = report.fingerprint();
    let outcome = |filing, issue: IssueRef| ProblemReportOutcome {
        filing,
        ticket: issue.identifier,
        url: issue.url,
        project: found.name.clone(),
        fingerprint: fingerprint.clone(),
        note_id: None,
    };
    if let Some(open) = tracker
        .open_issue_with(&found.id, &report.marker())
        .map_err(tracker_error)?
    {
        let body = format!("Seen again.\n\n{}", report.body());
        tracker.comment(&open.id, &body).map_err(tracker_error)?;
        return Ok(outcome(Filing::Linked, open));
    }
    let team = match (found.teams.as_slice(), team_key) {
        ([only], _) => Some(only),
        (teams, Some(key)) => teams.iter().find(|(_, k)| k.eq_ignore_ascii_case(key)),
        _ => None,
    };
    let Some((team_id, _)) = team else {
        return Err(ProblemError::new(
            ProblemCode::Invalid,
            format!(
                "feedback project {} has no single team and none of its teams is {}; set the program's linear_team to \
                 one of its teams",
                found.name,
                team_key.unwrap_or("(the program sets no linear_team)")
            ),
        ));
    };
    let issue = tracker
        .create_issue(team_id, &found.id, &report.title(), &report.description())
        .map_err(tracker_error)?;
    Ok(outcome(Filing::Filed, issue))
}

mod feature;
pub use feature::FeatureCommand;

/// `problem` commands.
#[derive(clap::Subcommand, Debug)]
pub enum Command {
    /// Report a broken tool, credential or host, or tool output that contradicts an artifact.
    ///
    /// Files one ticket in the program's feedback project (`program set --feedback-project`),
    /// or comments on the open ticket that has the same kind, tool and symptom, then records a
    /// `problem_report` row in the fleet ledger (`fleet ledger query note_rows --kind
    /// problem_report`). It sends no relay message.
    ///
    /// The invocation, expected and actual results go into the ticket and the ledger as given:
    /// never paste a credential value, token or key. For --kind credential name the credential
    /// and where it is configured, not its value.
    ///
    /// Exit status: 0 filed or linked; 2 the program sets no feedback project; 3 invalid input
    /// or no team can be chosen for the ticket (several teams, none the program's linear_team);
    /// 4 tracker failure, nothing filed; 5 filed or linked but the ledger row was not written (the
    /// message names the ticket).
    Report(ReportArgs),
    /// Read or reconcile the exact feature verification request.
    #[command(subcommand)]
    Feature(FeatureCommand),
}

/// Inputs of `problem report`.
#[derive(clap::Args, Debug)]
pub struct ReportArgs {
    /// What is broken.
    #[arg(long, value_enum)]
    pub kind: ProblemKind,
    /// The tool, credential or host, such as ix-build or a host name.
    #[arg(long)]
    pub tool: String,
    /// The exact invocation that showed the problem, with no credential value in it.
    #[arg(long)]
    pub invocation: String,
    /// The expected result.
    #[arg(long)]
    pub expected: String,
    /// The actual result, with no credential value in it.
    #[arg(long)]
    pub actual: String,
    /// A short stable phrase for the problem, with no timestamp, id or path that changes between
    /// occurrences. The dedup key is the kind, the tool and this phrase, without case or extra
    /// spaces.
    #[arg(long)]
    pub symptom: String,
    /// Registered program; the caller's program by default.
    #[arg(long)]
    pub program: Option<String>,
}

impl ProblemCode {
    /// The process exit status, per the exit table in the help.
    #[must_use]
    #[implements("FR-068-AC-5")]
    pub fn exit(self) -> u8 {
        match self {
            Self::NoFeedbackProject => 2,
            Self::Invalid => 3,
            Self::Tracker => 4,
            Self::Ledger => 5,
        }
    }
}

/// Runs `problem report` against the live program registry, tracker, relay and ledger, prints
/// the outcome (JSON with `json`) and returns the exit status.
pub fn run(command: Command, json: bool) -> std::process::ExitCode {
    let args = match command {
        Command::Report(args) => args,
        Command::Feature(command) => return feature::run(command, json),
    };
    match report_live(args) {
        Ok(outcome) => {
            if json {
                println!("{}", serde_json::to_string(&outcome).unwrap_or_default());
            } else {
                println!("{}", outcome.render_text());
            }
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            if json {
                println!("{}", serde_json::to_string(&error).unwrap_or_default());
            }
            eprintln!("{error}");
            std::process::ExitCode::from(error.code.exit())
        }
    }
}

/// The program's feedback project.
///
/// # Errors
///
/// [`ProblemCode::NoFeedbackProject`] naming the command that sets it.
#[implements("FR-068-AC-1")]
pub fn feedback_project(
    program: &crate::program_registry::ProgramDefinition,
) -> Result<&str, ProblemError> {
    if program.scope().protected() {
        return Err(ProblemError::new(
            ProblemCode::Invalid,
            "M01 requires original M31 filing authority and M69 scoped evidence".to_owned(),
        ));
    }
    program.scope().feedback_project.as_deref().ok_or_else(|| {
        ProblemError::new(
            ProblemCode::NoFeedbackProject,
            format!(
                "program {name} sets no feedback project; set one with `ix-board program set \
                 {name} --feedback-project <name>`",
                name = program.name()
            ),
        )
    })
}

#[implements("FR-068-AC-1", "FR-068-AC-4")]
fn report_live(args: ReportArgs) -> Result<ProblemReportOutcome, ProblemError> {
    let invalid = |e: String| ProblemError::new(ProblemCode::Invalid, e);
    let program = crate::program_registry::select_configured(args.program.as_deref())
        .map_err(|e| invalid(e.to_string()))?;
    let scope = program.scope();
    let project = if scope.protected() {
        None
    } else {
        Some(feedback_project(&program)?)
    };
    let settings = crate::settings_value().map_err(|e| invalid(e.to_string()))?;
    let config = crate::fleet::FleetConfig::from_toml(
        settings.as_ref(),
        std::env::var("IX_PROMETHEUS_URL").ok(),
    )
    .map_err(|e| invalid(e.to_string()))?;
    // A report about a broken relay still files its ticket; only the ledger row needs relay time.
    let relay = crate::fleet::live::relay_time_and_caller(config.host_timeout);
    let report = ProblemReport {
        kind: args.kind,
        tool: args.tool,
        invocation: args.invocation,
        expected: args.expected,
        actual: args.actual,
        symptom: args.symptom,
        reporter: relay.as_ref().ok().and_then(|(_, caller)| caller.clone()),
    };
    if scope.protected() {
        report.validate()?;
        let mut store = crate::program_registry::connect().map_err(|e| invalid(e.to_string()))?;
        return crate::plan::authority::intake::file(&mut store, &program, &report)
            .map_err(|e| invalid(format!("M01 held: {e:?}")));
    }
    let project = project.ok_or_else(|| invalid("missing feedback project".into()))?;
    let source = crate::LinearGraphQlSource::from_env()
        .map_err(|e| ProblemError::new(ProblemCode::Tracker, e.to_string()))?;
    let outcome = file(
        &LinearTracker(source),
        project,
        scope.linear_team.as_deref(),
        &report,
    )?;
    let at_ms = relay
        .map(|(at_ms, _)| at_ms)
        .map_err(|e| format!("relay time unavailable: {e}"));
    let path = crate::fleet::ledger::resolve_path(&config).map_err(|e| e.to_string());
    record(outcome, &report, at_ms, path, &config)
}

/// Appends the report's `problem_report` row to the ledger at `path` once its ticket is filed or
/// linked.
///
/// # Errors
///
/// [`ProblemCode::Ledger`] naming the ticket when the relay time is unavailable or the ledger
/// cannot be opened or written; the ticket stays filed or linked.
#[implements("FR-068-AC-4", "FR-068-AC-5")]
pub fn record(
    mut outcome: ProblemReportOutcome,
    report: &ProblemReport,
    at_ms: Result<i64, String>,
    path: Result<std::path::PathBuf, String>,
    config: &crate::fleet::FleetConfig,
) -> Result<ProblemReportOutcome, ProblemError> {
    let unrecorded = |why: String| {
        ProblemError::new(
            ProblemCode::Ledger,
            format!(
                "ticket {} {}; the ledger row was not written: {why}",
                outcome.ticket,
                match outcome.filing {
                    Filing::Filed => "filed",
                    Filing::Linked => "linked",
                }
            ),
        )
    };
    let at_ms = at_ms.map_err(unrecorded)?;
    let path = path.map_err(unrecorded)?;
    let note = report.note(&outcome, at_ms);
    let note_id = crate::fleet::ledger::Ledger::open(&path, config)
        .and_then(|mut ledger| ledger.record_note(&note))
        .map_err(|e| unrecorded(e.to_string()))?;
    outcome.note_id = Some(note_id);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::tests::Script;
    use ix_trace_rs::trace;

    fn report(symptom: &str) -> ProblemReport {
        report_with(symptom, &format!("{symptom}\nat 12:00:01, run 7"))
    }

    fn report_with(symptom: &str, actual: &str) -> ProblemReport {
        ProblemReport {
            kind: ProblemKind::Tool,
            tool: "ix-build".into(),
            invocation: "ix-build run -- cargo check".into(),
            expected: "the build is admitted".into(),
            actual: actual.into(),
            symptom: symptom.into(),
            reporter: Some("host-b:prog:lane-1".into()),
        }
    }

    fn issues(nodes: serde_json::Value, next: Option<&str>) -> serde_json::Value {
        json!({"issues": {"nodes": nodes,
            "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next}}})
    }

    fn project_reply() -> serde_json::Value {
        json!({"projects": {"nodes": [{"id": "proj-1", "name": "Feedback",
            "teams": {"nodes": [{"id": "team-1", "key": "EX"}, {"id": "team-2", "key": "OTHER"}]}}]}})
    }

    #[test]
    #[trace("FR-068-AC-2")]
    fn a_new_problem_files_one_ticket_in_the_feedback_project_on_the_programs_team() {
        let tracker = LinearTracker(Script::new(vec![
            project_reply(),
            issues(json!([]), None),
            json!({"issueCreate": {"success": true,
                "issue": {"id": "issue-9", "identifier": "EX-9", "url": "https://tracker.example/EX-9"}}}),
        ]));
        let outcome = file(
            &tracker,
            "feedback",
            Some("ex"),
            &report_with("queue paused", "queue paused\nmore"),
        )
        .unwrap();
        assert_eq!(outcome.filing, Filing::Filed);
        assert_eq!(outcome.ticket, "EX-9");
        assert_eq!(outcome.project, "Feedback");
        assert_eq!(
            tracker.0.operations(),
            ["ProblemProject", "ProblemOpenIssue", "ProblemIssueCreate"]
        );
        let sent = tracker.0.sent.borrow();
        assert_eq!(sent[1].1["project"], "proj-1");
        assert_eq!(
            sent[1].1["marker"],
            format!("ix-board-problem:{}", outcome.fingerprint)
        );
        let created = &sent[2].1;
        assert_eq!(created["teamId"], "team-1");
        assert_eq!(created["projectId"], "proj-1");
        assert_eq!(created["title"], "tool problem: ix-build: queue paused");
        let description = created["description"].as_str().unwrap();
        assert!(description.starts_with(&format!(
            "<!-- ix-board-problem:{} -->",
            outcome.fingerprint
        )));
        for part in [
            "ix-build run -- cargo check",
            "the build is admitted",
            "queue paused\nmore",
            "host-b:prog:lane-1",
        ] {
            assert!(description.contains(part), "{part}");
        }

        // No program team among the project's teams, or several teams and no program team:
        // nothing is created.
        for key in [Some("ZZ"), None] {
            let tracker =
                LinearTracker(Script::new(vec![project_reply(), issues(json!([]), None)]));
            let error = file(&tracker, "feedback", key, &report("queue paused")).unwrap_err();
            assert_eq!(error.code, ProblemCode::Invalid, "{}", error.message);
            assert_eq!(
                tracker.0.operations(),
                ["ProblemProject", "ProblemOpenIssue"]
            );
        }

        // Empty inputs are refused before any tracker call.
        let tracker = LinearTracker(Script::new(vec![]));
        let mut empty = report("queue paused");
        empty.expected = "  ".into();
        assert_eq!(
            file(&tracker, "feedback", Some("EX"), &empty)
                .unwrap_err()
                .code,
            ProblemCode::Invalid
        );
        let mut no_symptom = report("queue paused");
        no_symptom.symptom = " ".into();
        assert_eq!(
            file(&tracker, "feedback", Some("EX"), &no_symptom)
                .unwrap_err()
                .code,
            ProblemCode::Invalid
        );
        assert!(tracker.0.operations().is_empty());

        // An unreadable tracker files nothing.
        let tracker = LinearTracker(Script::new(vec![]));
        assert_eq!(
            file(&tracker, "feedback", Some("EX"), &report("x"))
                .unwrap_err()
                .code,
            ProblemCode::Tracker
        );
    }

    fn project_with_teams(teams: &[(&str, &str)]) -> serde_json::Value {
        let nodes: Vec<_> = teams
            .iter()
            .map(|(id, key)| json!({"id": id, "key": key}))
            .collect();
        json!({"projects": {"nodes": [{"id": "proj-1", "name": "Feedback",
            "teams": {"nodes": nodes}}]}})
    }

    fn created_team(teams: &[(&str, &str)], program_team: Option<&str>) -> Option<String> {
        let tracker = LinearTracker(Script::new(vec![
            project_with_teams(teams),
            issues(json!([]), None),
            json!({"issueCreate": {"success": true,
                "issue": {"id": "issue-9", "identifier": "T-9", "url": "https://tracker.example/T-9"}}}),
        ]));
        let result = file(&tracker, "feedback", program_team, &report("queue paused"));
        let sent = tracker.0.sent.borrow();
        if result.is_err() {
            assert_eq!(
                tracker.0.operations(),
                ["ProblemProject", "ProblemOpenIssue"]
            );
            return None;
        }
        sent.get(2)
            .and_then(|(_, vars)| vars["teamId"].as_str().map(str::to_owned))
    }

    #[test]
    #[trace("FR-068-AC-2")]
    fn the_ticket_goes_to_the_feedback_projects_own_team_not_the_programs_team() {
        // One team on the project, a different program team: the project's team.
        assert_eq!(
            created_team(&[("team-b", "B")], Some("A")).as_deref(),
            Some("team-b")
        );
        assert_eq!(
            created_team(&[("team-b", "B")], None).as_deref(),
            Some("team-b")
        );
        // Several teams including the program's: the program's.
        assert_eq!(
            created_team(&[("team-b", "B"), ("team-a", "A")], Some("a")).as_deref(),
            Some("team-a")
        );
        // Several teams without the program's, or no program team: refused, nothing created.
        assert_eq!(
            created_team(&[("team-b", "B"), ("team-c", "C")], Some("A")),
            None
        );
        assert_eq!(
            created_team(&[("team-b", "B"), ("team-c", "C")], None),
            None
        );
    }

    #[test]
    #[trace("FR-068-AC-3")]
    fn incomplete_existing_work_search_has_no_tracker_effect() {
        for pages in [
            vec![json!({"issues":{"nodes":[],"pageInfo":{"hasNextPage":true,"endCursor":null}}})],
            vec![issues(json!([]), Some("same")); 2],
            (0..OPEN_ISSUE_PAGES)
                .map(|i| issues(json!([]), Some(&i.to_string())))
                .collect(),
        ] {
            let count = pages.len();
            let tracker = LinearTracker(Script::new(
                std::iter::once(project_reply()).chain(pages).collect(),
            ));
            assert!(file(&tracker, "feedback", Some("EX"), &report("queue paused")).is_err());
            assert_eq!(tracker.0.operations().len(), count + 1);
            assert!(
                tracker
                    .0
                    .operations()
                    .iter()
                    .skip(1)
                    .all(|op| op == "ProblemOpenIssue")
            );
        }
    }

    #[test]
    #[trace("FR-068-AC-3")]
    fn the_same_tool_and_symptom_links_the_open_ticket_instead_of_filing_another() {
        let first = report("queue paused");
        // Case and spacing do not change the symptom; the actual result and the invocation do
        // not count, so a timestamp in the output files no new ticket.
        let mut again = report_with("Queue   PAUSED", "queue paused at 12:07:44, run 9");
        again.invocation = "ix-build run -- cargo test".into();
        assert_eq!(first.fingerprint(), again.fingerprint());
        let mut other_symptom = report("lease lost");
        assert_ne!(first.fingerprint(), other_symptom.fingerprint());
        other_symptom = report("queue paused");
        other_symptom.tool = "agent-msg".into();
        assert_ne!(first.fingerprint(), other_symptom.fingerprint());

        let tracker = LinearTracker(Script::new(vec![
            project_reply(),
            issues(
                json!([
                {"id": "issue-12", "identifier": "EX-12", "url": null, "createdAt": "2026-01-02T00:00:00Z"}]),
                Some("page-2"),
            ),
            issues(
                json!([
                {"id": "issue-4", "identifier": "EX-4", "url": null, "createdAt": "2026-01-01T00:00:00Z"}]),
                None,
            ),
            json!({"commentCreate": {"success": true, "comment": {"id": "c1"}}}),
        ]));
        let outcome = file(&tracker, "feedback", Some("EX"), &again).unwrap();
        assert_eq!(outcome.filing, Filing::Linked);
        assert_eq!(outcome.ticket, "EX-4", "the oldest open ticket");
        assert_eq!(
            tracker.0.operations(),
            [
                "ProblemProject",
                "ProblemOpenIssue",
                "ProblemOpenIssue",
                "ReviewComment"
            ]
        );
        let sent = tracker.0.sent.borrow();
        assert_eq!(sent[1].1["after"], serde_json::Value::Null);
        assert_eq!(sent[2].1["after"], "page-2", "the search reads every page");
        assert_eq!(sent[3].1["issueId"], "issue-4");
        assert!(
            sent[3].1["body"]
                .as_str()
                .unwrap()
                .contains("ix-build run -- cargo test")
        );
    }

    #[test]
    #[trace("FR-068-AC-4")]
    fn the_ledger_row_of_a_report_is_a_problem_report_note_with_its_ticket() {
        let report = report("queue paused");
        let outcome = ProblemReportOutcome {
            filing: Filing::Linked,
            ticket: "EX-4".into(),
            url: None,
            project: "Feedback".into(),
            fingerprint: report.fingerprint(),
            note_id: None,
        };
        let note = report.note(&outcome, 5_000);
        assert_eq!(note.kind, NoteKind::ProblemReport);
        assert_eq!(note.ticket.as_deref(), Some("EX-4"));
        assert_eq!(note.at_ms, 5_000);
        assert_eq!(note.author_addr.as_deref(), Some("host-b:prog:lane-1"));
        let detail = note.detail.unwrap();
        assert_eq!(detail["filing"], "linked");
        assert_eq!(detail["fingerprint"], report.fingerprint());
        assert_eq!(detail["invocation"], "ix-build run -- cargo check");
    }

    fn filed(report: &ProblemReport) -> ProblemReportOutcome {
        ProblemReportOutcome {
            filing: Filing::Filed,
            ticket: "EX-9".into(),
            url: None,
            project: "Feedback".into(),
            fingerprint: report.fingerprint(),
            note_id: None,
        }
    }

    #[test]
    #[trace("FR-068-AC-4")]
    fn a_report_writes_one_problem_report_row_read_back_through_note_rows() {
        use crate::fleet::ledger::{RowFilter, query, query_filtered};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ledger.sqlite3");
        let config = crate::fleet::FleetConfig::default();
        let report = report("queue paused");
        let outcome = record(
            filed(&report),
            &report,
            Ok(7_000),
            Ok(path.clone()),
            &config,
        )
        .unwrap();
        assert!(outcome.note_id.is_some());
        let by_kind = |kind: &str| {
            query_filtered(
                &path,
                "note_rows",
                None,
                &RowFilter {
                    kind: Some(kind.into()),
                    ..RowFilter::default()
                },
            )
            .unwrap()
            .rows
        };
        let rows = by_kind("problem_report");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["ticket"], "EX-9");
        assert_eq!(row["at_ms"], 7_000);
        assert_eq!(row["author_addr"], "host-b:prog:lane-1");
        assert_eq!(row["text"], "tool problem: ix-build: queue paused");
        let detail: serde_json::Value =
            serde_json::from_str(row["detail"].as_str().unwrap()).unwrap();
        assert_eq!(detail["fingerprint"], report.fingerprint());
        assert_eq!(detail["filing"], "filed");
        assert!(by_kind("note").is_empty());
        assert!(query(&path, "action_rows", None).unwrap().rows.is_empty());
    }

    #[test]
    #[trace("FR-068-AC-5")]
    fn a_filed_report_whose_ledger_row_cannot_be_written_exits_5_naming_the_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let blocker = dir.path().join("not-a-directory");
        std::fs::write(&blocker, "not a ledger, not sqlite").unwrap();
        let config = crate::fleet::FleetConfig::default();
        let report = report("queue paused");
        for (at_ms, path) in [
            (Ok(7_000), Ok(blocker.join("ledger.sqlite3"))),
            (Ok(7_000), Ok(blocker.clone())),
            (
                Err("relay down".to_owned()),
                Ok(dir.path().join("ledger.sqlite3")),
            ),
            (Ok(7_000), Err("no ledger path".to_owned())),
        ] {
            let error = record(filed(&report), &report, at_ms, path, &config).unwrap_err();
            assert_eq!(error.code, ProblemCode::Ledger);
            assert_eq!(error.code.exit(), 5);
            assert!(
                error
                    .message
                    .starts_with("ticket EX-9 filed; the ledger row was not written"),
                "{}",
                error.message
            );
        }
        assert!(!dir.path().join("ledger.sqlite3").exists());
    }

    #[test]
    #[trace("FR-068-AC-6")]
    fn no_credential_of_the_tool_reaches_the_tracker_the_ticket_or_an_error() {
        let tracker = LinearTracker(Script::new(vec![
            project_reply(),
            issues(json!([]), None),
            json!({"issueCreate": {"success": true,
                "issue": {"id": "issue-9", "identifier": "EX-9", "url": null}}}),
        ]));
        let mut credential = report("linear key refused");
        credential.kind = ProblemKind::Credential;
        credential.tool = "linear-api-key".into();
        file(&tracker, "feedback", Some("EX"), &credential).unwrap();
        for (_, variables) in tracker.0.sent.borrow().iter() {
            let text = variables.to_string().to_ascii_lowercase();
            assert!(
                !text.contains("authorization") && !text.contains("bearer"),
                "{text}"
            );
        }

        // The real client against a closed port: neither its error nor the report error names
        // any part of the key.
        let secret = "lin_api_DO_NOT_PRINT_0123456789";
        let source =
            crate::LinearGraphQlSource::with_endpoint(secret, "http://127.0.0.1:1").unwrap();
        let error = file(&LinearTracker(source), "feedback", Some("EX"), &credential).unwrap_err();
        assert_eq!(error.code, ProblemCode::Tracker);
        assert!(!error.to_string().contains("DO_NOT_PRINT"), "{error}");
        assert!(
            !serde_json::to_string(&error)
                .unwrap()
                .contains("DO_NOT_PRINT")
        );
    }

    fn program(extra: &str) -> crate::program_registry::ProgramDefinition {
        let programs = crate::program_registry::Programs::of([toml::from_str(&format!(
            "version = 1\nprogram = \"EX\"\nlinear_team = \"EX\"\n{extra}"
        ))
        .unwrap()]);
        crate::program_registry::resolve(&programs, "EX").unwrap()
    }

    #[test]
    #[trace("FR-068-AC-1")]
    fn a_program_without_a_feedback_project_is_refused_naming_the_command_that_sets_it() {
        let error = feedback_project(&program("")).unwrap_err();
        assert_eq!(error.code, ProblemCode::NoFeedbackProject);
        assert_eq!(error.code.exit(), 2);
        assert!(
            error
                .message
                .contains("ix-board program set EX --feedback-project"),
            "{}",
            error.message
        );
        assert!(error.to_string().starts_with("no_feedback_project: "));
        assert_eq!(
            feedback_project(&program("feedback_project = \"Feedback\"\n")).unwrap(),
            "Feedback"
        );
    }

    #[test]
    #[trace("FR-068-AC-5")]
    fn exit_statuses_and_help_follow_the_exit_table() {
        use clap::CommandFactory;
        #[derive(clap::Parser)]
        struct Cli {
            #[command(subcommand)]
            command: Command,
        }
        let codes: Vec<u8> = [
            ProblemCode::NoFeedbackProject,
            ProblemCode::Invalid,
            ProblemCode::Tracker,
            ProblemCode::Ledger,
        ]
        .into_iter()
        .map(ProblemCode::exit)
        .collect();
        assert_eq!(codes, [2, 3, 4, 5]);
        let mut cli = Cli::command();
        let help = cli
            .find_subcommand_mut("report")
            .unwrap()
            .render_long_help()
            .to_string();
        for part in [
            "--kind",
            "--tool",
            "--invocation",
            "--expected",
            "--actual",
            "--symptom",
            "--program",
            "same kind, tool and symptom",
            "0 filed or linked",
            "2 the program sets no feedback project",
            "5 filed or linked but the",
            "never paste a credential value",
        ] {
            assert!(help.contains(part), "{part}: {help}");
        }
    }
}
