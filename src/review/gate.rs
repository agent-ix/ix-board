// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review gate`: refuses a shell command that merges a pull request whose review record does not
//! allow it, or for which that cannot be told (FR-072).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use clap::Args;
use ix_trace_rs::implements;
use serde::Deserialize;

use super::diff::{Diff, GitDiff};
use super::ready::{self, ReadyRequest, Requirements};
use super::record::{self, Records};
use super::shell::{self, Word};
use crate::fleet::github::{ChangePullRequest, PullRequestReads, parse_pull_request_url};
use crate::flow::{NO_PACK, PackDir, sources};

const INPUT_TIMEOUT: Duration = Duration::from_secs(5);
const MODE_VARIABLE: &str = "IX_BOARD_MERGE_GATE";
const REFUSED: u8 = 2;

pub(super) const HELP: &str = "\
Refuse a shell command that merges a pull request whose review record does not
allow it. Made to run as a Claude Code PreToolUse hook on the Bash tool: it reads
the hook event on stdin, or the command line given with --command.

It finds each `gh pr merge` in the command and judges it as `review merge-ready`
does, with the review methods the rule pack requires, on every ticket that has a
review record of the pull request. A command without one is allowed at once.

A merge must name the pull request by number with -R <owner>/<repo> or by URL,
and the head with --match-head-commit <full sha>, each written out.

Refused when it cannot tell: no pack, a merge that does not name its pull request
or head, an unreadable event, pull request or record, or no answer in --timeout.
Not recognised: an alias, a script, `gh api`, another tool, words from variables.

One line per reason on stderr. With IX_BOARD_MERGE_GATE=report-only the lines are
the same and the command is allowed.

Exit status:
  0  no merge in the command, every merge allowed, or report-only
  2  refused (Claude Code blocks the tool call and shows the reasons)";

/// `review gate` inputs.
#[derive(Args, Debug)]
pub struct GateArgs {
    /// The shell command line to judge; without it, a PreToolUse hook event is read on stdin.
    #[arg(long, value_name = "LINE")]
    pub command: Option<String>,
    /// The pack that names the required review methods.
    #[command(flatten)]
    pub pack: PackDir,
    /// Checkout of the repository: its assurance profiles add methods, and final-fix diffs are
    /// measured there. Without it no profile is read and diffs are measured in the working
    /// directory.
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

/// A merge a command line holds.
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
    /// The records of every ticket with a record that names it, by ticket.
    fn records(&self, pr: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String>;
}

/// The live sources, each opened when it is first needed.
struct Live {
    timeout: Duration,
}

impl Reads for Live {
    fn pull_request(&self, repository: &str, number: u64) -> Result<ChangePullRequest, String> {
        PullRequestReads::live(self.timeout).change_pull_request(repository, number)
    }

    fn records(&self, pr: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String> {
        let linear = crate::LinearGraphQlSource::from_env().map_err(|error| error.to_string())?;
        sources::review_records(&linear, std::slice::from_ref(pr))
    }
}

/// The flags of `gh pr merge`, long and short, and whether each takes a value.
const FLAGS: [(&str, Option<char>, bool); 14] = [
    ("repo", Some('R'), true),
    ("body", Some('b'), true),
    ("body-file", Some('F'), true),
    ("subject", Some('t'), true),
    ("author-email", Some('A'), true),
    ("match-head-commit", None, true),
    ("admin", None, false),
    ("auto", None, false),
    ("disable-auto", None, false),
    ("delete-branch", Some('d'), false),
    ("merge", Some('m'), false),
    ("rebase", Some('r'), false),
    ("squash", Some('s'), false),
    ("help", Some('h'), false),
];

/// Reads one `-` word of a `gh pr merge`: the last flag it names, with its value when it takes
/// one. The value is the rest of the word or the next one.
fn flag<'a>(
    word: &Word,
    rest: &mut impl Iterator<Item = &'a Word>,
) -> Result<(&'static str, Option<Word>), String> {
    let unknown = || format!("gh pr merge has no flag {}", word.text);
    let mut value = |name: &'static str, inline: Option<&str>| {
        let value = match inline {
            Some(text) => Word {
                text: text.to_owned(),
                expanded: word.expanded,
            },
            None => rest
                .next()
                .cloned()
                .ok_or_else(|| format!("--{name} has no value"))?,
        };
        Ok((name, Some(value)))
    };
    if let Some(long) = word.text.strip_prefix("--") {
        let (name, inline) = long
            .split_once('=')
            .map_or((long, None), |(name, value)| (name, Some(value)));
        return match FLAGS.iter().find(|(known, _, _)| *known == name) {
            Some((name, _, true)) => value(name, inline),
            Some((name, _, false)) => Ok((name, None)),
            None => Err(unknown()),
        };
    }
    let shorts = word.text.strip_prefix('-').unwrap_or_default();
    let mut last = Err(unknown());
    for (at, short) in shorts.char_indices() {
        match FLAGS.iter().find(|(_, known, _)| *known == Some(short)) {
            Some((name, _, true)) => {
                let attached = &shorts[at + short.len_utf8()..];
                let attached = attached.strip_prefix('=').unwrap_or(attached);
                return value(name, (!attached.is_empty()).then_some(attached));
            }
            Some((name, _, false)) => last = Ok((*name, None)),
            None => return Err(unknown()),
        }
    }
    last
}

