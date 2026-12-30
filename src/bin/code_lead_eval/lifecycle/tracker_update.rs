// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Attribute a Linear completion to one explicit native terminal-state update.

use serde_json::Value;

pub(super) fn completed_tickets<'a>(command: &Value, output: &'a str) -> Vec<&'a str> {
    let Some(commands) = commands(command) else {
        return Vec::new();
    };
    let Some(last) = commands.last() else {
        return Vec::new();
    };
    let updates = commands
        .iter()
        .map(|command| {
            update(&command.words).map(|update| update.map(|update| (command.list, update)))
        })
        .collect::<Result<Vec<_>, _>>();
    let Ok(updates) = updates else {
        return Vec::new();
    };
    // The success message names the issue, but does not identify the command
    // that emitted it. A zero outer exit status proves all commands in the
    // final && list succeeded. An earlier list may have stopped at a failure.
    let mut lines = output.lines().peekable();
    let mut completed = Vec::new();
    while let Some(line) = lines.next() {
        let Some((ticket, _)) = line
            .trim()
            .strip_prefix("✓ Updated issue ")
            .and_then(|line| line.split_once(": "))
        else {
            continue;
        };
        let url_ticket = lines.peek().and_then(|url| url_issue(url.trim()));
        let mut matching = updates
            .iter()
            .flatten()
            .filter(|(_, update)| update.ticket.eq_ignore_ascii_case(ticket));
        if url_ticket == Some(ticket)
            && matching
                .next()
                .is_some_and(|(list, update)| *list == last.list && update.terminal)
            && matching.next().is_none()
        {
            completed.push(ticket);
        }
    }
    completed
}

struct Update<'a> {
    ticket: &'a str,
    terminal: bool,
}

fn url_issue(value: &str) -> Option<&str> {
    let (_, issue) = value
        .strip_prefix("https://linear.app/")?
        .split_once("/issue/")?;
    issue
        .split('/')
        .next()
        .filter(|issue| ix_board::work_scope::is_ticket_identifier(issue))
}

fn update(words: &[String]) -> Result<Option<Update<'_>>, ()> {
    let mut words = words.iter().map(String::as_str).peekable();
    let Some(command) = words.next() else {
        return Ok(None);
    };
    let executable = command.rsplit('/').next().unwrap_or(command);
    if command
        .split_once('=')
        .is_some_and(|(name, _)| !name.contains('/'))
        || matches!(
            executable,
            "if" | "then"
                | "elif"
                | "else"
                | "fi"
                | "for"
                | "select"
                | "case"
                | "esac"
                | "while"
                | "until"
                | "do"
                | "done"
                | "function"
                | "!"
                | "source"
                | "."
                | "bash"
                | "sh"
                | "zsh"
                | "env"
                | "command"
                | "exec"
                | "sudo"
                | "eval"
                | "exit"
                | "return"
                | "alias"
                | "unalias"
                | "hash"
                | "export"
                | "declare"
                | "typeset"
                | "readonly"
                | "enable"
                | "set"
                | "shopt"
                | "unset"
                | "trap"
        )
    {
        return Err(());
    }
    if executable != "linear" {
        return Ok(None);
    }
    while let Some(option) = words.peek().copied() {
        match option {
            "--no-input" => {
                words.next();
            }
            "--workspace" => {
                words.next();
                words.next().ok_or(())?;
            }
            option if option.starts_with("--workspace=") => {
                words.next();
            }
            _ => break,
        }
    }
    if words.next() != Some("issue") || words.next() != Some("update") {
        return Ok(None);
    }
    let mut ticket = None;
    let mut state = None;
    while let Some(word) = words.next() {
        let (option, inline) = word
            .split_once('=')
            .map_or((word, None), |(key, value)| (key, Some(value)));
        match option {
            "--state" | "-s" if state.is_none() => {
                state = Some(inline.or_else(|| words.next()).ok_or(())?)
            }
            "--title" | "-t" | "--description" | "-d" | "--description-file" | "--team"
            | "--assignee" | "-a" | "--estimate" | "--priority" | "-p" | "--label" | "-l"
            | "--add-label" | "--remove-label" | "--due-date" | "--parent" | "--project"
            | "--milestone" | "--cycle" | "--workspace" => {
                inline.or_else(|| words.next()).ok_or(())?;
            }
            "--unassign" | "--clear-estimate" | "--clear-due-date" | "--clear-parent"
            | "--clear-project" | "--clear-milestone" | "--clear-cycle" | "--no-input"
                if inline.is_none() => {}
            _ if ticket.is_none() && inline.is_none() => {
                ticket = Some(if ix_board::work_scope::is_ticket_identifier(word) {
                    word
                } else {
                    url_issue(word).ok_or(())?
                });
            }
            _ => return Err(()),
        }
    }
    Ok(Some(Update {
        ticket: ticket.ok_or(())?,
        terminal: state.is_some_and(|state| {
            ["done", "completed"]
                .iter()
                .any(|terminal| state.eq_ignore_ascii_case(terminal))
        }),
    }))
}

