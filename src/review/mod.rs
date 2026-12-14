// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Review records on the tracker ticket: `review post` writes one,
//! `review merge-ready` reads them for a merge decision.

mod post;
mod ready;
mod record;
mod sr_file;
mod tracker;

use std::{path::PathBuf, process::ExitCode};

use clap::{Args, Subcommand, ValueEnum};
use ix_trace_rs::implements;
use serde::Serialize;

pub use post::{Kind, PostRequest, Posted};
pub use ready::{Artifact, Readiness, ReadyRequest, Reason};
pub use record::Provenance;
pub use tracker::{Diff, GitDiff, LabelChange, LinearTracker, Ticket, Tracker};

/// Why a review command stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The target was GitHub, not the tracker.
    GithubTarget,
    /// An input or the SR file breaks a record rule.
    Invalid,
    /// The same record is already on the ticket.
    Duplicate,
    /// The method is already reviewed for the pull request at another head.
    AlreadyReviewed,
    /// A disposition round has no review to dispose.
    NoReview,
    /// A disposition round is not above the artifact's latest round.
    Round,
    /// The tracker could not be read or written.
    Tracker,
    /// The posted comment did not read back as sent.
    ReadBack,
}

impl Code {
    fn exit(self) -> u8 {
        match self {
            Self::Tracker | Self::ReadBack => 4,
            _ => 2,
        }
    }
}

/// A refusal or failure with its stable code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct ReviewError {
    /// Stable code.
    #[serde(rename = "error")]
    pub code: Code,
    /// What happened.
    pub message: String,
    /// The SR identifier concerned, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sr_id: Option<String>,
    /// The comment concerned, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_id: Option<String>,
}

impl ReviewError {
    pub(crate) fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            sr_id: None,
            comment_id: None,
        }
    }
}

const POST_HELP: &str = "\
Record one review method's result, or one disposition round of it, as one marked
comment on the pull request's tracker ticket (Linear). Review records go to the
tracker only: a GitHub URL or owner/repo#n given as the ticket is refused.

Review (no --round): reads the SR file, allocates the SR id (highest SR-NNN on
the ticket plus one, or --first-id if higher; three digits at least), builds the
`<!-- reviewer ... -->` marker, the `**SR-NNN · #N · PASS|FAIL**` heading, the
findings table and the `+++ [reviewer data]` yaml block, posts it, adds the
has-review label, reads the comment back and checks it, then writes the
allocated id into the SR file's frontmatter.

Disposition round (--round N --mergeable yes|no): the SR id is the one the
ticket's reviewer record for this PR and method carries, and the SR file's id
must match it. Posts a `<!-- reviewer-dispositions ... -->` record.

SR file sections read (a quire SpecReview):
  ## Summary                              prose after the heading
  ## Findings                             ID | Severity | Summary | Refs table;
                                          a '(placeholder)' row marks a clean review
  ## Review data                          one ```yaml block: clean, scope, findings,
                                          bindings, exactly as posted (review only)
  ## Dispositions (round N)               one ```yaml block: dispositions and, when
                                          the round found a defect, new_findings
  ## New findings (disposition pass N)    table of the round's new findings
  ## Notes                                optional, posted as one 'Notes:' line

Refused (exit 2, nothing posted): a GitHub target; a record for the same PR,
method and head (duplicate) or for the same PR and method at another head; a
disposition round already present or not above the artifact's latest round;
data that breaks the record rules (clean vs findings, table ids or severities
that differ from the data block, an empty required field, a severity other than
high or medium, a trace finding without test_id/claimed_ac/correct_ac, an excerpt
over 600 characters, a disposition set other than the open findings, fixed
without after_excerpt, another outcome without reason, --mergeable yes while a
finding stays still-open or a new one is added); prose with a bare --- line, a
+++ line or a yaml fence.

