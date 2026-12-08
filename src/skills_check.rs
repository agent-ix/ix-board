// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board skills check`: command references in skill files checked against the
//! ix-board and agent-msg command trees (FR-056).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Serialize;

/// One invocation that names a subcommand or flag the command tree does not have.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SkillFinding {
    /// File the invocation is in.
    pub file: PathBuf,
    /// One-based line of the invocation.
    pub line: usize,
    /// The invocation as written.
    pub invocation: String,
    /// What does not exist.
    pub reason: String,
}

/// The result of one `skills check` run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SkillsReport {
    /// Skill files scanned.
    pub files: usize,
    /// Invocations checked.
    pub invocations: usize,
    /// Invocations that do not match a command tree, in file and line order.
    pub findings: Vec<SkillFinding>,
}

/// The `--help` text of an agent-msg subcommand path.
pub trait HelpSource {
    /// The help of `agent-msg <path> --help`.
    ///
    /// # Errors
    ///
    /// agent-msg cannot run or exits non-zero.
    fn help(&mut self, path: &[String]) -> Result<String, String>;
}

/// Runs `agent-msg <path> --help` once per distinct path.
#[derive(Debug)]
pub struct AgentMsgHelp {
    cache: BTreeMap<Vec<String>, Result<String, String>>,
    run: fn(&[String]) -> Result<String, String>,
}

impl Default for AgentMsgHelp {
    fn default() -> Self {
        Self {
            cache: BTreeMap::new(),
            run: run_agent_msg,
        }
    }
}

impl HelpSource for AgentMsgHelp {
    fn help(&mut self, path: &[String]) -> Result<String, String> {
        let run = self.run;
        self.cache
            .entry(path.to_vec())
            .or_insert_with(|| run(path))
            .clone()
    }
}

fn run_agent_msg(path: &[String]) -> Result<String, String> {
    let output = std::process::Command::new("agent-msg")
        .args(path)
        .arg("--help")
        .output()
        .map_err(|error| format!("agent-msg cannot run: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "`agent-msg {} --help` failed: {}",
            path.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// An invocation found in a skill file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    /// One-based line.
    pub line: usize,
    /// `ix-board` or `agent-msg`.
    pub program: String,
    /// Words after the program name, up to the first shell operator.
    pub words: Vec<String>,
    /// The invocation as written.
    pub text: String,
}

const PROGRAMS: [&str; 2] = ["ix-board", "agent-msg"];

/// Whether `path` is a skill file: a `SKILL.md`, or a Markdown file in a `references`
/// directory.
fn is_skill_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    if name == Some("SKILL.md") {
        return true;
    }
    path.extension().is_some_and(|ext| ext == "md")
        && path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|dir| dir == "references")
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_dir() {
        let mut entries = std::fs::read_dir(path)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort();
        for entry in entries {
            collect(&entry, files)?;
        }
    } else if is_skill_file(path) {
        files.push(path.to_owned());
    }
    Ok(())
}

/// Splits code into words, honoring quotes; stops at a shell operator outside brackets.
/// `[`, `]` and `|` inside brackets mark optional or alternative parts and are dropped.
fn words(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    let mut chars = code.chars().peekable();
    let mut quoted = false;
    let push = |current: &mut String, quoted: &mut bool, out: &mut Vec<String>| {
        if !current.is_empty() || *quoted {
            out.push(if *quoted {
                format!("\"{current}\"")
            } else {
                std::mem::take(current)
            });
            current.clear();
        }
        *quoted = false;
    };
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else {
                current.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
                quoted = true;
            }
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            '|' if depth > 0 => push(&mut current, &mut quoted, &mut out),
            '<' if chars.peek().is_some_and(|n| n.is_alphanumeric()) => {
                current.push(c);
                for inner in chars.by_ref() {
                    current.push(inner);
                    if inner == '>' {
                        break;
                    }
                }
            }
            '|' | ';' | '>' | '<' if depth == 0 => {
                if current == "2" && c == '>' {
                    current.clear();
                }
                break;
            }
            '&' if depth == 0 => break,
            '#' if depth == 0 && current.is_empty() => break,
            '`' => break,
            c if c.is_whitespace() => push(&mut current, &mut quoted, &mut out),
            _ => current.push(c),
        }
    }
    push(&mut current, &mut quoted, &mut out);
    out
}

