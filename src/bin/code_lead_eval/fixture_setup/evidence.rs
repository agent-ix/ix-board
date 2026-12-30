// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::Result;

pub(crate) fn looks_like_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, byte)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

pub(crate) fn bash_word(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

pub(crate) fn write_once(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    Ok(())
}

pub(crate) fn write_json(path: &Path, data: &Value) -> Result<()> {
    static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
    let staging = path.with_extension(format!(
        "staging-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    write_once(&staging, &serde_json::to_vec(data)?)?;
    let publish = fs::hard_link(&staging, path);
    let cleanup = fs::remove_file(staging);
    publish?;
    cleanup?;
    Ok(())
}

pub(crate) fn output_file(path: &Path) -> Result<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?)
}

pub(crate) fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_reader(File::open(path)?)?)
}

pub(crate) fn lines(path: &Path) -> Result<Vec<Value>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut records = Vec::new();
    let mut input = BufReader::new(file);
    let mut line = Vec::new();
    loop {
        line.clear();
        let length = input.read_until(b'\n', &mut line)?;
        if length == 0 || !line.ends_with(b"\n") {
            break;
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        records.push(serde_json::from_slice(&line)?);
    }
    Ok(records)
}

pub(crate) fn stdout(label: &str, result: Output) -> Result<String> {
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stderr);
        let tail: String = detail.chars().take(700).collect();
        return Err(format!("{label} exited with {}: {}", result.status, tail.trim()).into());
    }
    Ok(String::from_utf8(result.stdout)?)
}

pub(crate) fn poll<T>(
    label: &str,
    max: Duration,
    probe: impl FnMut() -> Result<Option<T>>,
) -> Result<T> {
    poll_at(label, max, Duration::from_millis(125), probe)
}

pub(crate) fn poll_at<T>(
    label: &str,
    max: Duration,
    interval: Duration,
    mut probe: impl FnMut() -> Result<Option<T>>,
) -> Result<T> {
    let end = Instant::now() + max;
    loop {
        if let Some(value) = probe()? {
            return Ok(value);
        }
        if Instant::now() >= end {
            return Err(format!("timed out waiting for {label}").into());
        }
        thread::sleep(interval);
    }
}

pub(crate) fn file_digest(path: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut File::open(path)?, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

pub(crate) fn exact_text<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value[field]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("missing {field} in gate evidence").into())
}

pub(crate) fn command_json(label: &str, command: &mut Command) -> Result<Value> {
    let output = stdout(label, command.output()?)?;
    Ok(serde_json::from_str(&output)?)
}

pub(crate) fn contains_bytes(path: &Path, needle: &[u8]) -> Result<bool> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut chunk = vec![0u8; 256 * 1024 + needle.len()];
    let mut prefix = 0;
    loop {
        let amount = reader.read(&mut chunk[prefix..])?;
        if amount == 0 {
            return Ok(false);
        }
        let length = prefix + amount;
        if chunk[..length]
            .windows(needle.len())
            .any(|window| window == needle)
        {
            return Ok(true);
        }
        prefix = (needle.len() - 1).min(length);
        chunk.copy_within(length - prefix..length, 0);
    }
}

pub(crate) fn rollout(sessions: &Path, id: &str) -> Result<Option<PathBuf>> {
    if !looks_like_uuid(id) {
        return Err("native lead session is not an exact UUID".into());
    }
    let suffix = format!("{id}.jsonl");
    let mut pending = vec![(sessions.to_owned(), 0)];
    let mut matches = Vec::new();
    while let Some((dir, depth)) = pending.pop() {
        for child in fs::read_dir(dir)? {
            let child = child?;
            let kind = child.file_type()?;
            if kind.is_dir() && depth < 5 {
                pending.push((child.path(), depth + 1));
            } else if kind.is_file() && child.file_name().to_string_lossy().ends_with(&suffix) {
                matches.push(child.path());
            }
        }
    }
    match matches.len() {
        0 | 1 => Ok(matches.pop()),
        _ => Err("more than one rollout matched the exact lead session".into()),
    }
}
