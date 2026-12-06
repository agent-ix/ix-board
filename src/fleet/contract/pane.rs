// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Herdr pane text (`herdr agent read`): the error envelope and the status-region line grammar.
//!
//! Herdr returns plain text, or exactly one error object when it refuses the read. The text is
//! checked with a line grammar per harness. The adapter locates the bottom status region and
//! classifies every line in it as one declared [`LineKind`]; an unclassified line is a
//! `pane_grammar_violation`, never skipped. Pane facts are corroboration: a fact absent from the
//! region is absent, never a negative fact.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Rule, Violation};
use crate::agents::HarnessKind;

/// Indentation at or beyond which a line is a right-aligned notice.
const NOTICE_INDENT: usize = 20;
/// Minimum run of `─` for a Claude rule line.
const RULE_RUN: usize = 10;
/// Claude spinner glyphs that start a spinner line at column 0.
const SPINNERS: [char; 7] = ['✻', '✢', '✳', '✶', '✽', '·', '*'];

/// The error object Herdr returns instead of text, for example `agent_not_idle`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HerdrError {
    /// Herdr's error code.
    pub code: String,
    /// Herdr's message.
    pub message: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorEnvelope {
    error: HerdrError,
    #[serde(rename = "id")]
    _id: String,
}

/// One `herdr agent read` result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaneOutput<'a> {
    /// Plain pane text.
    Text(&'a str),
    /// Herdr refused the read.
    Error(HerdrError),
}

/// Splits Herdr read output: it is an error only when the whole output is exactly the error
/// object; any other output, including text that begins with `{`, is plain text.
#[implements("FR-053-AC-3", "FR-034-AC-24")]
pub fn output(text: &str) -> PaneOutput<'_> {
    match serde_json::from_str::<ErrorEnvelope>(text.trim()) {
        Ok(envelope) => PaneOutput::Error(envelope.error),
        Err(_) => PaneOutput::Text(text),
    }
}

/// Declared line kinds of the status region.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    /// An empty line.
    Blank,
    /// The composer or prompt-box line.
    Prompt,
    /// A continuation line of the prompt draft.
    PromptInput,
    /// Codex shortcuts or new-activity composer hint.
    ComposerHint,
    /// Codex model and directory line above the hint.
    ModelLine,
    /// A right-aligned notice.
    Notice,
    /// Codex `Warning: reconnecting …`.
    StreamWarning,
    /// Codex `■ ` error banner.
    CodexError,
    /// `Queued follow-up inputs`.
    QueuedHeader,
    /// A queued follow-up input.
    QueuedInput,
    /// `⇧← edit last queued message`.
    QueuedHint,
    /// `└ Tip:` under the status line.
    Tip,
    /// `└ ` command detail under the status line.
    TerminalDetail,
    /// Codex status line with any label other than the terminal wait.
    CodexWorking,
    /// Codex `Waiting for background terminal` status line.
    CodexWaitingTerminal,
    /// A Claude horizontal rule.
    Rule,
    /// The Claude mode footer.
    ClaudeFooter,
    /// A Claude background-list row.
    BackgroundList,
    /// A Claude spinner line.
    ClaudeSpinner,
    /// A dialog question.
    DialogQuestion,
    /// A numbered dialog option.
    DialogOption,
    /// A dialog key hint.
    DialogHint,
}

/// One classified status-region line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// Declared kind.
    pub kind: LineKind,
    /// Line text with trailing whitespace removed.
    pub text: String,
}

/// Kind of a Codex status line.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodexStatusKind {
    /// A turn is running (any label other than the terminal wait).
    Working,
    /// The turn waits on background terminals.
    WaitingTerminal,
}

/// The parsed Codex status line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodexStatus {
    /// Status kind.
    pub kind: CodexStatusKind,
    /// The label before the timer, for example `Working`.
    pub label: String,
    /// Elapsed seconds shown in the timer.
    pub elapsed_secs: u64,
    /// Background terminals running, when the line names them.
    pub background_terminals: Option<u32>,
}

