// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review gate`: refuses a shell command that merges a pull request whose review record does not
//! allow it, or for which that cannot be told (FR-072). It reads one plain form of a merge and
//! refuses every other command that mentions one, so it never has to understand a shell.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use clap::Args;
use ix_trace_rs::implements;
use serde::Deserialize;

use super::diff::GitDiff;
use super::profile;
use super::ready::{self, ReadyRequest, Requirements};
use super::record::{self, Records};
use crate::fleet::github::{ChangePullRequest, MarkdownFile, PullRequestReads};
use crate::fleet::pr_identity::contains_ticket;
use crate::flow::pack::Pack;
use crate::flow::{NO_PACK, PackDir, sources};
use crate::program_registry::{Programs, recorded_risks};

const INPUT_TIMEOUT: Duration = Duration::from_secs(5);
const MODE_VARIABLE: &str = "IX_BOARD_MERGE_GATE";
const REFUSED: u8 = 2;
/// GitHub's mutations that merge a pull request or arrange for it, lowercased.
const MERGE_MUTATIONS: [&str; 3] = [
    "mergepullrequest",
    "enablepullrequestautomerge",
    "enqueuepullrequest",
];

pub(super) const HELP: &str = "\
Refuse a shell command that merges a pull request whose review record does not
allow it. Made to run as a Claude Code PreToolUse hook on the Bash tool: it reads
the hook event on stdin, or the command line given with --command.

A command that does not mention a merge is allowed at once. It mentions one when,
with quotes, backslashes and line continuations removed, it has the word `gh` and
the word `merge`, the text `/merge` or a GitHub merge mutation.

A command that mentions a merge must be the plain form, alone or as the last step
of an `&&` chain of plain commands:
  gh pr merge <N> -R <owner>/<repo> [--squash|--merge|--rebase] [--admin]
    --match-head-commit <full sha>
Every other one is refused, also when it only speaks of a merge.

The plain form is judged as `review merge-ready` does, with the review methods the
rule pack and the repository's assurance profiles require, on every ticket that
has a review record of the pull request. When the pack names a risk record, the
methods of the highest risk level the program plans record for a ticket the pull
request's title or branch names are required too. The sha must be its current
head.

Refused when it cannot tell: no pack, an unreadable event, pull request, assurance
profile, program plan or record, a recorded risk level the pack does not declare,
or no answer in --timeout.

The gate guards the direct path only. It does not see a merge whose words come
from variables, an alias, a script, another program or the web page. `flow check`
shows which merged changes had no review, whatever path the merge took.

One line per reason on stderr. With IX_BOARD_MERGE_GATE=report-only the lines are
the same and the command is allowed.

Exit status:
  0  no merge mentioned, the merge allowed, or report-only
  2  refused";

/// The answer to a command that mentions a merge in another form.
const PLAIN_FORM: &str = "use the plain form: gh pr merge <N> -R <owner>/<repo> --squash --admin \
     --match-head-commit <full sha>. A command with the words gh and merge is refused in any other \
     form, also when it merges nothing: run the parts apart";

/// `review gate` inputs.
#[derive(Args, Debug)]
pub struct GateArgs {
    /// The shell command line to judge; without it, a PreToolUse hook event is read on stdin.
    #[arg(long, value_name = "LINE")]
    pub command: Option<String>,
    /// The pack that names the required review methods.
    #[command(flatten)]
    pub pack: PackDir,
    /// Checkout of the pull request's repository, where final-fix diffs are measured [default: .].
    /// A checkout of another repository is refused.
    #[arg(long, value_name = "DIR")]
    pub repo_dir: Option<PathBuf>,
    /// enforce or report-only.
    // Text, because a wrong value must not stop a command that merges nothing.
    #[arg(long, env = MODE_VARIABLE, default_value = "enforce")]
    pub mode: String,
    /// Refuse when there is no answer within this time. Keep it below the hook's own timeout.
    #[arg(long, default_value = "45s", value_parser = crate::agents::parse_duration)]
    pub timeout: u64,
}

/// The part of a PreToolUse event the gate reads. Claude Code sends more fields.
#[derive(Deserialize)]
struct Event {
    tool_name: String,
    #[serde(default)]
    tool_input: serde_json::Value,
}

/// A merge in the plain form.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Merge {
    /// `owner/name`.
    repository: String,
    number: u64,
    head: String,
}

/// What the gate reads from GitHub and the tracker.
pub(super) trait Reads {
    /// The pull request.
    fn pull_request(&self, repository: &str, number: u64) -> Result<ChangePullRequest, String>;
    /// The files of `repository` that may be assurance profiles, at `commit`.
    fn profiles(&self, repository: &str, commit: &str) -> Result<Vec<MarkdownFile>, String>;
    /// The records of every ticket with a record that names it, by ticket.
    fn records(&self, pr: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String>;
    /// Every program document, whose plans record the risk levels of changes.
    fn programs(&self) -> Result<Programs, String>;
}

struct Live(PullRequestReads);

impl Reads for Live {
    fn pull_request(&self, repository: &str, number: u64) -> Result<ChangePullRequest, String> {
        // Only the installed owning applicability adapter can qualify an operating merge.
        super::lifecycle::ports::require_current_owner().map_err(|e| e.to_string())?;
        self.0.change_pull_request(repository, number)
    }