/// The words after `gh pr merge` and the flags before them, or `None` when `words` hold no such
/// command.
fn merge_words(words: &[Word]) -> Option<Vec<&Word>> {
    let starts = words
        .iter()
        .enumerate()
        .filter(|(_, w)| w.program() == "gh");
    for (start, _) in starts {
        let mut rest = words[start + 1..].iter();
        let mut wanted = ["pr", "merge"].iter().peekable();
        let mut given = Vec::new();
        while let Some(word) = rest.next() {
            if word.text.starts_with('-') {
                given.push(word);
                if matches!(word.text.as_str(), "-R" | "--repo") {
                    given.extend(rest.next());
                }
            } else if wanted.next_if(|wanted| **wanted == word.text).is_none() {
                break;
            } else if wanted.peek().is_none() {
                given.extend(rest);
                return Some(given);
            }
        }
    }
    None
}

/// The merge a `gh pr merge` with these words makes: `None` when it merges nothing, else what it
/// does not say.
#[implements("FR-072-AC-2", "FR-072-AC-3")]
fn merge(words: &[&Word]) -> Option<Result<Merge, Vec<String>>> {
    let mut unread = Vec::new();
    let mut selector = None;
    let mut repository = None;
    let mut head = None;
    let mut rest = words.iter().copied();
    while let Some(word) = rest.next() {
        if !word.text.starts_with('-') {
            selector = Some(word.clone());
            continue;
        }
        match flag(word, &mut rest) {
            Ok(("help" | "disable-auto", _)) => return None,
            Ok(("repo", value)) => repository = value,
            Ok(("match-head-commit", value)) => head = value,
            Ok(_) => {}
            Err(reason) => unread.push(reason),
        }
    }
    let mut written = |name: &str, how: &str, word: Option<Word>| match word {
        Some(word) if !word.expanded => Some(word.text),
        Some(_) => {
            unread.push(format!(
                "the {name} comes from a shell expression, whose value is not known: {how}"
            ));
            None
        }
        None => {
            unread.push(format!("the {name} is not given: {how}"));
            None
        }
    };
    let head = written("head", "add --match-head-commit <full sha>", head);
    let selector = written("pull request", "name it by number or URL", selector);
    let (repository, number) = match selector {
        Some(url) if url.contains("://") => match parse_pull_request_url(&url) {
            Ok(key) => (
                Some(format!("{}/{}", key.owner, key.name)),
                Some(key.number),
            ),
            Err(reason) => {
                unread.push(format!("{url}: {reason}"));
                (None, None)
            }
        },
        selector => {
            let repository = written("repository", "add -R <owner>/<repo>", repository);
            let number = selector.and_then(|selector| {
                let number = selector.strip_prefix('#').unwrap_or(&selector).parse().ok();
                if number.is_none() {
                    unread.push(format!(
                        "{selector} is not a pull request number: name it by number or URL"
                    ));
                }
                number
            });
            (repository, number)
        }
    };
    let repository = repository.map(|name| {
        name.strip_prefix("https://github.com/")
            .or_else(|| name.strip_prefix("github.com/"))
            .unwrap_or(&name)
            .to_owned()
    });
    if let Some(name) = &repository
        && name.split('/').filter(|part| !part.is_empty()).count() != 2
    {
        unread.push(format!("the repository {name} is not <owner>/<repo>"));
    }
    if let Some(head) = &head
        && !record::is_full_hash(head)
    {
        unread.push(format!(
            "the head {head} is not a full lowercase 40-character commit hash"
        ));
    }
    Some(match (repository, number, head) {
        (Some(repository), Some(number), Some(head)) if unread.is_empty() => Ok(Merge {
            repository,
            number,
            head,
        }),
        _ => Err(unread),
    })
}