/// The parsed Claude spinner line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaudeSpinner {
    /// Spinner text after the glyph.
    pub text: String,
    /// Whether the spinner shows a running turn or wait.
    pub active: bool,
    /// Work items the completion line says are still running.
    pub still_running: Option<u32>,
}

/// Facts read from a pane's status region.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaneFacts {
    /// Every classified line of the status region, top to bottom.
    pub region: Vec<Line>,
    /// The Codex status line, when present.
    pub codex_status: Option<CodexStatus>,
    /// The Claude spinner, when present.
    pub claude_spinner: Option<ClaudeSpinner>,
    /// Background tasks the Claude footer counts (`N background tasks`, `N shells`).
    pub background_tasks: Option<u32>,
    /// Claude background-list rows other than `main`.
    pub background_rows: usize,
    /// A visible dialog question.
    pub dialog: Option<String>,
}

/// Checks pane text for `harness` and returns its status-region facts.
///
/// # Errors
/// A `pane_grammar_violation` for an unclassified region line or malformed status line, and
/// `pane_anchor_missing` when no prompt, dialog or queued-input anchor exists.
#[implements("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
pub fn facts(text: &str, harness: HarnessKind) -> Result<PaneFacts, Violation> {
    let sidebar_columns = text
        .lines()
        .filter_map(|line| {
            let (left, _) = line.split_once('│')?;
            (left.len() >= NOTICE_INDENT && left.trim().is_empty()).then_some(left.chars().count())
        })
        .collect::<Vec<_>>();
    let lines = text
        .lines()
        .map(|line| strip_border(line.trim_end_matches('\r').trim_end(), &sidebar_columns))
        .collect::<Vec<_>>();
    match harness {
        HarnessKind::Codex => codex(&lines),
        HarnessKind::Claude => claude(&lines),
        HarnessKind::Other => Err(Violation::new(
            Rule::PaneAnchorMissing,
            "no pane grammar for this harness",
        )),
    }
}

/// Removes a padded right box border and its sidebar from a resized terminal snapshot.
#[implements("FR-053-AC-2")]
fn strip_border<'a>(line: &'a str, sidebar_columns: &[usize]) -> &'a str {
    if let Some((left, _)) = line.split_once('│')
        && sidebar_columns.contains(&left.chars().count())
        && left.chars().rev().take_while(|c| *c == ' ').count() >= NOTICE_INDENT
    {
        return left.trim_end();
    }
    match line.strip_suffix('│') {
        Some(rest) if rest.ends_with(' ') || rest.is_empty() => rest.trim_end(),
        _ => line,
    }
}

fn indent(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ').count()
}

fn is_notice(line: &str) -> bool {
    indent(line) >= NOTICE_INDENT && !line.trim().is_empty()
}

#[implements("FR-053-AC-2")]
fn is_collapsed_rows(line: &str) -> bool {
    line.trim()
        .strip_prefix("↓ ")
        .and_then(|rest| rest.strip_suffix(" more"))
        .filter(|count| !count.is_empty() && count.chars().all(|c| c.is_ascii_digit()))
        .and_then(|count| count.parse::<u32>().ok())
        .is_some_and(|count| count > 0)
}

fn violation(line: &str) -> Violation {
    Violation::new(Rule::PaneGrammarViolation, line)
}

fn push(region: &mut Vec<(usize, LineKind)>, index: usize, kind: LineKind) {
    region.push((index, kind));
}

fn finish(lines: &[&str], mut region: Vec<(usize, LineKind)>, mut facts: PaneFacts) -> PaneFacts {
    region.sort_by_key(|(index, _)| *index);
    region.dedup_by_key(|(index, _)| *index);
    facts.region = region
        .into_iter()
        .map(|(index, kind)| Line {
            kind,
            text: lines[index].to_owned(),
        })
        .collect();
    facts
}