    fn profiles(&self, repository: &str, commit: &str) -> Result<Vec<MarkdownFile>, String> {
        self.0.markdown_files(repository, commit, profile::RECORDS)
    }

    fn records(&self, pr: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String> {
        let linear = crate::LinearGraphQlSource::from_env().map_err(|error| error.to_string())?;
        sources::review_records(&linear, std::slice::from_ref(pr))
    }

    fn programs(&self) -> Result<Programs, String> {
        Programs::load().map_err(|error| error.to_string())
    }
}

/// `text` as a shell joins it: without line continuations, backslashes, quotes and the `$` of a
/// `$'...'`, in lowercase.
fn normalised(text: &str) -> String {
    let joined = text.replace("\\\r\n", "").replace("\\\n", "");
    let mut result = String::with_capacity(joined.len());
    let mut rest = joined.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '\'' | '"' | '\\' => {}
            '$' if matches!(rest.peek(), Some('\'' | '"')) => {}
            _ => result.extend(c.to_lowercase()),
        }
    }
    result
}

/// Whether `text` could be a merge by its words.
#[implements("FR-072-AC-1", "FR-072-AC-2")]
fn mentions_merge(text: &str) -> bool {
    let text = normalised(text);
    let has = |wanted: &str| {
        text.split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == wanted)
    };
    has("gh")
        && (has("merge")
            || text.contains("/merge")
            || MERGE_MUTATIONS.iter().any(|name| text.contains(name)))
}

/// Whether `word` means the same to a shell as it reads.
fn is_plain(word: &str) -> bool {
    word.chars()
        .all(|c| c.is_ascii_alphanumeric() || "_-./:=@%+,~^".contains(c))
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The merge a step makes when it is the plain form.
fn plain_merge(step: &str) -> Option<Merge> {
    let mut words = step
        .split([' ', '\t'])
        .filter(|word| !word.is_empty())
        .skip_while(|word| is_assignment(word));
    if [words.next()?, words.next()?, words.next()?] != ["gh", "pr", "merge"] {
        return None;
    }
    let number = words
        .next()
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))?;
    let (mut repository, mut head, mut how, mut admin) = (None, None, None, None);
    while let Some(word) = words.next() {
        let earlier = match word {
            "-R" => repository.replace(words.next().filter(|name| {
                name.split('/').filter(|part| !part.is_empty()).count() == 2
                    && name.matches('/').count() == 1
            })?),
            "--match-head-commit" => {
                head.replace(words.next().filter(|head| record::is_full_hash(head))?)
            }
            "--squash" | "--merge" | "--rebase" => how.replace(word),
            "--admin" => admin.replace(word),
            _ => return None,
        };
        if earlier.is_some() {
            return None;
        }
    }
    Some(Merge {
        repository: repository?.to_owned(),
        number: number.parse().ok()?,
        head: head?.to_owned(),
    })
}

/// The merge of a line that is the plain form, alone or as the last step of an `&&` chain of
/// plain commands that mention no merge.
#[implements("FR-072-AC-2", "FR-072-AC-3")]
fn plain_line(line: &str) -> Option<Merge> {
    let steps: Vec<&str> = line.trim().split("&&").collect();
    let (last, earlier) = steps.split_last()?;
    let plain = |step: &&str| {
        let mut words = step.split([' ', '\t']).filter(|word| !word.is_empty());
        words.clone().next().is_some() && words.all(is_plain)
    };
    if !steps.iter().all(plain) || earlier.iter().any(|step| mentions_merge(step)) {
        return None;
    }
    plain_merge(last)
}

