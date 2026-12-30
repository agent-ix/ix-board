// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded, read-only capture from an already-running configured Codex watcher log.

use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// One unmodified UTF-8 line from the existing watcher JSONL source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CapturedLine {
    /// Line without its trailing newline.
    pub(crate) text: String,
}

/// Bounded watcher input with source identity and any incomplete-evidence diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Capture {
    /// Exact requested program scope.
    pub(crate) program: String,
    /// Exact requested lane scope.
    pub(crate) lane: String,
    /// Existing source path supplied by the operator.
    pub(crate) source_path: PathBuf,
    /// Source device and inode captured at open, where supported.
    pub(crate) source_identity: (u64, u64),
    /// Wall-clock start time in Unix milliseconds, for capture provenance.
    pub(crate) started_unix_ms: u64,
    /// Raw complete rows, plus a trailing partial row if the deadline expires.
    pub(crate) lines: Vec<CapturedLine>,
    /// Requested number of complete JSONL rows.
    pub(crate) requested: usize,
    /// Number of complete nonempty rows collected, including malformed rows.
    pub(crate) samples: usize,
    /// Wall time spent collecting.
    pub(crate) elapsed_ms: u64,
    /// The total collection deadline expired before all rows arrived.
    pub(crate) timed_out: bool,
    /// The source was replaced or truncated while it was being read.
    pub(crate) source_changed: bool,
    /// Malformed rows or rows outside the requested program/lane scope.
    pub(crate) scope_issues: Vec<String>,
    /// Read, deadline, rotation or partial-row diagnostic, if present.
    pub(crate) diagnostic: Option<String>,
}

impl Capture {
    /// Whether the requested number of rows arrived from the unchanged exact-scope source.
    #[must_use]
    pub(crate) fn complete(&self) -> bool {
        self.samples >= self.requested
            && !self.timed_out
            && !self.source_changed
            && self.scope_issues.is_empty()
            && self.diagnostic.is_none()
    }

    /// The captured complete rows as JSONL-compatible text.
    #[must_use]
    pub(crate) fn raw_text(&self) -> String {
        let mut text = String::new();
        for line in &self.lines {
            text.push_str(&line.text);
            text.push('\n');
        }
        text
    }
}

/// Tail N fresh rows from an existing official watcher log, without starting or changing it.
///
/// The cursor starts at the file's current end, so this captures new watcher output rather than
/// replaying an arbitrary saved file. Rotation, truncation, malformed rows, unknown scope and
/// timeout remain explicit in the returned capture for the evaluator to reject.
pub(crate) fn collect(
    watcher_log: &Path,
    program: &str,
    lane: &str,
    samples: usize,
    interval_ms: u64,
    timeout_ms: u64,
) -> Result<Capture, String> {
    if !valid_program(program) {
        return Err("program must be a valid ix-board program name".into());
    }
    if !valid_lane(lane) {
        return Err("lane must be a fully-qualified server:workspace:tab address".into());
    }
    if !(1..=60).contains(&samples) {
        return Err("samples must be between 1 and 60".into());
    }
    if !(100..=10_000).contains(&interval_ms) {
        return Err("interval-ms must be between 100 and 10000".into());
    }
    if !(1_000..=300_000).contains(&timeout_ms) {
        return Err("timeout-ms must be between 1000 and 300000".into());
    }

    let started = Instant::now();
    let started_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("system clock is before Unix epoch: {error}"))?
        .as_millis()
        .try_into()
        .map_err(|_| "capture start time is outside supported range".to_owned())?;
    let (mut reader, source_identity, offset) = open_existing_log(watcher_log)?;
    let mut capture = Capture {
        program: program.to_owned(),
        lane: lane.to_owned(),
        source_path: watcher_log.to_owned(),
        source_identity,
        started_unix_ms,
        lines: Vec::new(),
        requested: samples,
        samples: 0,
        elapsed_ms: 0,
        timed_out: false,
        source_changed: false,
        scope_issues: Vec::new(),
        diagnostic: None,
    };
    let mut logical_offset = offset;
    let deadline = started + Duration::from_millis(timeout_ms);
    let mut pending = Vec::new();

    while capture.samples < samples {
        match validate_source(watcher_log, &reader, source_identity, logical_offset) {
            Ok(()) => {}
            Err(error) => {
                capture.source_changed = error.contains("rotated") || error.contains("truncated");
                capture.diagnostic = Some(error);
                break;
            }
        }

        let mut fragment = Vec::new();
        match reader.read_until(b'\n', &mut fragment) {
            Ok(0) => {
                if Instant::now() >= deadline {
                    capture.timed_out = true;
                    capture.diagnostic = Some(format!(
                        "watcher source timed out after {} of {samples} rows",
                        capture.samples
                    ));
                    break;
                }
                thread::sleep(
                    Duration::from_millis(interval_ms)
                        .min(deadline.saturating_duration_since(Instant::now())),
                );
            }
            Ok(read) => {
                logical_offset = logical_offset.saturating_add(read as u64);
                pending.extend(fragment);
                if pending.last() == Some(&b'\n') {
                    pending.pop();
                    if pending.last() == Some(&b'\r') {
                        pending.pop();
                    }
                    let line = String::from_utf8_lossy(&pending).into_owned();
                    pending.clear();
                    capture.samples += usize::from(!line.trim().is_empty());
                    check_scope(&mut capture, &line);
                    capture.lines.push(CapturedLine { text: line });
                }
            }
            Err(error) => {
                capture.diagnostic = Some(format!("read watcher source: {error}"));
                break;
            }
        }
    }

    if !pending.is_empty() {
        let line = String::from_utf8_lossy(&pending).into_owned();
        capture
            .scope_issues
            .push("watcher source ended with an incomplete JSONL row".into());
        capture.lines.push(CapturedLine { text: line });
        capture
            .diagnostic
            .get_or_insert_with(|| "watcher source has a partial row".into());
    }
    capture.elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    Ok(capture)
}