/// Numbered dialog option: `1. Yes`, `› 1. Yes`, `❯ 1. Yes`.
fn is_option(line: &str) -> bool {
    let rest = line.trim_start();
    let rest = rest
        .strip_prefix('›')
        .or_else(|| rest.strip_prefix('❯'))
        .map_or(rest, str::trim_start);
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && rest[digits..].starts_with(". ")
}

#[implements("FR-053-AC-2")]
fn is_dialog_hint(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains("esc to cancel")
        || lower.contains("enter to confirm")
        || lower.trim() == "enter select · esc back"
}

/// Parses `14h 28m 14s`, `9h 07m`, `43s` into seconds; every token needs a unit.
fn duration(text: &str) -> Option<u64> {
    let mut total = 0u64;
    let mut tokens = 0;
    for token in text.split_whitespace() {
        let unit = token.chars().last()?;
        let number = token[..token.len() - unit.len_utf8()].parse::<u64>().ok()?;
        let scale = match unit {
            'd' => 86_400,
            'h' => 3_600,
            'm' => 60,
            's' => 1,
            _ => return None,
        };
        total = total.checked_add(number.checked_mul(scale)?)?;
        tokens += 1;
    }
    (tokens > 0).then_some(total)
}

/// Parses `• <label> (<elapsed> • esc to interrupt)[ · N background terminal(s) running · …]`.
#[implements("FR-053-AC-2", "FR-053-AC-3")]
fn codex_status(line: &str) -> Option<CodexStatus> {
    const ESC: &str = " • esc to interrupt)";
    let body = line.strip_prefix("• ")?;
    let esc = body.find(ESC)?;
    let open = body[..esc].rfind(" (")?;
    let label = &body[..open];
    if label.is_empty() {
        return None;
    }
    let elapsed_secs = duration(&body[open + 2..esc])?;
    let rest = &body[esc + ESC.len()..];
    let background_terminals = if rest.is_empty() {
        None
    } else {
        let rest = rest.strip_prefix(" · ")?;
        let (count, rest) = rest.split_once(' ')?;
        let count = count.parse::<u32>().ok()?;
        let tail = rest
            .strip_prefix("background terminals running")
            .or_else(|| rest.strip_prefix("background terminal running"))?;
        const HINT: &str = " · /ps to view · /stop to close";
        let clipped_hint = tail
            .strip_suffix('…')
            .is_some_and(|prefix| !prefix.is_empty() && HINT.starts_with(prefix));
        if tail != HINT && !clipped_hint {
            return None;
        }
        Some(count)
    };
    let kind = if label == "Waiting for background terminal" {
        CodexStatusKind::WaitingTerminal
    } else {
        CodexStatusKind::Working
    };
    Some(CodexStatus {
        kind,
        label: label.to_owned(),
        elapsed_secs,
        background_terminals,
    })
}

fn is_codex_prompt(line: &str) -> bool {
    (line == "›" || line.starts_with("› ")) && !is_option(line)
}

#[implements("FR-053-AC-2")]
fn is_composer_hint(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("? for shortcuts")
        || trimmed.starts_with("← for agents")
        || trimmed.starts_with("New activity · enter/esc latest · ? shortcuts")
        || trimmed.starts_with("New activity · esc latest")
        || trimmed.starts_with("enter/esc latest · ? shortcuts")
}

/// Queued-input blocks as `(header, hint)` index pairs.
fn queued_blocks(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut header = None;
    for (index, line) in lines.iter().enumerate() {
        if line.trim() == "Queued follow-up inputs" {
            header = Some(index);
        } else if line.trim() == "⇧← edit last queued message"
            && let Some(start) = header.take()
        {
            blocks.push((start, index));
        }
    }
    blocks
}