/// Why `asked` may not run, one line per reason; empty when it may. An error is what could not be
/// told.
#[implements("FR-072-AC-4", "FR-072-AC-5", "FR-072-AC-9", "FR-081-AC-6")]
fn refusals(
    asked: &Merge,
    pack: &Pack,
    checkout: Option<&Path>,
    reads: &dyn Reads,
) -> Result<Vec<String>, String> {
    let pr = reads
        .pull_request(&asked.repository, asked.number)
        .map_err(|error| format!("the pull request was not read: {error}"))?;
    if pr.head != asked.head {
        return Ok(vec![format!(
            "the head {} is not the pull request's current head {}",
            asked.head, pr.head
        )]);
    }
    let diff = match checkout {
        Some(dir) => GitDiff::of(dir, &pr.repository)?,
        None => GitDiff(".".into()),
    };
    let requirements = Requirements::read(
        Some(pack),
        || reads.profiles(&pr.repository, &asked.head),
        || {
            // The changes of the pull request are the tickets its title or branch names.
            let named = |ticket: &str| {
                contains_ticket(&pr.title, ticket) || contains_ticket(&pr.head_ref, ticket)
            };
            recorded_risks(&reads.programs()?, named).map_err(|error| error.to_string())
        },
        &[],
    )
    .map_err(|error| error.to_string())?;
    let records = reads
        .records(&pr)
        .map_err(|error| format!("the review records were not read: {error}"))?;
    let request = ReadyRequest {
        ticket: String::new(),
        pr: format!("{}#{}", pr.repository, pr.number),
        head: asked.head.clone(),
        requirements,
    };
    ready::reasons_across(&request, &records, &diff)
        .map(|reasons| reasons.iter().map(ToString::to_string).collect())
        .map_err(|error| error.to_string())
}

/// The answer of `work`, or why there is none: it took longer than `timeout`, or it ended without
/// one. Late work is left behind: the process ends right after.
fn within<T: Send + 'static>(
    timeout: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_timeout(timeout).map_err(|error| match error {
        mpsc::RecvTimeoutError::Timeout => {
            format!("there was no answer within {} seconds", timeout.as_secs())
        }
        mpsc::RecvTimeoutError::Disconnected => "the gate stopped without an answer".to_owned(),
    })
}

/// The refusals of a command line: `None` when it does not mention a merge.
#[implements("FR-072-AC-1", "FR-072-AC-2", "FR-072-AC-5")]
fn judge(
    line: &str,
    args: &GateArgs,
    reads: impl FnOnce() -> Box<dyn Reads> + Send + 'static,
) -> Option<Vec<String>> {
    if !mentions_merge(line) {
        return None;
    }
    let Some(merge) = plain_line(line) else {
        return Some(vec![PLAIN_FORM.to_owned()]);
    };
    let name = format!("{}#{}", merge.repository, merge.number);
    let pack = args.pack.clone();
    let checkout = args.repo_dir.clone();
    let answer = within(Duration::from_secs(args.timeout), move || {
        let pack = pack
            .load()
            .map_err(|error| error.to_string())?
            .ok_or(NO_PACK)?;
        refusals(&merge, &pack, checkout.as_deref(), reads().as_ref())
    });
    let lines = match answer {
        Ok(Ok(reasons)) => reasons,
        Ok(Err(unread)) | Err(unread) => vec![unread],
    };
    Some(
        lines
            .iter()
            .map(|reason| format!("{name}: {reason}"))
            .collect(),
    )
}

/// The command line of a hook event; `None` when the event is of another tool.
#[implements("FR-072-AC-1", "FR-072-AC-5")]
fn event_command(input: impl Read + Send + 'static) -> Result<Option<String>, String> {
    let event: Event = crate::hook_input::read(input, INPUT_TIMEOUT)
        .map_err(|error| format!("the hook event was not read: {error}"))?;
    if event.tool_name != "Bash" {
        return Ok(None);
    }
    event
        .tool_input
        .get("command")
        .and_then(serde_json::Value::as_str)
        .map(|command| Some(command.to_owned()))
        .ok_or_else(|| "the hook event was not read: tool_input has no command".to_owned())
}

/// Judges the command and returns the exit status; reasons go to `err`.
#[implements("FR-072-AC-1", "FR-072-AC-6")]
pub(super) fn run_with(
    args: &GateArgs,
    input: impl Read + Send + 'static,
    reads: impl FnOnce() -> Box<dyn Reads> + Send + 'static,
    err: &mut dyn Write,
) -> u8 {
    let command = match &args.command {
        Some(line) => Ok(Some(line.clone())),
        None => event_command(input),
    };
    let lines = match command {
        Ok(None) => return 0,
        Ok(Some(line)) => match judge(&line, args, reads) {
            None => return 0,
            Some(lines) => lines,
        },
        Err(reason) => vec![reason],
    };
    let report_only = args.mode == "report-only";
    if !report_only && args.mode != "enforce" {
        let _ = writeln!(
            err,
            "the mode {} is neither enforce nor report-only: enforcing",
            args.mode
        );
    }
    for line in &lines {
        let _ = writeln!(err, "{line}");
    }
    if lines.is_empty() || report_only {
        0
    } else {
        REFUSED
    }
}

/// Runs the gate on standard input against GitHub and the tracker.
pub(super) fn run(args: &GateArgs, err: &mut dyn Write) -> u8 {
    let timeout = Duration::from_secs(args.timeout);
    run_with(
        args,
        std::io::stdin(),
        move || Box::new(Live(PullRequestReads::live(timeout))),
        err,
    )
}

#[cfg(test)]
#[path = "gate_tests.rs"]
mod tests;