fn open_existing_log(path: &Path) -> Result<(BufReader<File>, (u64, u64), u64), String> {
    let path_metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("inspect watcher source {}: {error}", path.display()))?;
    if path_metadata.file_type().is_symlink() || !path_metadata.is_file() {
        return Err(format!(
            "watcher source is not a regular non-symlink file: {}",
            path.display()
        ));
    }
    let file = File::open(path)
        .map_err(|error| format!("open existing watcher source {}: {error}", path.display()))?;
    let file_metadata = file
        .metadata()
        .map_err(|error| format!("inspect opened watcher source {}: {error}", path.display()))?;
    let path_identity = identity(&path_metadata)?;
    let file_identity = identity(&file_metadata)?;
    if path_identity != file_identity {
        return Err("watcher source changed while opening".into());
    }
    let offset = file_metadata.len();
    let mut reader = BufReader::new(file);
    if offset > 0 {
        reader
            .seek(SeekFrom::Start(offset - 1))
            .map_err(|error| format!("inspect watcher source tail: {error}"))?;
        let mut last = [0_u8; 1];
        reader
            .read_exact(&mut last)
            .map_err(|error| format!("read watcher source tail: {error}"))?;
        if last[0] != b'\n' {
            return Err("watcher source ends with an incomplete row at capture start".into());
        }
    }
    reader
        .seek(SeekFrom::Start(offset))
        .map_err(|error| format!("position watcher source at current end: {error}"))?;
    Ok((reader, file_identity, offset))
}

fn validate_source(
    path: &Path,
    reader: &BufReader<File>,
    original_identity: (u64, u64),
    offset: u64,
) -> Result<(), String> {
    let path_metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("watcher source became unreadable: {error}"))?;
    if path_metadata.file_type().is_symlink() || !path_metadata.is_file() {
        return Err("watcher source was replaced by a non-regular file".into());
    }
    if identity(&path_metadata)? != original_identity {
        return Err("watcher source rotated while sampling".into());
    }
    if path_metadata.len() < offset {
        return Err("watcher source was truncated while sampling".into());
    }
    let opened = reader
        .get_ref()
        .metadata()
        .map_err(|error| format!("inspect opened watcher source: {error}"))?;
    if identity(&opened)? != original_identity {
        return Err("opened watcher source identity changed".into());
    }
    Ok(())
}

#[cfg(unix)]
fn identity(metadata: &fs::Metadata) -> Result<(u64, u64), String> {
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(not(unix))]
fn identity(_metadata: &fs::Metadata) -> Result<(u64, u64), String> {
    Err("watcher source identity checks require a Unix host".into())
}