#[implements("FR-053-AC-2")]
fn codex(lines: &[&str]) -> Result<PaneFacts, Violation> {
    let mut facts = PaneFacts::default();
    let mut region = Vec::new();
    let queued = queued_blocks(lines);
    let in_queue = |index: usize| queued.iter().any(|(a, b)| (*a..=*b).contains(&index));
    let composer = (0..lines.len())
        .rev()
        .find(|index| is_codex_prompt(lines[*index]) && !in_queue(*index));
    let last_option = (0..lines.len())
        .rev()
        .find(|index| is_option(lines[*index]) && !in_queue(*index));
    let last_queue = queued.last().copied();

    // The bottom anchor and the first line above it that belongs to the upper region.
    let upper_end = match (composer, last_option) {
        (_, Some(option)) if composer.is_none_or(|prompt| option > prompt) => {
            dialog(lines, option, &mut region, &mut facts)?
        }
        (Some(prompt), _) => {
            push(&mut region, prompt, LineKind::Prompt);
            codex_lower(lines, prompt, &mut region)?;
            prompt
        }
        (None, None) => match last_queue {
            Some((_, hint)) => {
                for index in hint + 1..lines.len() {
                    tail_chrome(lines, index, &mut region)?;
                }
                hint + 1
            }
            None => {
                return Err(Violation::new(
                    Rule::PaneAnchorMissing,
                    lines.last().copied().unwrap_or(""),
                ));
            }
        },
        (None, Some(option)) => dialog(lines, option, &mut region, &mut facts)?,
    };
    codex_upper(lines, upper_end, &queued, &mut region, &mut facts)?;
    Ok(finish(lines, region, facts))
}

/// Blank or notice lines below every other region kind.
#[implements("FR-053-AC-2")]
fn tail_chrome(
    lines: &[&str],
    index: usize,
    region: &mut Vec<(usize, LineKind)>,
) -> Result<(), Violation> {
    let line = lines[index];
    if line.trim().is_empty() {
        push(region, index, LineKind::Blank);
    } else if is_notice(line) || is_collapsed_rows(line) {
        push(region, index, LineKind::Notice);
    } else {
        return Err(violation(line));
    }
    Ok(())
}

/// Lines below the Codex composer: draft continuation, model line, hint, blanks and notices.
#[implements("FR-053-AC-2")]
fn codex_lower(
    lines: &[&str],
    prompt: usize,
    region: &mut Vec<(usize, LineKind)>,
) -> Result<(), Violation> {
    let hint = (prompt + 1..lines.len()).rfind(|index| is_composer_hint(lines[*index]));
    let model = hint
        .and_then(|hint| {
            (prompt + 1..hint)
                .rev()
                .find(|index| !lines[*index].trim().is_empty())
                .filter(|index| lines[*index].contains(" · "))
        })
        .or_else(|| {
            (prompt + 1..lines.len())
                .rfind(|index| {
                    !lines[*index].is_empty()
                        && !is_notice(lines[*index])
                        && !is_collapsed_rows(lines[*index])
                })
                .filter(|index| {
                    lines[*index].starts_with("  GPT-") && lines[*index].contains(" · ")
                })
        });
    let mut draft = true;
    for (index, line) in lines.iter().enumerate().skip(prompt + 1) {
        if Some(index) == hint {
            push(region, index, LineKind::ComposerHint);
        } else if Some(index) == model {
            push(region, index, LineKind::ModelLine);
        } else if line.trim().is_empty() {
            draft = false;
            push(region, index, LineKind::Blank);
        } else if draft && line.starts_with("  ") && model.is_none_or(|model| index < model) {
            push(region, index, LineKind::PromptInput);
        } else if is_notice(line) || is_collapsed_rows(line) {
            push(region, index, LineKind::Notice);
        } else {
            return Err(violation(line));
        }
    }
    Ok(())
}

