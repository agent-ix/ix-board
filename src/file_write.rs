// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The one writer of hand-readable files (scope files and the ix-board configuration): an
//! advisory lock on `<file>.lock` around every read-modify-write, a uniquely named temporary
//! file in the same directory that is synced before it is renamed over the file, and TOML
//! edits that keep the comments and layout of every key they do not change (FR-055).

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ix_trace_rs::implements;

/// How long a writer waits for another writer of the same file.
const LOCK_WAIT: Duration = Duration::from_secs(10);

/// The advisory lock on `<file>.lock`; released when dropped.
pub struct FileLock {
    #[cfg(unix)]
    _file: File,
    #[cfg(not(unix))]
    path: PathBuf,
}

/// The sidecar lock path of `target`.
#[must_use]
pub fn lock_path(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(".lock");
    PathBuf::from(name)
}

impl FileLock {
    /// Takes the lock of `target`, waiting up to ten seconds for another writer.
    ///
    /// # Errors
    ///
    /// The lock file cannot be opened, or another writer holds it past the wait.
    #[cfg(unix)]
    pub fn acquire(target: &Path) -> std::io::Result<Self> {
        use rustix::fs::{FlockOperation, flock};
        let path = lock_path(target);
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)?;
        let started = Instant::now();
        loop {
            match flock(&file, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(Self { _file: file }),
                Err(rustix::io::Errno::WOULDBLOCK) if started.elapsed() < LOCK_WAIT => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(rustix::io::Errno::WOULDBLOCK) => return Err(timed_out(&path)),
                Err(errno) => return Err(errno.into()),
            }
        }
    }

    /// Takes the lock of `target`, waiting up to ten seconds for another writer.
    ///
    /// # Errors
    ///
    /// The lock file cannot be created, or another writer holds it past the wait.
    #[cfg(not(unix))]
    pub fn acquire(target: &Path) -> std::io::Result<Self> {
        let path = lock_path(target);
        let started = Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(Self { path }),
                Err(error)
                    if error.kind() == std::io::ErrorKind::AlreadyExists
                        && started.elapsed() < LOCK_WAIT =>
                {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    return Err(timed_out(&path));
                }
                Err(error) => return Err(error),
            }
        }
    }
}

#[cfg(not(unix))]
impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn timed_out(path: &Path) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        format!(
            "another writer holds {} after {}s",
            path.display(),
            LOCK_WAIT.as_secs()
        ),
    )
}

/// Replaces `path` with `text`: writes a temporary file whose name no other writer uses in the
/// same directory, syncs it, renames it over `path` and syncs the directory. The caller holds
/// the file's [`FileLock`].
///
/// # Errors
///
/// A write, sync or rename fails; the temporary file is removed.
#[implements("FR-055-AC-19")]
pub fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let directory = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let staging = directory.join(format!(
        ".{name}.{}.{}.{nanos}.writing",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let written = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&staging, path)?;
        #[cfg(unix)]
        File::open(directory)?.sync_all()?;
        Ok(())
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    written
}

/// Locks `path`, reads it (`None` when it does not exist), lets `edit` produce the new text,
/// and replaces the file with it.
///
/// # Errors
///
/// The lock, read or replace fails, or `edit` refuses; the file is unchanged.
pub fn edit<T, E>(
    path: &Path,
    edit: impl FnOnce(Option<String>) -> Result<(String, T), E>,
) -> Result<T, E>
where
    E: From<std::io::Error>,
{
    let _lock = FileLock::acquire(path)?;
    let existing = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let (text, value) = edit(existing)?;
    replace(path, &text)?;
    Ok(value)
}

/// `updated` rendered in the layout of `existing`: every key whose value is unchanged keeps its
/// text, comments and position; changed keys take the new value, new keys are appended and
/// removed keys are dropped.
///
/// # Errors
///
/// Either text is not TOML.
#[implements("FR-055-AC-19")]
pub fn merge_toml(existing: &str, updated: &str) -> Result<String, String> {
    let mut document: toml_edit::DocumentMut = existing
        .parse()
        .map_err(|error: toml_edit::TomlError| error.to_string())?;
    let new: toml_edit::DocumentMut = updated
        .parse()
        .map_err(|error: toml_edit::TomlError| error.to_string())?;
    merge_table(document.as_table_mut(), new.as_table());
    Ok(document.to_string())
}

fn merge_table(old: &mut toml_edit::Table, new: &toml_edit::Table) {
    let stale: Vec<String> = old
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| !new.contains_key(key))
        .collect();
    for key in stale {
        old.remove(&key);
    }
    for (key, item) in new {
        match old.get_mut(key) {
            Some(existing) => merge_item(existing, item),
            None => {
                old.insert(key, item.clone());
            }
        }
    }
}

fn merge_item(old: &mut toml_edit::Item, new: &toml_edit::Item) {
    use toml_edit::Item;
    match (&mut *old, new) {
        (Item::Table(old), Item::Table(new)) => merge_table(old, new),
        (Item::ArrayOfTables(old), Item::ArrayOfTables(new)) if old.len() == new.len() => {
            for (old, new) in old.iter_mut().zip(new.iter()) {
                merge_table(old, new);
            }
        }
        (Item::Value(old_value), Item::Value(new_value)) => {
            if !same_value(old_value, new_value) {
                let decor = old_value.decor().clone();
                *old_value = new_value.clone();
                *old_value.decor_mut() = decor;
            }
        }
        _ => *old = new.clone(),
    }
}

fn same_value(a: &toml_edit::Value, b: &toml_edit::Value) -> bool {
    let plain = |value: &toml_edit::Value| {
        let mut value = value.clone();
        value.decor_mut().clear();
        value.to_string()
    };
    plain(a) == plain(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-055-AC-19")]
    fn merging_keeps_comments_and_layout_of_unchanged_keys() {
        let existing = "# my program\nversion = 2\nprogram = \"QSL\" # the name\n\n\
                        # who runs it\ncoordinator = \"a:b:c\"\n\n[[lanes]]\naddress = \"a:b:1\"\n";
        let updated = "version = 2\nprogram = \"QSL\"\ncoordinator = \"a:b:d\"\n\n\
                       [[lanes]]\naddress = \"a:b:1\"\n\n[[lanes]]\naddress = \"a:b:2\"\n";
        let merged = merge_toml(existing, updated).unwrap();
        assert!(merged.starts_with("# my program\nversion = 2\nprogram = \"QSL\" # the name\n"));
        assert!(
            merged.contains("# who runs it\ncoordinator = \"a:b:d\""),
            "{merged}"
        );
        assert!(merged.contains("address = \"a:b:2\""), "{merged}");
        let value: toml::Value = toml::from_str(&merged).unwrap();
        assert_eq!(value["lanes"].as_array().unwrap().len(), 2);
    }

    #[test]
    #[trace("FR-055-AC-19")]
    fn concurrent_edits_through_the_lock_all_land() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("counter.toml");
        std::fs::write(&path, "n = 0\n").unwrap();
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for _ in 0..10 {
                        edit(&path, |text| {
                            let value: toml::Value = toml::from_str(&text.unwrap()).unwrap();
                            let n = value["n"].as_integer().unwrap() + 1;
                            Ok::<_, std::io::Error>((format!("n = {n}\n"), ()))
                        })
                        .unwrap();
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "n = 80\n");
        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".writing"))
            .collect();
        assert!(leftovers.is_empty(), "no temporary file is left behind");
    }
}
