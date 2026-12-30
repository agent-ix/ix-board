// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Review records on the tracker ticket: `review post` writes one,
//! `review merge-ready` reads them for a merge decision and `review approval` reads which
//! account approved a change in the tracker.

mod approval;
mod caller;
mod diff;
mod gate;
mod post;
mod profile;
#[cfg(any(target_os = "linux", test))]
mod protected;
pub(crate) mod ready;
pub(crate) mod record;
mod sr_file;
pub(crate) mod stats;

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use chrono::{DateTime, Utc};
use clap::{Args, Subcommand, ValueEnum};
use ix_trace_rs::implements;
use serde::Serialize;

use crate::fleet::github::{MarkdownFile, PullRequestReads};
use crate::flow::PackDir;
use crate::program_registry::{Programs, recorded_risks};
use crate::tracker::{LinearTracker, Tracker};

pub use approval::ApprovalArgs;
pub use diff::{Diff, GitDiff};
pub use gate::GateArgs;
pub use post::{Collision, Kind, PostOutcome, PostRequest, Posted};
pub(crate) use profile::frontmatter;
pub use ready::{
    Artifact, Readiness, ReadyRequest, Reason, Required, RequiredBy, RequiredFrom, Requirements,
};
pub use record::Provenance;
pub(crate) use record::{Carrier, sr_id_losers};
pub(crate) use sr_file::cells;

/// Longest one GitHub request may take.
const GITHUB_TIMEOUT: Duration = Duration::from_secs(30);

/// Why a review command stopped before or while writing.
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
    /// The repository's assurance profiles could not be read.
    AssuranceProfile,
    /// The program plans that record the change's risk level could not be read.
    Plan,
}