/// Lines above the Codex anchor. When a live status line is the nearest transcript-cell head,
/// every line between it and the anchor must classify; otherwise only the run of chrome lines
/// directly above the anchor belongs to the region.
fn codex_upper(
    lines: &[&str],
    end: usize,
    queued: &[(usize, usize)],
    region: &mut Vec<(usize, LineKind)>,
    facts: &mut PaneFacts,
) -> Result<(), Violation> {
    let head = (0..end).rev().find(|index| lines[*index].starts_with("• "));
    let status = head.filter(|index| lines[*index].contains("esc to interrupt"));
    if let Some(head) = status {
        let line = lines[head];
        let parsed = codex_status(line).ok_or_else(|| violation(line))?;
        push(
            region,
            head,
            match parsed.kind {
                CodexStatusKind::Working => LineKind::CodexWorking,
                CodexStatusKind::WaitingTerminal => LineKind::CodexWaitingTerminal,
            },
        );
        facts.codex_status = Some(parsed);
        let mut details = true;
        let mut index = head + 1;
        while index < end {
            let line = lines[index];
            let trimmed = line.trim_start();
            if let Some(&(start, hint)) = queued.iter().find(|(start, _)| *start == index) {
                queued_block(lines, start, hint, region);
                index = hint + 1;
                details = false;
                continue;
            }
            if details && trimmed.starts_with("└ Tip:") {
                push(region, index, LineKind::Tip);
            } else if details && (trimmed.starts_with("└ ") || trimmed == "└") {
                push(region, index, LineKind::TerminalDetail);
            } else {
                details = false;
                upper_chrome(lines, index, region)?;
            }
            index += 1;
        }
        return Ok(());
    }
    // No live status: the chrome run directly above the anchor.
    let mut index = end;
    while index > 0 {
        index -= 1;
        if let Some(&(start, hint)) = queued.iter().find(|(_, hint)| *hint == index) {
            queued_block(lines, start, hint, region);
            index = start;
            continue;
        }
        if upper_chrome(lines, index, region).is_err() {
            break;
        }
    }
    Ok(())
}

fn queued_block(lines: &[&str], start: usize, hint: usize, region: &mut Vec<(usize, LineKind)>) {
    push(region, start, LineKind::QueuedHeader);
    for (index, line) in lines.iter().enumerate().take(hint).skip(start + 1) {
        push(
            region,
            index,
            if line.trim().is_empty() {
                LineKind::Blank
            } else {
                LineKind::QueuedInput
            },
        );
    }
    push(region, hint, LineKind::QueuedHint);
}

#[implements("FR-053-AC-2")]
fn upper_chrome(
    lines: &[&str],
    index: usize,
    region: &mut Vec<(usize, LineKind)>,
) -> Result<(), Violation> {
    let line = lines[index];
    let kind = if line.trim().is_empty() {
        LineKind::Blank
    } else if is_notice(line) || is_collapsed_rows(line) {
        LineKind::Notice
    } else if line.starts_with("Warning: reconnecting") {
        LineKind::StreamWarning
    } else if line.starts_with("■ ") {
        LineKind::CodexError
    } else {
        return Err(violation(line));
    };
    push(region, index, kind);
    Ok(())
}

/// A dialog anchored at its last option: options, question above, hints below.
/// Returns the index of the question, the first line of the dialog.
fn dialog(
    lines: &[&str],
    last_option: usize,
    region: &mut Vec<(usize, LineKind)>,
    facts: &mut PaneFacts,
) -> Result<usize, Violation> {
    for index in last_option + 1..lines.len() {
        let line = lines[index];
        if is_dialog_hint(line) {
            push(region, index, LineKind::DialogHint);
        } else if is_option(line) {
            push(region, index, LineKind::DialogOption);
        } else {
            tail_chrome(lines, index, region)?;
        }
    }
    let mut index = last_option + 1;
    while index > 0 {
        index -= 1;
        let line = lines[index];
        if is_option(line) {
            push(region, index, LineKind::DialogOption);
        } else if line.trim().is_empty() {
            push(region, index, LineKind::Blank);
        } else if line.trim_end().ends_with('?') {
            push(region, index, LineKind::DialogQuestion);
            facts.dialog = Some(line.trim().to_owned());
            return Ok(index);
        } else if indent(line) > 2 {
            // Option descriptions are indented under their option.
            push(region, index, LineKind::DialogOption);
        } else {
            return Err(violation(line));
        }
    }
    Err(Violation::new(Rule::PaneAnchorMissing, lines[last_option]))
}