Output: one JSON object
  {\"ticket\",\"kind\",\"sr_id\",\"round\",\"comment_id\",\"pr\",\"head\",
   \"label\":\"present|added\",\"read_back\":\"passed\",\"sr_file_id_updated\"}
On failure: {\"error\":<code>,\"message\",\"sr_id\"?,\"comment_id\"?}; exit 2 for a
refusal, 4 when the tracker fails or the read-back does not match.";

const READY_HELP: &str = "\
Say whether a pull request's review record on the tracker ticket allows a merge.
Reads the ticket's reviewer and reviewer-dispositions markers for this PR and its
lead-record rebase and final-fix records. Checks, GitHub mergeability and CI are
not judged here.

Reasons (each named in 'reasons'):
  no_review_record              no reviewer record names this PR
  method_not_reviewed           a --method has no reviewer record for this PR
  invalid_record                a record for this PR is incomplete or unparseable,
                                or a second reviewer record for one artifact
  artifact_without_dispositions an artifact with findings has no dispositions record
  finding_open                  a finding's latest outcome (highest round) is
                                still-open or missing, and no final-fix record
                                names it as SR-NNN/FND-NNN
  head_not_covered              --head is not covered from the reviewed head

Coverage: the reviewed head is the head= of the latest-created reviewer or
reviewer-dispositions record of this PR. A head is covered when it is the
reviewed head, or one step from a covered commit C by a rebase record with
exit=0 from C, or by a final-fix record from C whose `git diff --numstat` in
--repo-dir adds at most one line and deletes at most one.

Output: one JSON object {\"ready\",\"ticket\",\"pr\",\"head\",\"reviewed_head\",
\"artifacts\",\"reasons\"}. Exit 0 when ready, 1 when not ready, 2 for a refused
input (a GitHub target), 3 for an invalid input, 4 when the tracker fails.";

/// Review record commands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Record a review or a disposition round on the ticket.
    #[command(long_about = POST_HELP)]
    Post(PostArgs),
    /// Say whether a pull request's review record allows a merge.
    #[command(long_about = READY_HELP)]
    MergeReady(ReadyArgs),
}

/// The primary language a method reviewed.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Lang {
    /// Rust.
    Rust,
    /// TypeScript.
    Ts,
    /// Python.
    Py,
    /// Specification.
    Spec,
}

/// `yes` or `no`.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum YesNo {
    /// Yes.
    Yes,
    /// No.
    No,
}

/// `review post` inputs.
#[derive(Args, Debug)]
pub struct PostArgs {
    /// Tracker ticket key, such as TEAM-12. GitHub targets are refused.
    #[arg(long)]
    pub ticket: String,
    /// Pull request as <repo>#<n> (or <owner>/<repo>#<n>).
    #[arg(long)]
    pub pr: String,
    /// Review method, such as code-review, gap-analysis or spec-review/integrity.
    #[arg(long)]
    pub method: String,
    /// Full commit hash reviewed (or checked, for a disposition round).
    #[arg(long)]
    pub head: String,
    /// The SpecReview file the method wrote.
    #[arg(long)]
    pub file: PathBuf,
    /// Repository as <owner>/<name>.
    #[arg(long)]
    pub repo: String,
    /// Primary language reviewed; required for a review.
    #[arg(long, value_enum)]
    pub lang: Option<Lang>,
    /// Reviewer model id.
    #[arg(long)]
    pub model: String,
    /// Reviewer run id, the same on every record of one reviewer invocation.
    #[arg(long)]
    pub run: String,
    /// Disposition round; omit for a review.
    #[arg(long)]
    pub round: Option<u64>,
    /// Whole-PR mergeability after this disposition round.
    #[arg(long, value_enum)]
    pub mergeable: Option<YesNo>,
    /// First SR id of the brief's range, such as SR-040.
    #[arg(long)]
    pub first_id: Option<String>,
    /// public or private; read with `gh repo view` when omitted.
    #[arg(long)]
    pub visibility: Option<String>,
    /// quoin version; read with `quoin --version` when omitted.
    #[arg(long)]
    pub quoin: Option<String>,
    /// <module>@<ref>; read from `quoin module list` (spec-artifacts-process) when omitted.
    #[arg(long)]
    pub module: Option<String>,
}

/// `review merge-ready` inputs.
#[derive(Args, Debug)]
pub struct ReadyArgs {
    /// Tracker ticket key, such as TEAM-12. GitHub targets are refused.
    #[arg(long)]
    pub ticket: String,
    /// Pull request as <repo>#<n> (or <owner>/<repo>#<n>).
    #[arg(long)]
    pub pr: String,
    /// Full commit hash to merge.
    #[arg(long)]
    pub head: String,
    /// A method the review must have run; repeat for each.
    #[arg(long = "method")]
    pub methods: Vec<String>,
    /// Repository checkout used to measure final-fix diffs.
    #[arg(long, default_value = ".")]
    pub repo_dir: PathBuf,
}

fn command_output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{program} {} failed", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn detect_module() -> Result<String, String> {
    #[derive(serde::Deserialize)]
    struct Plugin {
        name: String,
        #[serde(rename = "ref")]
        reference: String,
    }
    #[derive(serde::Deserialize)]
    struct List {
        plugins: Vec<Plugin>,
    }
    let list: List = serde_json::from_str(&command_output("quoin", &["module", "list"])?)
        .map_err(|e| format!("quoin module list: {e}"))?;
    list.plugins
        .into_iter()
        .find(|p| p.name == "spec-artifacts-process")
        .map(|p| format!("{}@{}", p.name, p.reference))
        .ok_or_else(|| "quoin module list has no spec-artifacts-process".into())
}