fn invocations_in(code: &str, line: usize, out: &mut Vec<Invocation>) {
    let mut rest = code;
    while let Some((at, program)) = PROGRAMS
        .iter()
        .filter_map(|program| {
            rest.match_indices(program)
                .find(|(at, _)| {
                    let before = rest[..*at].chars().next_back();
                    let after = rest[at + program.len()..].chars().next();
                    before.is_none_or(|c| c.is_whitespace() || "($`".contains(c))
                        && after.is_none_or(char::is_whitespace)
                })
                .map(|(at, _)| (at, *program))
        })
        .min()
    {
        let tail = &rest[at + program.len()..];
        let words = words(tail);
        let text = format!("{program} {}", words.join(" "))
            .trim_end()
            .to_owned();
        out.push(Invocation {
            line,
            program: program.to_owned(),
            words,
            text,
        });
        rest = tail;
    }
}

/// The invocations in inline code spans and fenced code blocks of Markdown text, with
/// their line numbers. Prose outside code is ignored.
#[implements("FR-056-AC-1")]
#[must_use]
pub fn extract(text: &str) -> Vec<Invocation> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            invocations_in(line, number, &mut out);
            continue;
        }
        let mut spans = line.split('`');
        spans.next();
        while let Some(code) = spans.next() {
            invocations_in(code, number, &mut out);
            spans.next();
        }
    }
    out
}

/// A positional placeholder: `<P>`, `ADDR`, `…`, `...`, quoted text, `$VAR`, or a value
/// with no letters (a number, a path or a ticket id).
fn placeholder(word: &str) -> bool {
    word.contains('<')
        || word.contains('…')
        || word.contains("...")
        || word.starts_with('"')
        || word.starts_with('$')
        || word.contains('/')
        || word.contains(':')
        || word.contains('=')
        || !word.chars().any(char::is_lowercase)
}

fn long_flag<'a>(
    command: &'a clap::Command,
    ancestors: &[&'a clap::Command],
    name: &str,
) -> Option<&'a clap::Arg> {
    std::iter::once(command)
        .chain(ancestors.iter().rev().copied())
        .flat_map(clap::Command::get_arguments)
        .find(|arg| {
            arg.get_long() == Some(name)
                || arg
                    .get_all_aliases()
                    .is_some_and(|aliases| aliases.contains(&name))
        })
}

fn short_flag<'a>(
    command: &'a clap::Command,
    ancestors: &[&'a clap::Command],
    name: char,
) -> Option<&'a clap::Arg> {
    std::iter::once(command)
        .chain(ancestors.iter().rev().copied())
        .flat_map(clap::Command::get_arguments)
        .find(|arg| arg.get_short() == Some(name))
}

fn takes_value(arg: &clap::Arg) -> bool {
    arg.get_num_args().is_some_and(|range| range.takes_values())
}

/// A placeholder in subcommand position at `at`: an alternation such as `<status|plan>` is
/// checked once per alternative, and the first finding of any alternative is reported; an
/// opaque placeholder such as `<name>` stands for an unknown subcommand, so nothing after it is
/// checked.
fn each_alternative(
    words: &[String],
    at: usize,
    mut check: impl FnMut(&[String]) -> Result<(), String>,
) -> Result<(), String> {
    for alternative in alternatives(&words[at]) {
        let mut substituted = words.to_vec();
        substituted[at] = alternative;
        check(&substituted)?;
    }
    Ok(())
}