/// Whether `text` could hold a merge at all, so that nothing else is ever parsed.
fn mentions_merge(text: &str) -> bool {
    ["gh", "pr", "merge"].iter().all(|word| text.contains(word))
}

/// The merges in `line`, each with what it does not say.
#[implements("FR-072-AC-1", "FR-072-AC-2")]
fn merges(line: &str) -> Result<Vec<Result<Merge, Vec<String>>>, String> {
    let mut found = Vec::new();
    if !mentions_merge(line) {
        return Ok(found);
    }
    for words in shell::commands(line)? {
        if let Some(shell) = words.iter().position(Word::is_shell) {
            // The text is shorter than the line that holds it, so this ends.
            for word in &words[shell + 1..] {
                if word.text.len() < line.len() && word.text.contains(char::is_whitespace) {
                    found.extend(merges(&word.text)?);
                }
            }
        }
        found.extend(merge_words(&words).and_then(|words| merge(&words)));
    }
    Ok(found)
}

/// Why `asked` may not run, one line per reason; empty when it may.
#[implements("FR-072-AC-4", "FR-072-AC-5")]
fn refusals(
    asked: &Merge,
    requirements: &Requirements,
    reads: &dyn Reads,
    diff: &dyn Diff,
) -> Vec<String> {
    let name = format!("{}#{}", asked.repository, asked.number);
    let judged = reads
        .pull_request(&asked.repository, asked.number)
        .map_err(|error| format!("the pull request was not read: {error}"))
        .and_then(|pr| {
            let records = reads
                .records(&pr)
                .map_err(|error| format!("the review records were not read: {error}"))?;
            let request = ReadyRequest {
                ticket: String::new(),
                pr: format!("{}#{}", pr.repository, pr.number),
                head: asked.head.clone(),
                requirements: requirements.clone(),
            };
            ready::reasons_across(&request, &records, diff).map_err(|error| error.to_string())
        });
    match judged {
        Ok(reasons) => reasons
            .iter()
            .map(|reason| format!("{name}: {reason}"))
            .collect(),
        Err(reason) => vec![format!("{name}: {reason}")],
    }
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
        mpsc::RecvTimeoutError::Timeout => format!(
            "the review records were not read within {} seconds",
            timeout.as_secs()
        ),
        mpsc::RecvTimeoutError::Disconnected => "the gate stopped without an answer".to_owned(),
    })
}

/// The refusals of a command line: `None` when it holds no merge.
#[implements("FR-072-AC-1", "FR-072-AC-3", "FR-072-AC-5")]
fn judge(
    line: &str,
    args: &GateArgs,
    reads: impl FnOnce() -> Box<dyn Reads> + Send + 'static,
) -> Option<Vec<String>> {
    let found = match merges(line) {
        Ok(found) if found.is_empty() => return None,
        Ok(found) => found,
        Err(reason) => {
            return Some(vec![format!(
                "the command mentions a merge and cannot be read: {reason}"
            )]);
        }
    };
    let mut lines = Vec::new();
    let mut named = Vec::new();
    for merge in found {
        match merge {
            Ok(merge) => named.push(merge),
            Err(unread) => lines.extend(
                unread
                    .into_iter()
                    .map(|reason| format!("gh pr merge: {reason}")),
            ),
        }
    }
    if !lines.is_empty() {
        return Some(lines);
    }
    let pack = args.pack.clone();
    let checkout = args.repo_dir.clone();
    let timeout = Duration::from_secs(args.timeout);
    let answer = within(timeout, move || {
        let pack = match pack.load() {
            Ok(Some(pack)) => pack,
            Ok(None) => return vec![NO_PACK.to_owned()],
            Err(error) => return vec![error.to_string()],
        };
        let requirements = match Requirements::read(Some(&pack), checkout.as_deref(), &[]) {
            Ok(requirements) => requirements,
            Err(error) => return vec![error.to_string()],
        };
        let diff = GitDiff(checkout.unwrap_or_else(|| Path::new(".").to_path_buf()));
        let reads = reads();
        named
            .iter()
            .flat_map(|merge| refusals(merge, &requirements, reads.as_ref(), &diff))
            .collect()
    });
    Some(answer.unwrap_or_else(|reason| vec![reason]))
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
        move || Box::new(Live { timeout }),
        err,
    )
}

#[cfg(test)]
#[path = "gate_tests.rs"]
mod tests;