fn is_rule(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('─')
        && trimmed.ends_with('─')
        && trimmed.chars().take_while(|c| *c == '─').count() >= RULE_RUN
}

#[implements("FR-053-AC-2")]
fn claude(lines: &[&str]) -> Result<PaneFacts, Violation> {
    if lines.iter().rev().find(|line| !line.is_empty()).copied()
        == Some("Choose [1/2] (default: 1):")
    {
        return remote_control_setup(lines);
    }
    let mut facts = PaneFacts::default();
    let mut region = Vec::new();
    let last_option = (0..lines.len())
        .rev()
        .find(|index| is_option(lines[*index]));
    let lower = (0..lines.len()).rev().find(|index| is_rule(lines[*index]));
    let upper = lower.and_then(|lower| (0..lower).rev().find(|index| is_rule(lines[*index])));
    let boxed = upper.zip(lower).filter(|(upper, _)| {
        lines
            .get(upper + 1)
            .is_some_and(|line| line.starts_with('❯'))
    });
    let upper_end = match (boxed, last_option) {
        (Some((upper, lower)), option) if option.is_none_or(|option| option < upper) => {
            push(&mut region, upper, LineKind::Rule);
            push(&mut region, upper + 1, LineKind::Prompt);
            for index in upper + 2..lower {
                push(&mut region, index, LineKind::PromptInput);
            }
            push(&mut region, lower, LineKind::Rule);
            claude_lower(lines, lower, &mut region, &mut facts)?;
            upper
        }
        (_, Some(option)) => dialog(lines, option, &mut region, &mut facts)?,
        (None, None) => {
            return Err(Violation::new(
                Rule::PaneAnchorMissing,
                lines.last().copied().unwrap_or(""),
            ));
        }
        (Some((upper, lower)), None) => {
            push(&mut region, upper, LineKind::Rule);
            push(&mut region, upper + 1, LineKind::Prompt);
            for index in upper + 2..lower {
                push(&mut region, index, LineKind::PromptInput);
            }
            push(&mut region, lower, LineKind::Rule);
            claude_lower(lines, lower, &mut region, &mut facts)?;
            upper
        }
    };
    // Above the prompt box: blanks, notices and at most one spinner line.
    let mut index = upper_end;
    while index > 0 {
        index -= 1;
        let line = lines[index];
        if line.trim().is_empty() {
            push(&mut region, index, LineKind::Blank);
        } else if is_notice(line) || is_collapsed_rows(line) {
            push(&mut region, index, LineKind::Notice);
        } else if facts.claude_spinner.is_none()
            && line
                .chars()
                .next()
                .is_some_and(|glyph| SPINNERS.contains(&glyph))
            && line.chars().nth(1) == Some(' ')
        {
            let spinner = claude_spinner(line).ok_or_else(|| violation(line))?;
            push(&mut region, index, LineKind::ClaudeSpinner);
            facts.claude_spinner = Some(spinner);
        } else {
            break;
        }
    }
    Ok(finish(lines, region, facts))
}