/// The alternatives of `<a|b>` or `a|b` when every part is a plain subcommand word; none for an
/// opaque placeholder.
fn alternatives(word: &str) -> Vec<String> {
    let inner = word.trim_start_matches('<').trim_end_matches('>');
    if !inner.contains('|') {
        return Vec::new();
    }
    let parts: Vec<&str> = inner.split('|').collect();
    let plain = |part: &&str| {
        !part.is_empty()
            && part.chars().any(char::is_lowercase)
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    if parts.iter().all(plain) {
        parts.into_iter().map(str::to_owned).collect()
    } else {
        Vec::new()
    }
}

/// Checks the words of one ix-board invocation against the clap command tree.
#[implements("FR-056-AC-2")]
fn check_clap(root: &clap::Command, words: &[String]) -> Result<(), String> {
    let mut command = root;
    let mut ancestors: Vec<&clap::Command> = Vec::new();
    let mut path = vec![root.get_name().to_owned()];
    let mut index = 0;
    while index < words.len() {
        let word = &words[index];
        index += 1;
        if let Some(flag) = word.strip_prefix("--") {
            let (name, inline) = flag
                .split_once('=')
                .map_or((flag, false), |(n, _)| (n, true));
            if name.is_empty() || placeholder(name) {
                continue;
            }
            let Some(arg) = long_flag(command, &ancestors, name) else {
                return Err(format!("`{}` has no flag --{name}", path.join(" ")));
            };
            if takes_value(arg)
                && !inline
                && words.get(index).is_some_and(|next| !next.starts_with('-'))
            {
                index += 1;
            }
        } else if let Some(shorts) = word.strip_prefix('-').filter(|s| !s.is_empty()) {
            let Some(first) = shorts.chars().next().filter(char::is_ascii_alphabetic) else {
                continue;
            };
            let Some(arg) = short_flag(command, &ancestors, first) else {
                return Err(format!("`{}` has no flag -{first}", path.join(" ")));
            };
            if takes_value(arg)
                && shorts.len() == 1
                && words.get(index).is_some_and(|next| !next.starts_with('-'))
            {
                index += 1;
            }
        } else if command.has_subcommands() {
            if let Some(sub) = command.find_subcommand(word) {
                ancestors.push(command);
                command = sub;
                path.push(sub.get_name().to_owned());
            } else if placeholder(word) {
                return each_alternative(words, index - 1, |words| check_clap(root, words));
            } else {
                return Err(format!("`{}` has no subcommand {word}", path.join(" ")));
            }
        }
    }
    Ok(())
}

/// The subcommand names and flags a clap `--help` text lists.
fn parse_help(help: &str) -> (Vec<String>, Vec<String>) {
    let mut commands = Vec::new();
    let mut flags = Vec::new();
    let mut in_commands = false;
    for line in help.lines() {
        if line.trim_end().ends_with(':') && !line.starts_with(' ') {
            in_commands = line.trim_end() == "Commands:";
            continue;
        }
        if in_commands
            && line.starts_with("  ")
            && let Some(name) = line.split_whitespace().next()
        {
            commands.push(name.trim_end_matches(',').to_owned());
        }
        for piece in line.split(|c: char| c.is_whitespace() || c == ',' || c == '[' || c == ']') {
            if let Some(flag) = piece.strip_prefix("--") {
                let name: String = flag
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !name.is_empty() {
                    flags.push(name);
                }
            }
        }
    }
    (commands, flags)
}

/// Checks the words of one agent-msg invocation against its `--help` output.
#[implements("FR-056-AC-3")]
fn check_help(help: &mut dyn HelpSource, words: &[String]) -> Result<(), String> {
    let mut path: Vec<String> = Vec::new();
    let (mut commands, mut flags) = parse_help(&help.help(&path)?);
    for (at, word) in words.iter().enumerate() {
        if let Some(flag) = word.strip_prefix("--") {
            let name = flag.split_once('=').map_or(flag, |(name, _)| name);
            if name.is_empty() || placeholder(name) {
                continue;
            }
            if !flags.iter().any(|known| known == name) && name != "help" {
                let shown = std::iter::once("agent-msg".to_owned())
                    .chain(path.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(" ");
                return Err(format!("`{shown}` has no flag --{name}"));
            }
        } else if word.starts_with('-') {
            continue;
        } else if !commands.is_empty() {
            if commands.iter().any(|known| known == word) {
                path.push(word.clone());
                (commands, flags) = parse_help(&help.help(&path)?);
            } else if placeholder(word) {
                return each_alternative(words, at, |words| check_help(help, words));
            } else {
                let shown = std::iter::once("agent-msg".to_owned())
                    .chain(path.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(" ");
                return Err(format!("`{shown}` has no subcommand {word}"));
            }
        }
    }
    Ok(())
}

/// Checks the invocations of one file's text.
#[must_use]
pub fn check_text(
    file: &Path,
    text: &str,
    root: &clap::Command,
    help: &mut dyn HelpSource,
) -> (usize, Vec<SkillFinding>) {
    let invocations = extract(text);
    let findings = invocations
        .iter()
        .filter_map(|invocation| {
            let result = if invocation.program == "ix-board" {
                check_clap(root, &invocation.words)
            } else {
                check_help(help, &invocation.words)
            };
            result.err().map(|reason| SkillFinding {
                file: file.to_owned(),
                line: invocation.line,
                invocation: invocation.text.clone(),
                reason,
            })
        })
        .collect();
    (invocations.len(), findings)
}

/// Checks every skill file under `paths`.
#[implements("FR-056-AC-1", "FR-056-AC-2", "FR-056-AC-3")]
#[must_use]
pub fn check(paths: &[PathBuf], root: &clap::Command, help: &mut dyn HelpSource) -> SkillsReport {
    let mut root = root.clone();
    root.build();
    let mut report = SkillsReport::default();
    for path in paths {
        let mut files = Vec::new();
        if let Err(error) = collect(path, &mut files) {
            report.findings.push(SkillFinding {
                file: path.clone(),
                line: 0,
                invocation: String::new(),
                reason: format!("cannot read: {error}"),
            });
            continue;
        }
        for file in files {
            report.files += 1;
            match std::fs::read_to_string(&file) {
                Ok(text) => {
                    let (count, findings) = check_text(&file, &text, &root, help);
                    report.invocations += count;
                    report.findings.extend(findings);
                }
                Err(error) => report.findings.push(SkillFinding {
                    file: file.clone(),
                    line: 0,
                    invocation: String::new(),
                    reason: format!("cannot read: {error}"),
                }),
            }
        }
    }
    report
}

/// `file:line: reason` per finding, then a summary line.
#[must_use]
pub fn render(report: &SkillsReport) -> String {
    let mut lines: Vec<String> = report
        .findings
        .iter()
        .map(|finding| {
            format!(
                "{}:{}: {} ({})",
                finding.file.display(),
                finding.line,
                finding.reason,
                finding.invocation
            )
        })
        .collect();
    lines.push(format!(
        "{} skill files, {} invocations, {} findings",
        report.files,
        report.invocations,
        report.findings.len()
    ));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use clap::{Arg, ArgAction, Command};
    use ix_trace_rs::trace;

    use super::*;

    fn tree() -> Command {
        let mut root = Command::new("ix-board")
            .arg(
                Arg::new("json")
                    .long("json")
                    .global(true)
                    .action(ArgAction::SetTrue),
            )
            .subcommand(
                Command::new("scope")
                    .subcommand(
                        Command::new("show")
                            .arg(Arg::new("program").long("program"))
                            .arg(Arg::new("lane").long("lane")),
                    )
                    .subcommand(Command::new("set").arg(Arg::new("refs").num_args(1..))),
            )
            .subcommand(Command::new("next").arg(Arg::new("team").long("team")));
        root.build();
        root
    }

    struct FakeHelp(BTreeMap<Vec<String>, String>, usize);

    impl HelpSource for FakeHelp {
        fn help(&mut self, path: &[String]) -> Result<String, String> {
            self.1 += 1;
            self.0
                .get(path)
                .cloned()
                .ok_or_else(|| format!("no help for {path:?}"))
        }
    }

    fn agent_msg() -> FakeHelp {
        FakeHelp(
            BTreeMap::from([
                (
                    Vec::new(),
                    "Usage: agent-msg <COMMAND>\n\nCommands:\n  send    Send\n  whoami  Who\n\nOptions:\n      --url <URL>  Bus\n  -h, --help  Help\n".to_owned(),
                ),
                (
                    vec!["send".to_owned()],
                    "Usage: agent-msg send <TO> <TEXT>\n\nOptions:\n      --urgent  Urgent\n  -h, --help\n".to_owned(),
                ),
                (
                    vec!["whoami".to_owned()],
                    "Usage: agent-msg whoami\n\nOptions:\n      --json  JSON\n".to_owned(),
                ),
            ]),
            0,
        )
    }

    #[trace("FR-056-AC-1")]
    #[test]
    fn invocations_come_from_code_spans_and_fenced_blocks_with_their_lines() {
        let text = "Run ix-board next in prose.\nUse `ix-board next --team QSL` here.\n```bash\nix-board scope show --program qsl | jq .\n```\nand `agent-msg whoami --json`.\n";
        let found = extract(text);
        let shown: Vec<(usize, &str)> = found.iter().map(|i| (i.line, i.text.as_str())).collect();
        assert_eq!(
            shown,
            [
                (2, "ix-board next --team QSL"),
                (4, "ix-board scope show --program qsl"),
                (6, "agent-msg whoami --json"),
            ]
        );
        assert!(is_skill_file(Path::new("a/SKILL.md")));
        assert!(is_skill_file(Path::new("a/references/x.md")));
        assert!(!is_skill_file(Path::new("a/README.md")));
    }

    #[trace("FR-056-AC-2")]
    #[test]
    fn unknown_ix_board_subcommands_and_flags_are_findings_and_placeholders_pass() {
        let root = tree();
        let mut help = agent_msg();
        let text = "`ix-board scope show --program <P> --json`\n`ix-board scope set QSL-1 \"Parser work\"`\n`ix-board scope show [--program P | --lane ADDR]`\n`ix-board bogus status`\n`ix-board next --program qsl`\n`ix-board <command>`\n";
        let (count, findings) = check_text(Path::new("s/SKILL.md"), text, &root, &mut help);
        assert_eq!(count, 6);
        let shown: Vec<(usize, &str)> = findings
            .iter()
            .map(|f| (f.line, f.reason.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (4, "`ix-board` has no subcommand bogus"),
                (5, "`ix-board next` has no flag --program"),
            ]
        );
        let report = SkillsReport {
            files: 1,
            invocations: count,
            findings,
        };
        assert!(render(&report).starts_with("s/SKILL.md:4: `ix-board` has no subcommand bogus"));
    }

    #[trace("FR-056-AC-2")]
    #[test]
    fn flags_after_an_alternation_are_checked_per_alternative_and_skipped_after_an_opaque_placeholder()
     {
        let root = tree();
        let mut help = agent_msg();
        let text = "`ix-board scope <show|set> --program QSL`\n`ix-board scope <show|set> --nope`\n`ix-board scope <name> --nope`\n`ix-board <command> --nope`\n`ix-board scope <show|bogus> --json`\n`agent-msg <send|whoami> --urgent`\n`agent-msg <cmd> --bogus`\n";
        let (count, findings) = check_text(Path::new("SKILL.md"), text, &root, &mut help);
        assert_eq!(count, 7);
        let shown: Vec<(usize, &str)> = findings
            .iter()
            .map(|f| (f.line, f.reason.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (1, "`ix-board scope set` has no flag --program"),
                (2, "`ix-board scope show` has no flag --nope"),
                (5, "`ix-board scope` has no subcommand bogus"),
                (6, "`agent-msg whoami` has no flag --urgent"),
            ]
        );
    }

    #[trace("FR-056-AC-3")]
    #[test]
    fn agent_msg_paths_and_flags_come_from_cached_help() {
        let root = tree();
        let mut help = agent_msg();
        let text = "`agent-msg send --urgent ADDR \"hi\"`\n`agent-msg whoami --json`\n`agent-msg bogus set`\n`agent-msg whoami --verbose`\n";
        let (_, findings) = check_text(Path::new("SKILL.md"), text, &root, &mut help);
        let shown: Vec<(usize, &str)> = findings
            .iter()
            .map(|f| (f.line, f.reason.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (3, "`agent-msg` has no subcommand bogus"),
                (4, "`agent-msg whoami` has no flag --verbose"),
            ]
        );
        static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        fn counted(_: &[String]) -> Result<String, String> {
            RUNS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok("Commands:\n  who  Who\n".to_owned())
        }
        let mut cached = AgentMsgHelp {
            cache: BTreeMap::new(),
            run: counted,
        };
        for _ in 0..3 {
            assert!(check_help(&mut cached, &["whom".to_owned()]).is_err());
        }
        assert_eq!(RUNS.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