fn check_scope(capture: &mut Capture, line: &str) {
    if line.trim().is_empty() {
        return;
    }
    let row: serde_json::Value = match serde_json::from_str(line) {
        Ok(row) => row,
        Err(error) => {
            capture
                .scope_issues
                .push(format!("malformed watcher JSON row: {error}"));
            return;
        }
    };
    if row.get("program").and_then(serde_json::Value::as_str) != Some(capture.program.as_str()) {
        capture
            .scope_issues
            .push("watcher row program is missing or mismatched".into());
    }
    let Some(recovery) = row.get("recovery").and_then(serde_json::Value::as_array) else {
        capture
            .scope_issues
            .push("watcher row has no recovery array for lane validation".into());
        return;
    };
    if recovery.is_empty() {
        capture
            .scope_issues
            .push("watcher row has no recovery entries for lane validation".into());
    }
    for entry in recovery {
        if entry.get("lane").and_then(serde_json::Value::as_str) != Some(capture.lane.as_str()) {
            capture
                .scope_issues
                .push("watcher recovery lane is missing or mismatched".into());
        }
    }
}

fn valid_program(program: &str) -> bool {
    let mut chars = program.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        && program.len() <= 64
}

fn valid_lane(lane: &str) -> bool {
    let parts: Vec<_> = lane.split(':').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::io::Write;

    const PROGRAM: &str = "TEST";
    const LANE: &str = "test:work:lead";

    fn row(program: &str, lane: &str) -> String {
        format!(
            r#"{{"program":"{program}","complete":true,"recovery":[{{"lane":"{lane}","outcome":"SKIPPED"}}]}}"#
        )
    }

    #[test]
    #[trace("FR-058-AC-3", "FR-058-AC-4")]
    fn collector_tails_only_new_rows_from_the_existing_exact_scope_source() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("official-watcher.jsonl");
        fs::write(&path, format!("{}\n", row(PROGRAM, LANE))).unwrap();
        let writer_path = path.clone();
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let mut file = File::options().append(true).open(writer_path).unwrap();
            writeln!(file, "{}", row(PROGRAM, LANE)).unwrap();
            writeln!(file, "{}", row(PROGRAM, LANE)).unwrap();
        });
        let capture = collect(&path, PROGRAM, LANE, 2, 100, 1_000).unwrap();
        writer.join().unwrap();
        assert!(capture.complete());
        assert_eq!(capture.samples, 2);
        assert_eq!(capture.lines.len(), 2);
        assert_eq!(capture.source_path, path);
    }

    #[test]
    #[trace("FR-058-AC-3", "FR-058-AC-4")]
    fn malformed_and_foreign_scope_rows_are_preserved_and_incomplete() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("official-watcher.jsonl");
        fs::write(&path, "\n").unwrap();
        let writer_path = path.clone();
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let mut file = File::options().append(true).open(writer_path).unwrap();
            writeln!(file, "{{ malformed").unwrap();
            writeln!(file, "{}", row(PROGRAM, "foreign:work:lead")).unwrap();
            writeln!(file, r#"{{"status":"UNKNOWN"}}"#).unwrap();
        });
        let capture = collect(&path, PROGRAM, LANE, 3, 100, 1_000).unwrap();
        writer.join().unwrap();
        assert!(!capture.complete());
        assert_eq!(capture.samples, 3);
        assert!(capture.raw_text().contains("{ malformed"));
        assert!(capture.raw_text().contains("UNKNOWN"));
        assert!(
            capture
                .scope_issues
                .iter()
                .any(|issue| issue.contains("malformed"))
        );
        assert!(
            capture
                .scope_issues
                .iter()
                .any(|issue| issue.contains("lane"))
        );
    }

    #[test]
    #[trace("FR-058-AC-3", "FR-058-AC-4")]
    fn timeout_returns_partial_rows_and_rotation_fails_closed() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("official-watcher.jsonl");
        fs::write(&path, format!("{}\n", row(PROGRAM, LANE))).unwrap();
        let writer_path = path.clone();
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let mut file = File::options().append(true).open(writer_path).unwrap();
            writeln!(file, "{}", row(PROGRAM, LANE)).unwrap();
        });
        let capture = collect(&path, PROGRAM, LANE, 2, 100, 1_000).unwrap();
        writer.join().unwrap();
        assert!(capture.timed_out);
        assert_eq!(capture.samples, 1);
        assert!(!capture.complete());

        let writer_path = path.clone();
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let rotated = writer_path.with_extension("old");
            fs::rename(&writer_path, rotated).unwrap();
            fs::write(&writer_path, format!("{}\n", row(PROGRAM, LANE))).unwrap();
        });
        let capture = collect(&path, PROGRAM, LANE, 1, 100, 1_000).unwrap();
        writer.join().unwrap();
        assert!(capture.source_changed);
        assert!(!capture.complete());
    }
}