impl Code {
    /// The process exit status, per the exit table in the help.
    #[implements("FR-066-AC-7", "FR-067-AC-5")]
    pub fn exit(self) -> u8 {
        match self {
            Self::GithubTarget
            | Self::Duplicate
            | Self::AlreadyReviewed
            | Self::NoReview
            | Self::Round => 2,
            Self::Invalid => 3,
            Self::Tracker | Self::ReadBack | Self::AssuranceProfile | Self::Plan => 4,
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

/// One exit-status table for both commands; the FRs and docs carry the same rows.
macro_rules! exit_table {
    () => {
        "\
Exit status:
  0  post: posted, read back, SR id unique     merge-ready: ready
  1  post: -                                   merge-ready: not ready
  2  post: refused, nothing posted             merge-ready: refused (GitHub target)
  3  post: invalid input, nothing posted       merge-ready: invalid input, pack or
                                               --repo-dir
  4  post: tracker failure, or posted and the  merge-ready: tracker failure, or the
     read-back failed (comment id given)       assurance profiles or the program
                                               plans were not read
  6  post: posted, SR id collision             merge-ready: -
  7  post: posted, SR file id not written      merge-ready: -"
    };
}

const POST_HELP: &str = concat!(
    "\
Record one review method's result, or one disposition round of it, as one marked
comment on the pull request's tracker ticket (Linear). Review records go to the
tracker only: a GitHub URL or owner/repo#n given as the ticket is refused.

Review (no --round): reads the SR file, allocates the SR id (highest SR-NNN on
the ticket plus one, or --first-id if higher; three digits at least), builds the
`<!-- reviewer ... -->` marker, the `**SR-NNN · #N · PASS|FAIL**` heading, the
findings table and the `+++ [reviewer data]` yaml block, posts it, adds the
has-review label, reads the comment back and checks it, re-reads the ticket to
check that no earlier reviewer record owns the same SR id, then writes the
allocated id into the SR file's frontmatter.

SR id ownership: for one repository on one ticket, an SR id belongs to the
earliest reviewer record that carries it (creation time, then comment id). A
later reviewer record with the same repository and SR id is a collision loser
and every reader ignores it; nothing is deleted. Allocation and the duplicate
check read live records only.

SR id collision (exit 6): this record lost its id to a concurrent post. Run the
same review post again: it allocates the next free id, or is refused as a
duplicate when the winner already records this PR, method and head.

Disposition round (--round N --mergeable yes|no): the SR id is the one the
ticket's reviewer record for this PR and method carries, and the SR file's id
must match it. Posts a `<!-- reviewer-dispositions ... pr=<repo>#<n> ... -->`
record.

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
disposition round with no review, already present, or not above the artifact's
latest round.

Invalid (exit 3, nothing posted): data that breaks the record rules (clean vs
findings, table ids or severities that differ from the data block, an empty
required field, a severity other than high or medium, a trace finding without
test_id/claimed_ac/correct_ac, an excerpt over 600 characters, a disposition set
other than the open findings, fixed without after_excerpt, another outcome
without reason, --mergeable yes while a finding stays still-open or a new one is
added); prose with a bare --- line,
a +++ line or a yaml fence; a malformed input.

Output: one JSON object
  {\"outcome\":\"posted|sr_id_collision|sr_file_not_updated\",\"ticket\",\"kind\",
   \"sr_id\",\"round\",\"comment_id\",\"pr\",\"head\",\"label\":\"present|added\",
   \"read_back\":\"passed\",\"sr_file_id_updated\",\"sr_file_error\"?,
   \"collision\"?:{\"winner_comment_id\",\"loser_comment_id\"}}
On a refusal or failure: {\"error\":<code>,\"message\",\"sr_id\"?,\"comment_id\"?}.

",
    exit_table!()
);

const READY_HELP: &str = concat!(
    "\
Say whether a pull request's review record on the tracker ticket allows a merge.
Reads the ticket's reviewer and reviewer-dispositions markers and the PR's
lead-record rebase and final-fix records. Checks, GitHub mergeability and CI are
not judged here.

Reasons (each named in 'reasons'):
  no_review_record              no reviewer record names this PR
  method_not_reviewed           a required method has no reviewer record for this PR,
                                or a declared one has none for --head (then
                                'reviewed_head' is the head of its latest review)
  invalid_record                a record for this PR is incomplete or unparseable
  sr_id_lost                    a reviewer record of this PR lost its SR id to an
                                earlier record (names both comment ids) and its
                                method has no live review of this PR; clears when
                                the review is posted again
  unbound_dispositions          a dispositions record naming this PR binds to no
                                live review
  artifact_without_dispositions an artifact with findings has no dispositions record
  finding_open                  a finding's latest outcome (highest round) is
                                still-open or missing, and no final-fix record on
                                the covered chain names it as SR-NNN/FND-NNN
  head_not_covered              --head is not covered from the reviewed head

Required methods ('required_methods', each with where it is 'from'):
  pack               'required_reviews' of the rule pack --pack or
                     IX_BOARD_FLOW_PACK names
  assurance_profile  the review_policy operations of the active AssuranceProfile
                     records in mode 'require' under spec/ of the repository, read
                     from GitHub at --head; read only with a pack, and then --pr
                     is <owner>/<repo>#<n>
  risk_level         the review_methods of the risk level the program plans record
                     for --ticket (`plan radius set --risk`), read only when the
                     pack names a risk record; the highest level when several plans
                     record one. A ticket no plan holds, or one with no level, adds
                     none. 'risk_level' names the level, ticket and program
  flag               --method; it adds a method and never removes one
'required_from' is 'pack' or, when no pack is named, 'flags': then only --method
counts. A declared method (pack or profile) needs a record for --head: its review
head, or the head of a disposition round recorded after it, covers --head. A
method matches a record whose method is the same text.

Live records: a reviewer record that lost its SR id to an earlier reviewer record
of the same repository (a collision loser) is ignored as a review and reported
as sr_id_lost until the review is posted again.

Binding: a dispositions record belongs to the live review with the same
repository, SR id and PR; without pr= it binds only when exactly one reviewer
record on the ticket carries that repository and SR id, loser or not. One that binds to nothing closes no finding.

Coverage: the reviewed head is the head= of the latest-created reviewer or bound
reviewer-dispositions record of this PR. A head is covered when it is the
reviewed head, or one step from a covered commit C by a rebase record with
exit=0 from C, or by a final-fix record from C whose `git diff --numstat` in
--repo-dir (a checkout of the PR's repository, by default the working directory)
adds at most one line and deletes at most one. Commit values must be
full hashes. A final-fix record closes the findings it names only when it is a
step of the chain that covers --head.

Output: one JSON object {\"ready\",\"ticket\",\"pr\",\"head\",\"reviewed_head\",
\"artifacts\",\"reasons\",\"required_from\",\"required_methods\",
\"assurance_profile_read\",\"risk_level\"?}, on stdout whether ready or not.

",
    exit_table!()
);

/// Review record commands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Record a review or a disposition round on the ticket.
    #[command(long_about = POST_HELP)]
    Post(Box<PostArgs>),
    /// Say whether a pull request's review record allows a merge.
    #[command(long_about = READY_HELP)]
    MergeReady(ReadyArgs),
    /// Refuse a merge command whose pull request's review record does not allow it.
    #[command(long_about = gate::HELP)]
    Gate(GateArgs),
    /// Count review methods, rounds and findings per ticket from the review records.
    #[command(long_about = STATS_HELP)]
    Stats(StatsArgs),
    /// Read from Linear's history which account approved a change by moving its issue.
    #[command(long_about = approval::HELP)]
    Approval(ApprovalArgs),
    /// Serve one host-pinned protected review operation from a private configuration.
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    ProtectedProvider {
        /// Owner-only JSON file defining the socket, runtime peer, mode and review scope.
        #[arg(long)]
        config: PathBuf,
    },
}

const STATS_HELP: &str = "\
Count, for each ticket, the live review records (by method), the disposition
rounds recorded for them, the findings they raised by severity and the findings
the fix rounds introduced (`new_findings` of a dispositions record) by severity.
Only the marker lines and data blocks of the records are read. A record that
cannot be read, or that lost its SR id to an earlier one, is listed under
'skipped' and counted nowhere.

Output: one JSON object {\"tickets\":[{\"ticket\",\"reviews\":[{\"sr_id\",\"pr\",
\"method\",\"findings\",\"rounds\",\"fix_introduced\"}],\"totals\",\"skipped\"}],
\"totals\",\"unreadable\":[{\"ticket\",\"error\"}]}; 'totals' holds reviews, rounds,
heads (the distinct pull request heads the reviews and dispositions name, each once) and head_keys, methods, findings and
fix_introduced. Exit status: 0, or 4 when a ticket cannot
be read (the others are still reported).";

/// `review stats` inputs.
#[derive(Args, Debug)]
pub struct StatsArgs {
    /// Tracker ticket key, such as TEAM-12; repeat for each ticket.
    #[arg(long = "ticket", required = true)]
    pub tickets: Vec<String>,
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
    /// Program for tracker request attribution; defaults to the verified caller's program.
    #[arg(long, value_parser = request_label)]
    pub program: Option<String>,
    /// Full server:workspace:tab for attribution; defaults to the verified caller's lane.
    #[arg(long, value_parser = request_lane)]
    pub lane: Option<String>,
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

fn request_label(value: &str) -> Result<String, String> {
    if crate::quota::safe_label(value) {
        Ok(value.to_owned())
    } else {
        Err("request attribution must be 1–160 safe label bytes".into())
    }
}

#[implements("FR-066-AC-13")]
fn request_lane(value: &str) -> Result<String, String> {
    if value.len() <= 160
        && !value.chars().any(char::is_control)
        && crate::relay_address::is_valid(value)
    {
        Ok(value.to_owned())
    } else {
        Err("lane must be a full server:workspace:tab address of at most 160 bytes without control characters".into())
    }
}

#[implements("FR-031-AC-10", "FR-066-AC-13")]
fn post_caller(
    args: &PostArgs,
    mut attribution: crate::quota::RequestCaller,
    caller: Result<crate::program_registry::Caller, String>,
    programs: Result<Programs, String>,
) -> crate::quota::RequestCaller {
    let verified_lane = match &caller {
        Ok(crate::program_registry::Caller::Lead(address)) => Some(address.clone()),
        _ => None,
    };
    // What the caller states comes before what is inferred.
    attribution.lane = args.lane.clone().or(attribution.lane).or(verified_lane);
    attribution.program = args.program.clone().or(attribution.program).or_else(|| {
        let programs = programs.ok()?;
        crate::program_registry::select(&programs, None, caller)
            .ok()
            .map(|program| program.name().to_owned())
    });
    attribution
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
    /// The pack that declares the required methods.
    #[command(flatten)]
    pub pack: PackDir,
    /// A method the review must have run besides the declared ones; repeat for each.
    #[arg(long = "method")]
    pub methods: Vec<String>,
    /// Checkout of the pull request's repository, where final-fix diffs are measured [default: .].
    #[arg(long)]
    pub repo_dir: Option<PathBuf>,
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

/// The module and ref `quoin module list` gives for `spec-artifacts-process`, as
/// `<module>@<ref>`: the entry's `ref` (git, github and git-subdir modules), else the `version`
/// of an npm module. Only that module's entry is read: another module whose entry has no `ref`
/// (a path module, an npm module) does not fail the listing.
#[implements("FR-066-AC-11")]
fn module_from_list(listing: &str) -> Result<String, String> {
    #[derive(serde::Deserialize)]
    struct Source {
        #[serde(rename = "type", default)]
        kind: String,
        #[serde(default)]
        version: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Plugin {
        name: String,
        #[serde(rename = "ref", default)]
        reference: Option<String>,
        #[serde(default)]
        source: Option<Source>,
    }
    #[derive(serde::Deserialize)]
    struct List {
        plugins: Vec<Plugin>,
    }
    let list: List =
        serde_json::from_str(listing).map_err(|e| format!("quoin module list: {e}"))?;
    let plugin = list
        .plugins
        .into_iter()
        .find(|p| p.name == "spec-artifacts-process")
        .ok_or_else(|| "quoin module list has no spec-artifacts-process".to_owned())?;
    let reference = plugin
        .reference
        .or_else(|| {
            plugin
                .source
                .filter(|source| source.kind == "npm")
                .and_then(|source| source.version)
        })
        .ok_or_else(|| {
            "quoin module list gives spec-artifacts-process no ref or version; pass --module"
                .to_owned()
        })?;
    Ok(format!("{}@{reference}", plugin.name))
}

fn detect_module() -> Result<String, String> {
    module_from_list(&command_output("quoin", &["module", "list"])?)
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

fn emit<T: Serialize>(out: &mut dyn Write, value: &T) {
    if let Ok(text) = serde_json::to_string(value) {
        let _ = writeln!(out, "{text}");
    }
}

fn fail(out: &mut dyn Write, err: &mut dyn Write, error: &ReviewError) -> u8 {
    let _ = writeln!(err, "{}", error.message);
    emit(out, error);
    error.code.exit()
}

/// Reads the `.md` files under `spec/` of a repository (`owner/name`) at a commit.
type ReadRecords<'a> = &'a dyn Fn(&str, &str) -> Result<Vec<MarkdownFile>, String>;

/// The tracker and repository a command runs against.
pub(crate) struct Env<'a> {
    pub tracker: &'a dyn Fn() -> Result<Box<dyn Tracker + 'a>, ReviewError>,
    pub diff: &'a dyn Fn(&Path) -> Box<dyn Diff>,
    pub records: ReadRecords<'a>,
    pub programs: &'a dyn Fn() -> Result<Programs, String>,
    pub gate: &'a dyn Fn(&GateArgs, &mut dyn Write) -> u8,
    pub clock: &'a dyn Fn() -> DateTime<Utc>,
}

fn run_post(args: &PostArgs, env: &Env<'_>) -> Result<Posted, ReviewError> {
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
    let tracker = (env.tracker)()?;
    let mut posted = post::post(&request, &sr, tracker.as_ref())?;
    post::write_sr_file(&mut posted, |text| {
        std::fs::write(&args.file, text)
            .map_err(|e| format!("cannot write {}: {e}", args.file.display()))
    });
    Ok(posted)
}

#[implements(
    "FR-067-AC-5",
    "FR-067-AC-9",
    "FR-067-AC-11",
    "FR-067-AC-12",
    "FR-081-AC-6"
)]
fn run_ready(args: ReadyArgs, env: &Env<'_>) -> Result<Readiness, ReviewError> {
    post::check_ticket_key(&args.ticket)?;
    let pack = args
        .pack
        .load()
        .map_err(|error| ReviewError::new(Code::Invalid, error.to_string()))?;
    let invalid = |error: String| ReviewError::new(Code::Invalid, error);
    let repository = args.pr.split('#').next().unwrap_or_default().to_owned();
    if pack.is_some() && !repository.contains('/') {
        return Err(invalid(format!(
            "--pr {} does not say whose repository it is: with a pack name it as <owner>/<repo>#<n>",
            args.pr
        )));
    }
    if pack.is_some() && !record::is_full_hash(&args.head) {
        return Err(invalid(
            "head must be a full lowercase 40-character commit hash".to_owned(),
        ));
    }
    let diff = match &args.repo_dir {
        Some(dir) => {
            GitDiff::of(dir, &repository).map_err(invalid)?;
            (env.diff)(dir)
        }
        None => (env.diff)(Path::new(".")),
    };
    let ticket = args.ticket.clone();
    let requirements = Requirements::read(
        pack.as_ref(),
        || (env.records)(&repository, &args.head),
        || {
            let programs = (env.programs)()?;
            recorded_risks(&programs, |planned| planned.eq_ignore_ascii_case(&ticket))
                .map_err(|error| error.to_string())
        },
        &args.methods,
    )?;
    let request = ReadyRequest {
        ticket: args.ticket,
        pr: args.pr,
        head: args.head,
        requirements,
    };
    ready::merge_ready(&request, (env.tracker)()?.as_ref(), diff.as_ref())
}

fn run_stats(args: &StatsArgs, env: &Env<'_>, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    for key in &args.tickets {
        if let Err(error) = post::check_ticket_key(key) {
            return fail(out, err, &error);
        }
    }
    let tracker = match (env.tracker)() {
        Ok(tracker) => tracker,
        Err(error) => return fail(out, err, &error),
    };
    let report = stats::report(tracker.as_ref(), &args.tickets);
    emit(out, &report);
    stats::exit_status(&report)
}

fn run_approval(
    args: &ApprovalArgs,
    env: &Env<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let evidence = match args.expiry((env.clock)()) {
        Ok(expiry) => match (env.tracker)() {
            Ok(tracker) => approval::read(args, expiry, tracker.as_ref(), env.clock),
            Err(error) => return fail(out, err, &error),
        },
        Err(refusal) => Err(refusal),
    };
    match evidence {
        Ok(evidence) => {
            emit(out, &evidence);
            0
        }
        Err(refusal) => {
            let message = refusal.to_string();
            let _ = writeln!(err, "{message}");
            emit(
                out,
                &serde_json::json!({"error": refusal, "message": message}),
            );
            refusal.exit()
        }
    }
}

/// Run a parsed command against the given tracker and repository; JSON on `out`.
#[implements(
    "FR-066-AC-7",
    "FR-066-AC-8",
    "FR-066-AC-10",
    "FR-067-AC-5",
    "FR-067-AC-6"
)]
pub(crate) fn run_with(
    command: Command,
    env: &Env<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    match command {
        Command::Post(args) => match run_post(&args, env) {
            Ok(posted) => {
                if posted.outcome != PostOutcome::Posted {
                    let _ = writeln!(
                        err,
                        "posted {} as {}, outcome {:?}",
                        posted.comment_id, posted.sr_id, posted.outcome
                    );
                }
                emit(out, &posted);
                posted.outcome.exit()
            }
            Err(error) => fail(out, err, &error),
        },
        Command::MergeReady(args) => match run_ready(args, env) {
            Ok(readiness) => {
                emit(out, &readiness);
                if readiness.ready { 0 } else { 1 }
            }
            Err(error) => fail(out, err, &error),
        },
        Command::Gate(args) => (env.gate)(&args, err),
        Command::Stats(args) => run_stats(&args, env, out, err),
        Command::Approval(args) => run_approval(&args, env, out, err),
        #[cfg(target_os = "linux")]
        Command::ProtectedProvider { config } => match protected::serve(&config) {
            Ok(()) => 0,
            Err(error) => {
                let _ = writeln!(err, "{error}");
                4
            }
        },
    }
}

/// Run a parsed review command against Linear and the local repository.
#[implements("FR-066-AC-13")]
pub fn run(command: Command) -> ExitCode {
    let request_caller = match &command {
        Command::Post(args) => Some(post_caller(
            args,
            crate::quota::RequestCaller::from_process(),
            caller::discover(),
            Programs::load().map_err(|error| error.to_string()),
        )),
        _ => None,
    };
    let tracker = || -> Result<Box<dyn Tracker>, ReviewError> {
        crate::LinearGraphQlSource::from_env()
            .map(|source| {
                let source = match &request_caller {
                    Some(caller) => source.with_request_caller(caller.clone()),
                    None => source,
                };
                Box::new(LinearTracker(source)) as Box<dyn Tracker>
            })
            .map_err(|e| ReviewError::new(Code::Tracker, e.to_string()))
    };
    let diff = |dir: &Path| -> Box<dyn Diff> { Box::new(GitDiff(dir.to_path_buf())) };
    let records = |repository: &str, commit: &str| {
        PullRequestReads::live(GITHUB_TIMEOUT).markdown_files(repository, commit, profile::RECORDS)
    };
    let programs = || Programs::load().map_err(|error| error.to_string());
    let env = Env {
        tracker: &tracker,
        diff: &diff,
        records: &records,
        programs: &programs,
        gate: &|args, err| gate::run(args, err),
        clock: &|| DateTime::from(std::time::SystemTime::now()),
    };
    ExitCode::from(run_with(
        command,
        &env,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    ))
}

#[cfg(test)]
pub(crate) mod tests;