fn provenance(args: &PostArgs) -> Result<Provenance, ReviewError> {
    let detect = |given: &Option<String>, f: &dyn Fn() -> Result<String, String>| {
        given
            .clone()
            .map_or_else(f, Ok)
            .map_err(|e| ReviewError::new(Code::Invalid, e))
    };
    let visibility = detect(&args.visibility, &|| {
        command_output(
            "gh",
            &[
                "repo",
                "view",
                &args.repo,
                "--json",
                "visibility",
                "-q",
                ".visibility",
            ],
        )
        .map(|v| v.to_ascii_lowercase())
    })?;
    if !matches!(visibility.as_str(), "public" | "private") {
        return Err(ReviewError::new(
            Code::Invalid,
            "visibility must be public or private",
        ));
    }
    let quoin = detect(&args.quoin, &|| {
        command_output("quoin", &["--version"])
            .map(|v| v.split_whitespace().last().unwrap_or_default().to_owned())
    })?;
    let module = detect(&args.module, &detect_module)?;
    Ok(Provenance {
        repo: args.repo.clone(),
        visibility,
        quoin,
        module,
        model: args.model.clone(),
        run: args.run.clone(),
    })
}

fn emit<T: Serialize>(value: &T) {
    match serde_json::to_string(value) {
        Ok(text) => println!("{text}"),
        Err(e) => eprintln!("{e}"),
    }
}

fn fail(error: &ReviewError) -> ExitCode {
    eprintln!("{}", error.message);
    emit(error);
    ExitCode::from(error.code.exit())
}

fn tracker() -> Result<LinearTracker, ReviewError> {
    crate::LinearGraphQlSource::from_env()
        .map(LinearTracker)
        .map_err(|e| ReviewError::new(Code::Tracker, e.to_string()))
}

fn run_post(args: &PostArgs) -> Result<Posted, ReviewError> {
    post::check_ticket_key(&args.ticket)?;
    let first_id = args
        .first_id
        .as_deref()
        .map(|id| {
            record::sr_number(id).ok_or_else(|| {
                ReviewError::new(Code::Invalid, format!("--first-id {id} is not SR-NNN"))
            })
        })
        .transpose()?;
    let text = std::fs::read_to_string(&args.file).map_err(|e| {
        ReviewError::new(
            Code::Invalid,
            format!("cannot read {}: {e}", args.file.display()),
        )
    })?;
    let sr = sr_file::SrFile::parse(&text).map_err(|e| ReviewError::new(Code::Invalid, e))?;
    let request = PostRequest {
        ticket: args.ticket.clone(),
        pr: args.pr.clone(),
        method: args.method.clone(),
        head: args.head.clone(),
        lang: args
            .lang
            .and_then(|l| l.to_possible_value())
            .map(|v| v.get_name().to_owned()),
        provenance: provenance(args)?,
        first_id,
        round: args.round,
        mergeable: args.mergeable.map(|m| matches!(m, YesNo::Yes)),
    };
    let posted = post::post(&request, &sr, &tracker()?)?;
    if let Some(text) = &posted.sr_file_text {
        std::fs::write(&args.file, text).map_err(|e| {
            let mut error = ReviewError::new(
                Code::Invalid,
                format!(
                    "posted {}, but cannot write its id into {}: {e}",
                    posted.sr_id,
                    args.file.display()
                ),
            );
            error.comment_id = Some(posted.comment_id.clone());
            error.sr_id = Some(posted.sr_id.clone());
            error
        })?;
    }
    Ok(posted)
}

/// Run a parsed review command; JSON on stdout.
#[implements("FR-066-AC-7", "FR-066-AC-8", "FR-067-AC-5", "FR-067-AC-6")]
pub fn run(command: Command) -> ExitCode {
    match command {
        Command::Post(args) => match run_post(&args) {
            Ok(posted) => {
                emit(&posted);
                ExitCode::SUCCESS
            }
            Err(error) => fail(&error),
        },
        Command::MergeReady(args) => {
            let request = ReadyRequest {
                ticket: args.ticket,
                pr: args.pr,
                head: args.head,
                methods: args.methods,
            };
            let result = post::check_ticket_key(&request.ticket)
                .and_then(|()| tracker())
                .and_then(|t| ready::merge_ready(&request, &t, &GitDiff(args.repo_dir)));
            match result {
                Ok(readiness) => {
                    emit(&readiness);
                    if readiness.ready {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(1)
                    }
                }
                Err(error) if error.code == Code::Invalid => {
                    eprintln!("{}", error.message);
                    emit(&error);
                    ExitCode::from(3)
                }
                Err(error) => fail(&error),
            }
        }
    }
}

#[cfg(test)]
mod tests;
