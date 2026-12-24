// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Splits a shell command line into its simple commands, far enough to find one that runs a given
//! program: lists, pipes, groups, substitutions, quotes, comments, redirections and
//! here-documents. Nothing is expanded; a word that the shell would expand is marked.

use ix_trace_rs::implements;

/// Deepest nesting of substitutions and groups read.
const MAX_DEPTH: usize = 32;
/// Programs that run a command given to them as text.
const SHELLS: [&str; 6] = ["sh", "bash", "dash", "zsh", "eval", "ssh"];

/// One word of a simple command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Word {
    /// Its text with the quotes removed.
    pub text: String,
    /// Whether the shell would replace a part of it, so the text is not its value.
    pub expanded: bool,
}

impl Word {
    /// The word as a program name, without its directory.
    pub(super) fn program(&self) -> &str {
        self.text.rsplit('/').next().unwrap_or_default()
    }

    /// Whether it is a program that runs text as a command line.
    pub(super) fn is_shell(&self) -> bool {
        SHELLS.contains(&self.program())
    }
}

/// A here-document whose body follows the current line.
struct HereDocument {
    delimiter: String,
    strip_tabs: bool,
    /// A shell reads it, so its body is commands.
    runs: bool,
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    depth: usize,
    documents: Vec<HereDocument>,
    commands: Vec<Vec<Word>>,
}

/// The simple commands of `line`, those inside a substitution before the one that holds it.
///
/// # Errors
///
/// What is unterminated or nested too deep.
#[implements("FR-072-AC-2")]
pub(super) fn commands(line: &str) -> Result<Vec<Vec<Word>>, String> {
    parse(line, 0)
}

fn parse(line: &str, depth: usize) -> Result<Vec<Vec<Word>>, String> {
    let mut parser = Parser {
        chars: line.chars().collect(),
        at: 0,
        depth,
        documents: Vec::new(),
        commands: Vec::new(),
    };
    parser.list(None)?;
    Ok(parser.commands)
}

/// The simple command being read.
#[derive(Default)]
struct Current {
    words: Vec<Word>,
    word: Option<Word>,
    /// The next word is the target of a redirection.
    redirected: bool,
}

impl Current {
    fn open(&mut self) -> &mut Word {
        self.word.get_or_insert_with(Word::default)
    }

    fn end_word(&mut self) {
        if let Some(word) = self.word.take()
            && !std::mem::take(&mut self.redirected)
        {
            self.words.push(word);
        }
    }
}