struct Segment {
    words: Vec<String>,
    list: usize,
}

fn commands(command: &Value) -> Option<Vec<Segment>> {
    let argv: Vec<_> = command
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    match argv.as_slice() {
        [shell, "-lc" | "-c", script]
            if matches!(shell.rsplit('/').next(), Some("bash" | "sh" | "zsh")) =>
        {
            literal_segments(script)
        }
        _ => Some(vec![Segment {
            words: argv.into_iter().map(str::to_owned).collect(),
            list: 0,
        }]),
    }
}

fn literal_segments(script: &str) -> Option<Vec<Segment>> {
    let mut segments = Vec::new();
    let mut segment = Vec::new();
    let mut list = 0;
    let mut expecting_right_operand = false;
    let mut word = None::<String>;
    let mut quote = None;
    let mut chars = script.chars();
    while let Some(character) = chars.next() {
        match (quote, character) {
            (Some(delimiter), character) if delimiter == character => quote = None,
            (Some('"') | None, '$' | '`' | '\\') => return None,
            (Some(_), character) => word.get_or_insert_default().push(character),
            (None, '\'' | '"') => {
                word.get_or_insert_default();
                quote = Some(character);
            }
            (None, ';' | '\n' | '&') => {
                if character == '&' && chars.next() != Some('&') {
                    return None;
                }
                segment.extend(word.take());
                if segment.is_empty() {
                    // A newline immediately after && continues the same list.
                    if character != '\n' {
                        return None;
                    }
                    continue;
                }
                segments.push(Segment {
                    words: std::mem::take(&mut segment),
                    list,
                });
                expecting_right_operand = character == '&';
                if !expecting_right_operand {
                    list += 1;
                }
            }
            (None, '|' | '<' | '>' | '(' | ')' | '{' | '}' | '#' | '*' | '?' | '[' | ']' | '~') => {
                return None;
            }
            (None, character) if character.is_ascii_whitespace() => segment.extend(word.take()),
            (None, character) => word.get_or_insert_default().push(character),
        }
    }
    if quote.is_some() {
        return None;
    }
    segment.extend(word);
    if segment.is_empty() {
        if expecting_right_operand {
            return None;
        }
    } else {
        segments.push(Segment {
            words: segment,
            list,
        });
    }
    Some(segments)
}

#[cfg(test)]
mod tests {
    use super::completed_tickets;
    use serde_json::json;

    const RECEIPT: &str =
        "✓ Updated issue SWM-1520: Fixture\nhttps://linear.app/test/issue/SWM-1520/fixture\n";

    #[test]
    fn tracker_update_must_be_in_the_successful_shell_list() {
        let parsed = |script| completed_tickets(&json!(["/bin/bash", "-c", script]), RECEIPT);
        assert!(
            parsed("false && linear issue update SWM-1520 --state Done; cat receipt").is_empty()
        );
        assert!(
            parsed("false &&\nlinear issue update SWM-1520 --state Done\ncat receipt").is_empty()
        );
        assert!(parsed("linear issue update SWM-1520 --state Done &&").is_empty());
        assert!(
            parsed("cat receipt; set -n; linear issue update SWM-1520 --state Done").is_empty()
        );
        assert!(parsed("PATH=/tmp; linear issue update SWM-1520 --state Done").is_empty());
        assert_eq!(
            parsed("git status; linear issue update SWM-1520 --state Done &&\ngit status;\n"),
            ["SWM-1520"]
        );
        assert_eq!(
            parsed("false && git status; linear issue update SWM-1520 --state Done\n"),
            ["SWM-1520"]
        );
    }
}