#[implements("FR-053-AC-2")]
fn claude_lower(
    lines: &[&str],
    lower: usize,
    region: &mut Vec<(usize, LineKind)>,
    facts: &mut PaneFacts,
) -> Result<(), Violation> {
    for (index, line) in lines.iter().enumerate().skip(lower + 1) {
        let trimmed = line.trim_start();
        if line.trim().is_empty() {
            push(region, index, LineKind::Blank);
        } else if trimmed.starts_with("⏵⏵ ")
            || trimmed.starts_with("⏸ ")
            || trimmed.starts_with("? for shortcuts")
        {
            push(region, index, LineKind::ClaudeFooter);
            facts.background_tasks = footer_tasks(trimmed).or(facts.background_tasks);
        } else if line.starts_with("  ")
            && ["● ", "⏺ ", "◯ ", "◉ "]
                .iter()
                .any(|bullet| trimmed.starts_with(bullet))
        {
            push(region, index, LineKind::BackgroundList);
            if !matches!(trimmed, "● main" | "⏺ main") {
                facts.background_rows += 1;
            }
        } else if is_notice(line) || is_collapsed_rows(line) {
            push(region, index, LineKind::Notice);
        } else {
            return Err(violation(line));
        }
    }
    Ok(())
}

#[implements("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
fn remote_control_setup(lines: &[&str]) -> Result<PaneFacts, Violation> {
    const QUESTION: &str = "Choose [1/2] (default: 1):";
    let start = lines
        .iter()
        .rposition(|line| *line == "Spawn mode for this project:")
        .ok_or_else(|| Violation::new(Rule::PaneAnchorMissing, QUESTION))?;
    let mut region = Vec::new();
    let mut options = 0;
    for (index, line) in lines.iter().enumerate().skip(start) {
        let kind = match *line {
            "Spawn mode for this project:" | QUESTION => LineKind::DialogQuestion,
            "" => LineKind::Blank,
            "  [1] same-dir — sessions share the current directory (default)" if options == 0 => {
                options = 1;
                LineKind::DialogOption
            }
            "  [2] worktree — each session gets an isolated git worktree" if options == 1 => {
                options = 2;
                LineKind::DialogOption
            }
            "You can change this later, or set it with --spawn=same-dir or --spawn=worktree." => {
                LineKind::DialogHint
            }
            _ => return Err(violation(line)),
        };
        push(&mut region, index, kind);
    }
    if options != 2 {
        return Err(Violation::new(Rule::PaneAnchorMissing, QUESTION));
    }
    Ok(finish(
        lines,
        region,
        PaneFacts {
            dialog: Some(QUESTION.to_owned()),
            ..PaneFacts::default()
        },
    ))
}

/// `N background tasks` or `N shells` in the footer.
fn footer_tasks(footer: &str) -> Option<u32> {
    footer.split(" · ").find_map(|part| {
        let (count, noun) = part.trim().split_once(' ')?;
        matches!(
            noun,
            "background task" | "background tasks" | "shell" | "shells"
        )
        .then(|| count.parse().ok())
        .flatten()
    })
}

/// Parses a spinner line after its glyph.
#[implements("FR-053-AC-2")]
fn claude_spinner(line: &str) -> Option<ClaudeSpinner> {
    let text = line.split_once(' ')?.1.trim();
    let active = |still_running| {
        Some(ClaudeSpinner {
            text: text.to_owned(),
            active: true,
            still_running,
        })
    };
    let active_verb = !text.contains('│') && text.split(" (").next()?.ends_with('…');
    if text.contains("esc to interrupt") || active_verb {
        return active(None);
    }
    if let Some(rest) = text.strip_prefix("Waiting for ")
        && rest.ends_with(" to finish")
    {
        return active(None);
    }
    let mut parts = text.split(" · ");
    let (verb, elapsed) = parts.next()?.split_once(" for ")?;
    if verb.is_empty() || !verb.chars().all(char::is_alphabetic) || duration(elapsed).is_none() {
        return None;
    }
    let mut still_running = None;
    for part in parts {
        if let Some(time) = part.strip_prefix("done ") {
            if time.is_empty() {
                return None;
            }
        } else {
            let items = part.strip_suffix(" still running")?;
            let mut count = 0u32;
            for item in items.split(", ") {
                let (number, _) = item.split_once(' ')?;
                count = count.checked_add(number.parse().ok()?)?;
            }
            still_running = Some(count);
        }
    }
    Some(ClaudeSpinner {
        text: text.to_owned(),
        active: false,
        still_running,
    })
}
