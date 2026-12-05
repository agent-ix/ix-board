// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Heuristic grouping of failed test output for human review.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Failure {
    test: String,
    signature: String,
    files: BTreeSet<String>,
    cause: Option<(String, String)>,
}

/// Builds human-readable failure cluster proposals from cargo output or ledger rows.
pub fn cluster(input: &str, repo: &Path) -> Result<String, String> {
    let mut failures = parse_failures(input);
    if failures.is_empty() {
        return Err(
            "no failing tests found; provide cargo test output or failure ledger rows".into(),
        );
    }
    for failure in &mut failures {
        failure.files = failure
            .files
            .iter()
            .map(|file| repo_relative_path(repo, file))
            .collect();
        failure.cause = likely_cause(repo, &failure.files);
    }
    let mut clusters: BTreeMap<(String, String), Vec<Failure>> = BTreeMap::new();
    for failure in failures {
        let cause = failure
            .cause
            .as_ref()
            .map(|(sha, _)| sha.clone())
            .unwrap_or_else(|| "unknown".into());
        clusters
            .entry((failure.signature.clone(), cause))
            .or_default()
            .push(failure);
    }

    let red_count = clusters.values().map(Vec::len).sum::<usize>();
    let mut output = format!("{red_count} reds, {} causes\n", clusters.len());
    for (index, ((signature, _), members)) in clusters.iter().enumerate() {
        let tests = members
            .iter()
            .map(|failure| failure.test.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let files = members
            .iter()
            .flat_map(|failure| failure.files.iter().cloned())
            .collect::<BTreeSet<_>>();
        let cause = members.iter().find_map(|failure| failure.cause.as_ref());
        output.push_str(&format!(
            "\nBlock proposal {} ({} tests)\n",
            index + 1,
            tests.len()
        ));
        output.push_str(&format!("Tests: {}\n", tests.join(", ")));
        output.push_str(&format!("Signature: {signature}\n"));
        match cause {
            Some((sha, subject)) => output.push_str(&format!("Likely cause: {subject} ({sha})\n")),
            None => output.push_str("Likely cause: unknown (no matching git history)\n"),
        }
        output.push_str(&format!(
            "Files: {}\n",
            if files.is_empty() {
                "unknown".into()
            } else {
                files.into_iter().collect::<Vec<_>>().join(", ")
            }
        ));
    }
    Ok(output)
}

fn parse_failures(input: &str) -> Vec<Failure> {
    let lines = input.lines().collect::<Vec<_>>();
    let mut failures = Vec::new();
    let mut index = 0;
    let mut context_signature = None;
    let mut context_files = BTreeSet::new();
    while index < lines.len() {
        let line = lines[index].trim();
        if line.starts_with('#') {
            context_signature = None;
            context_files.clear();
        }
        if let Some(signature) = failure_context(line) {
            context_signature = Some(normalize(signature));
            context_files.extend(find_files(line));
        }
        if let Some(test) = line
            .strip_prefix("---- ")
            .and_then(|line| line.strip_suffix(" stdout ----"))
        {
            index += 1;
            let mut block = Vec::new();
            while index < lines.len() && !lines[index].trim().starts_with("---- ") {
                block.push(lines[index]);
                index += 1;
            }
            let details = block.join(" ");
            let signature = first_error(&block)
                .map(normalize)
                .unwrap_or_else(|| "test failed".into());
            failures.push(Failure {
                test: test.to_string(),
                signature,
                files: find_files(&details),
                cause: None,
            });
            continue;
        }

        if let Some(test) = line
            .strip_prefix("- ")
            .map(str::trim)
            .map(|value| value.trim_matches('`'))
            .filter(|value| is_test_name(value))
        {
            failures.push(Failure {
                test: test.to_string(),
                signature: context_signature
                    .clone()
                    .unwrap_or_else(|| format!("unknown failure signature for test {test}")),
                files: context_files.clone(),
                cause: None,
            });
        }

        if line.contains('|') {
            let cells = line
                .split('|')
                .map(str::trim)
                .filter(|cell| !cell.is_empty())
                .collect::<Vec<_>>();
            let row = cells.join(" ");
            if let Some(test) = cells.iter().find(|cell| is_test_name(cell)) {
                let signature = first_error(&cells)
                    .map(normalize)
                    .unwrap_or_else(|| normalize(&row));
                failures.push(Failure {
                    test: (*test).to_string(),
                    signature,
                    files: find_files(&row),
                    cause: None,
                });
            }
        }
        index += 1;
    }

    if failures.is_empty() {
        for line in &lines {
            let trimmed = line.trim();
            if trimmed.contains("FAILED") && is_test_name(trimmed) {
                let test = trimmed
                    .split_whitespace()
                    .find(|part| is_test_name(part))
                    .unwrap_or(trimmed);
                failures.push(Failure {
                    test: test.to_string(),
                    signature: normalize(trimmed),
                    files: find_files(trimmed),
                    cause: None,
                });
            }
        }
    }
    failures
}

fn failure_context(line: &str) -> Option<&str> {
    let cleaned = line.trim_matches(|ch: char| ch == '`' || ch == '*' || ch == ' ');
    let lower = cleaned.to_ascii_lowercase();
    (lower.contains("panicked at")
        || lower.contains("panic at")
        || lower.contains("failure:")
        || lower.contains("fail with")
        || lower.contains("failures are")
        || lower.contains("sourceuseownerrequired")
        || lower.contains("malformedmember")
        || lower.contains("refcell already borrowed")
        || lower.contains("reports proved violation")
        || lower.contains("fails replay"))
    .then_some(cleaned)
}

fn is_test_name(value: &str) -> bool {
    value.contains("::") || value.starts_with("test_") || value.contains("test_")
}

fn first_error<'a>(lines: &'a [&str]) -> Option<&'a str> {
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("panicked at") {
            let location_only = trimmed.split_once(".rs:").is_some_and(|(_, suffix)| {
                suffix
                    .chars()
                    .all(|ch| ch.is_ascii_digit() || matches!(ch, ':' | '`' | ')' | ','))
            });
            if location_only {
                if let Some(message) = lines[index + 1..]
                    .iter()
                    .map(|line| line.trim())
                    .find(|line| !line.is_empty())
                {
                    return Some(message);
                }
            }
            return Some(trimmed);
        }
        if lower.starts_with("error") || lower.contains("error[") {
            return Some(trimmed);
        }
    }
    None
}