impl Parser {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek(0)?;
        self.at += 1;
        Some(c)
    }

    fn end_command(&mut self, current: &mut Current) {
        current.end_word();
        current.redirected = false;
        let words = std::mem::take(&mut current.words);
        if !words.is_empty() {
            self.commands.push(words);
        }
    }

    /// Reads commands up to `close`, or to the end of the text without one.
    fn list(&mut self, close: Option<char>) -> Result<(), String> {
        if self.depth >= MAX_DEPTH {
            return Err("the command is nested too deep".to_owned());
        }
        self.depth += 1;
        let mut current = Current::default();
        loop {
            let Some(c) = self.next() else {
                if let Some(close) = close {
                    return Err(format!("a {close} is missing"));
                }
                break;
            };
            if Some(c) == close {
                break;
            }
            match c {
                '\\' => match self.next() {
                    Some('\n') => {}
                    escaped => current.open().text.push(escaped.unwrap_or('\\')),
                },
                '\'' => self.single_quoted(current.open())?,
                '"' => self.double_quoted(current.open())?,
                '`' => self.backquoted(current.open())?,
                '$' => self.dollar(current.open())?,
                '#' if current.word.is_none() => {
                    while self.peek(0).is_some_and(|c| c != '\n') {
                        self.at += 1;
                    }
                }
                '<' | '>' => self.redirection(c, &mut current)?,
                '&' if self.peek(0) == Some('>') => {
                    self.at += 1;
                    self.redirection('>', &mut current)?;
                }
                '(' => {
                    self.end_command(&mut current);
                    self.list(Some(')'))?;
                }
                ';' | '&' | '|' | ')' => self.end_command(&mut current),
                '\n' => {
                    self.end_command(&mut current);
                    self.here_documents()?;
                }
                c if c.is_whitespace() => current.end_word(),
                c => current.open().text.push(c),
            }
        }
        self.end_command(&mut current);
        self.depth -= 1;
        Ok(())
    }

    fn single_quoted(&mut self, word: &mut Word) -> Result<(), String> {
        loop {
            match self.next().ok_or("a ' is missing")? {
                '\'' => return Ok(()),
                c => word.text.push(c),
            }
        }
    }

    fn double_quoted(&mut self, word: &mut Word) -> Result<(), String> {
        loop {
            match self.next().ok_or("a \" is missing")? {
                '"' => return Ok(()),
                '\\' => match self.next().ok_or("a \" is missing")? {
                    '\n' => {}
                    c @ ('$' | '`' | '"' | '\\') => word.text.push(c),
                    c => word.text.extend(['\\', c]),
                },
                '$' if self.peek(0).is_none_or(|c| c == '\'' || c == '"') => word.text.push('$'),
                '$' => self.dollar(word)?,
                '`' => self.backquoted(word)?,
                c => word.text.push(c),
            }
        }
    }

    /// What follows a `$`: a substitution is read for its commands, anything else is only marked.
    fn dollar(&mut self, word: &mut Word) -> Result<(), String> {
        word.expanded = true;
        match self.peek(0) {
            Some('(') => {
                self.at += 1;
                self.list(Some(')'))
            }
            Some('\'') => {
                self.at += 1;
                loop {
                    match self.next().ok_or("a ' is missing")? {
                        '\'' => return Ok(()),
                        '\\' => self.at += 1,
                        c => word.text.push(c),
                    }
                }
            }
            Some('{') => {
                let mut open = 0_usize;
                loop {
                    let c = self.next().ok_or("a } is missing")?;
                    word.text.push(c);
                    match c {
                        '{' => open += 1,
                        '}' if open == 1 => return Ok(()),
                        '}' => open -= 1,
                        _ => {}
                    }
                }
            }
            _ => {
                word.text.push('$');
                Ok(())
            }
        }
    }

    fn backquoted(&mut self, word: &mut Word) -> Result<(), String> {
        word.expanded = true;
        let mut inner = String::new();
        loop {
            match self.next().ok_or("a ` is missing")? {
                '`' => break,
                '\\' if matches!(self.peek(0), Some('`' | '\\' | '$')) => {
                    inner.extend(self.next());
                }
                c => inner.push(c),
            }
        }
        self.commands.extend(parse(&inner, self.depth)?);
        Ok(())
    }

    /// A redirection from its first character on; the word it names is not one of the command's.
    fn redirection(&mut self, first: char, current: &mut Current) -> Result<(), String> {
        // Digits right before it are the descriptor.
        if current.word.as_ref().is_some_and(|word| {
            !word.expanded && word.text.chars().all(|digit| digit.is_ascii_digit())
        }) {
            current.word = None;
        }
        current.end_word();
        if self.peek(0) == Some('(') {
            self.at += 1;
            current.open().expanded = true;
            return self.list(Some(')'));
        }
        if first == '<' && self.peek(0) == Some('<') {
            self.at += 1;
            if self.peek(0) != Some('<') {
                let runs = current.words.iter().any(Word::is_shell);
                return self.here_document(runs);
            }
            self.at += 1;
        } else if matches!(self.peek(0), Some('>' | '&' | '|')) {
            self.at += 1;
        }
        current.redirected = true;
        Ok(())
    }

    fn here_document(&mut self, runs: bool) -> Result<(), String> {
        let strip_tabs = self.peek(0) == Some('-');
        if strip_tabs {
            self.at += 1;
        }
        while matches!(self.peek(0), Some(' ' | '\t')) {
            self.at += 1;
        }
        let mut word = Word::default();
        while let Some(c) = self.peek(0) {
            if c.is_whitespace() || matches!(c, ';' | '&' | '|' | '<' | '>' | '(' | ')') {
                break;
            }
            self.at += 1;
            match c {
                '\\' => word.text.extend(self.next()),
                '\'' => self.single_quoted(&mut word)?,
                '"' => self.double_quoted(&mut word)?,
                c => word.text.push(c),
            }
        }
        self.documents.push(HereDocument {
            delimiter: word.text,
            strip_tabs,
            runs,
        });
        Ok(())
    }

    /// Skips the bodies of the here-documents the finished line opened, or reads them when a
    /// shell gets them.
    fn here_documents(&mut self) -> Result<(), String> {
        for document in std::mem::take(&mut self.documents) {
            let mut body = String::new();
            loop {
                if self.at >= self.chars.len() {
                    return Err(format!(
                        "the here-document {} has no end",
                        document.delimiter
                    ));
                }
                let mut line = String::new();
                while let Some(c) = self.next() {
                    if c == '\n' {
                        break;
                    }
                    line.push(c);
                }
                let text = if document.strip_tabs {
                    line.trim_start_matches('\t')
                } else {
                    &line
                };
                if text == document.delimiter {
                    break;
                }
                body.push_str(text);
                body.push('\n');
            }
            if document.runs {
                self.commands.extend(parse(&body, self.depth)?);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn read(line: &str) -> Vec<String> {
        commands(line)
            .unwrap()
            .iter()
            .map(|words| {
                words
                    .iter()
                    .map(|word| format!("{}{}", word.text, if word.expanded { "*" } else { "" }))
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .collect()
    }

    #[test]
    #[trace("FR-072-AC-2")]
    fn a_line_is_split_into_the_commands_a_shell_runs() {
        for (line, expected) in [
            (
                "a b;c&&d||e|f&g\nh",
                vec!["a|b", "c", "d", "e", "f", "g", "h"],
            ),
            (r#"a 'b c' "d e" f\ g ''"#, vec!["a|b c|d e|f g|"]),
            ("a \\\n b # c; d\ne", vec!["a|b", "e"]),
            ("a#b '#' c", vec!["a#b|#|c"]),
            ("(a; b) ; { c; }", vec!["a", "b", "{|c", "}"]),
            (
                "x=$(a b) c \"$(d \"e f\")\" `g h`",
                vec!["a|b", "d|e f", "g|h", "x=*|c|*|*"],
            ),
            ("a $B \"$C\" '$D' \"\\$E\"", vec!["a|$B*|$C*|$D|$E"]),
            ("a >b 2>&1 <c d &>e >>f g 2>/dev/null", vec!["a|d|g"]),
            ("a <<<b c", vec!["a|c"]),
            ("a <(b c) d", vec!["b|c", "a|*|d"]),
            ("a <<'E' b\nc; d 'x\nE\nf", vec!["a|b", "f"]),
            ("a <<-E\n\tc\n\tE\nf", vec!["a", "f"]),
            ("bash -s <<E\nb c\nE", vec!["bash|-s", "b|c"]),
            (
                "a -m \"$(cat <<'E'\nit's \"x\" ) y\nE\n)\"; b",
                vec!["cat", "a|-m|*", "b"],
            ),
            ("a $'it\\'s' b", vec!["a|its*|b"]),
            ("a ${b#(${c}} d", vec!["a|{b#(${c}}*|d"]),
        ] {
            assert_eq!(read(line), expected, "{line}");
        }
    }

    #[test]
    #[trace("FR-072-AC-2")]
    fn a_line_no_shell_would_run_is_an_error_and_never_a_panic() {
        for line in ["a 'b", "a \"b", "a `b", "a $(b", "a <<E\nb", "(a", "a ${b"] {
            assert!(commands(line).is_err(), "{line}");
        }
        assert!(commands(&"$(".repeat(10_000)).unwrap_err().contains("deep"));
        assert!(commands(&"(".repeat(10_000)).unwrap_err().contains("deep"));
        // Every prefix of a line with every construct ends in an answer.
        let line = "a \\\n 'b' \"c $(d `e` \\\" )\" $'f' <(g) 2>&1 <<-'E' # h\n\tx\n\tE\n(i) &>j";
        for end in (0..=line.len()).filter(|end| line.is_char_boundary(*end)) {
            let _ = commands(&line[..end]);
        }
    }
}