fn normalize(line: &str) -> String {
    let mut output = String::new();
    let mut digits = false;
    let normalized_input = line
        .trim()
        .split_whitespace()
        .filter(|word| !word.contains(".rs"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut chars = normalized_input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_ascii_digit() {
            if !digits {
                output.push('#');
            }
            digits = true;
        } else {
            digits = false;
            output.push(ch);
        }
    }
    let words = output.split_whitespace().collect::<Vec<_>>();
    words.join(" ")
}

fn find_files(text: &str) -> BTreeSet<String> {
    text.split_whitespace()
        .filter_map(|word| {
            let cleaned = word.trim_start_matches(['`', '*', '"', '\'', '(', '[']);
            let start = if cleaned.starts_with('/') {
                0
            } else {
                cleaned.find(|ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')?
            };
            let candidate = cleaned[start..].trim_end_matches(|ch: char| {
                !ch.is_ascii_alphanumeric() && ch != '_' && ch != '.' && ch != '/' && ch != '-'
            });
            let (path, extension) = candidate.split_once(".rs")?;
            (extension.is_empty() || extension.starts_with(':'))
                .then(|| format!("{path}.rs"))
                .filter(|path| path.contains('/'))
        })
        .collect()
}

fn repo_relative_path(repo: &Path, file: &str) -> String {
    let path = Path::new(file);
    if !path.is_absolute() {
        return file.to_string();
    }
    let Ok(root) = repo.canonicalize() else {
        return file.to_string();
    };
    if let Ok(relative) = path.strip_prefix(&root) {
        return relative.display().to_string();
    }
    let Some(root_name) = root.file_name() else {
        return file.to_string();
    };
    let components = path.components().collect::<Vec<_>>();
    for (index, component) in components.iter().enumerate() {
        if component.as_os_str() == root_name {
            let suffix =
                components[index + 1..]
                    .iter()
                    .fold(PathBuf::new(), |mut path, component| {
                        path.push(component.as_os_str());
                        path
                    });
            if root.join(&suffix).is_file() {
                return suffix.display().to_string();
            }
        }
    }
    file.to_string()
}

fn likely_cause(repo: &Path, files: &BTreeSet<String>) -> Option<(String, String)> {
    files.iter().find_map(|file| {
        let output = Command::new("git")
            .current_dir(repo)
            .args([
                "log",
                "--first-parent",
                "-1",
                "--format=%H%x09%s",
                "--",
                file,
            ])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&output.stdout);
        let (sha, subject) = line.trim().split_once('\t')?;
        (!sha.is_empty()).then(|| (sha.to_string(), subject.to_string()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_failures_cluster_by_signature_and_file_with_numbers_normalized() {
        let input = "---- crate::tests::first stdout ----\npanicked at src/lib.rs:10:2:\nassertion failed: left == right\n---- crate::tests::second stdout ----\npanicked at src/lib.rs:99:8:\nassertion failed: left == right\n";
        let failures = parse_failures(input);
        assert_eq!(failures.len(), 2);
        assert_eq!(failures[0].signature, failures[1].signature);
        assert!(failures[0].files.contains("src/lib.rs"));
    }

    #[test]
    fn ledger_rows_keep_tests_and_propose_a_cluster() {
        let input = "| test | error | file |\n| --- | --- | --- |\n| crate::tests::first | error[E1]: unresolved name 17 | src/lib.rs |\n| crate::tests::second | error[E1]: unresolved name 22 | src/lib.rs |\n";
        let failures = parse_failures(input);
        assert_eq!(failures.len(), 2);
        assert_eq!(failures[0].signature, failures[1].signature);
        assert_eq!(
            failures[0].files,
            BTreeSet::from(["src/lib.rs".to_string()])
        );
    }

    #[test]
    fn issue_comment_failure_bullets_inherit_the_nearest_error_and_file() {
        let input = "## QSL-4244 — replay borrow panic\nAll panic at `fsl-replay/src/probability_certificate/document/measure.rs:474:22`, `RefCell already borrowed`.\n- `exact_probabilistic_item::first_case`\n- `exact_probabilistic_item::second_case`\n";
        let failures = parse_failures(input);
        assert_eq!(failures.len(), 2);
        assert_eq!(failures[0].signature, failures[1].signature);
        assert!(
            failures[0]
                .files
                .contains("fsl-replay/src/probability_certificate/document/measure.rs")
        );
        assert_eq!(
            failures[0].signature,
            "All panic at `RefCell already borrowed`."
        );
    }

    #[test]
    fn no_failure_rows_is_an_explicit_input_error() {
        assert!(
            cluster("everything passed", Path::new("."))
                .unwrap_err()
                .contains("no failing tests found")
        );
    }

    #[test]
    fn contextless_ledger_bullets_remain_separate_proposals() {
        let failures = parse_failures("- `module::first`\n- `module::second`\n");
        assert_eq!(failures.len(), 2);
        assert_ne!(failures[0].signature, failures[1].signature);
    }
}
