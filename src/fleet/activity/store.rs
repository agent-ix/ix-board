// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::Pane;
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) struct Store(Connection);
struct Previous {
    fingerprint: String,
    observed: i64,
    changed: i64,
    waiting: Option<i64>,
    stale: Option<bool>,
}
impl Store {
    #[implements("FR-034-AC-24")]
    pub(super) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let db = Connection::open(path).map_err(|e| e.to_string())?;
        db.busy_timeout(std::time::Duration::from_secs(1))
            .map_err(|e| e.to_string())?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS pane_poll (lane TEXT PRIMARY KEY, fingerprint TEXT NOT NULL, observed INTEGER NOT NULL, changed INTEGER NOT NULL, waiting INTEGER, stale INTEGER);") .map_err(|e| e.to_string())?;
        Ok(Self(db))
    }

    #[implements("FR-034-AC-24", "FR-034-AC-26")]
    pub(super) fn observe_before(
        &mut self,
        lane: &str,
        tail: &str,
        harness: crate::agents::HarnessKind,
        now: u64,
        deadline: std::time::Instant,
    ) -> Result<Pane, String> {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            return Err("pane persistence deadline exhausted".into());
        }
        self.0
            .busy_timeout(remaining.min(std::time::Duration::from_millis(500)))
            .map_err(|e| e.to_string())?;
        self.observe(lane, tail, harness, now)
    }

    #[implements("FR-034-AC-24", "FR-034-AC-26")]
    pub(super) fn observe(
        &mut self,
        lane: &str,
        tail: &str,
        harness: crate::agents::HarnessKind,
        now: u64,
    ) -> Result<Pane, String> {
        let mut pane = parse(tail, harness)?;
        let normalized = tail
            .lines()
            .map(|line| {
                line.split_once("Working (")
                    .map_or_else(|| line.to_owned(), |(prefix, _)| format!("{prefix}Working"))
            })
            .collect::<Vec<_>>()
            .join("\n");
        let fingerprint = format!("{:x}", Sha256::digest(normalized.as_bytes()));
        let now = i64::try_from(now).map_err(|e| e.to_string())?;
        // Acquire the writer reservation before SELECT. Deferred transactions on
        // concurrent host readers cannot wait when upgrading their read locks.
        let tx = self
            .0
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let previous: Option<Previous> = tx
            .query_row(
                "SELECT fingerprint,observed,changed,waiting,stale FROM pane_poll WHERE lane=?1",
                [lane.to_lowercase()],
                |row| {
                    Ok(Previous {
                        fingerprint: row.get(0)?,
                        observed: row.get(1)?,
                        changed: row.get(2)?,
                        waiting: row.get(3)?,
                        stale: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let same = previous
            .as_ref()
            .is_some_and(|p| p.fingerprint == fingerprint && p.observed <= now);
        let changed = previous
            .as_ref()
            .filter(|p| p.fingerprint == fingerprint && p.observed <= now)
            .map_or(now, |p| p.changed);
        let waiting = if pane.waiting {
            Some(
                previous
                    .as_ref()
                    .and_then(|p| p.waiting)
                    .filter(|wait| *wait <= now)
                    .unwrap_or(now),
            )
        } else {
            None
        };
        pane.stale = previous
            .as_ref()
            .filter(|p| p.observed <= now)
            .and_then(|p| {
                if p.observed == now && same {
                    p.stale
                } else {
                    Some(same)
                }
            });
        pane.unchanged_secs = pane
            .stale
            .map(|_| u64::try_from(now.saturating_sub(changed)).unwrap_or(0));
        if let Some(wait) = waiting {
            pane.wait_secs = Some(
                pane.wait_secs
                    .unwrap_or(0)
                    .max(u64::try_from(now.saturating_sub(wait)).unwrap_or(0)),
            );
        }
        tx.execute("INSERT INTO pane_poll VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT(lane) DO UPDATE SET fingerprint=excluded.fingerprint,observed=excluded.observed,changed=excluded.changed,waiting=excluded.waiting,stale=excluded.stale", params![lane.to_lowercase(), fingerprint, now, changed, waiting, pane.stale]).map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(pane)
    }
}

#[implements("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-31")]
pub(super) fn parse(tail: &str, harness: crate::agents::HarnessKind) -> Result<Pane, String> {
    use crate::fleet::contract::pane::{CodexStatusKind, LineKind, PaneOutput};
    let text = match crate::fleet::contract::pane::output(tail) {
        PaneOutput::Text(text) => text,
        PaneOutput::Error(error) => return Err(format!("herdr_read_error code={}", error.code)),
    };
    let facts = crate::fleet::contract::pane::facts(text, harness).map_err(|violation| {
        format!(
            "contract_violation source={} rule={} sample={:?}",
            violation.source, violation.rule, violation.sample
        )
    })?;
    let codex = facts.codex_status.as_ref();
    let claude = facts.claude_spinner.as_ref();
    let waiting_terminal =
        codex.is_some_and(|status| status.kind == CodexStatusKind::WaitingTerminal);
    let background_work = waiting_terminal
        || facts.background_tasks.is_some_and(|count| count > 0)
        || facts.background_rows > 0
        || claude.is_some_and(|spinner| spinner.still_running.is_some_and(|count| count > 0));
    let waiting = waiting_terminal
        || background_work
        || claude.is_some_and(|spinner| spinner.text.starts_with("Waiting for "));
    let working_secs = codex
        .map(|status| status.elapsed_secs)
        .or_else(|| claude.filter(|spinner| spinner.active).map(|_| 0));
    Ok(Pane {
        background_work,
        execution_output: codex.is_some() || claude.is_some_and(|spinner| spinner.active),
        prompt: facts
            .region
            .iter()
            .any(|line| line.kind == LineKind::Prompt),
        working_secs,
        waiting,
        dialog: facts.dialog,
        wait_secs: waiting_terminal
            .then(|| codex.map(|status| status.elapsed_secs))
            .flatten(),
        ..Pane::default()
    })
}

#[cfg(test)]
mod lock_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-24", "FR-053-AC-3")]
    fn remote_control_setup_does_not_supply_idle_or_worker_evidence() {
        let pane = parse(
            include_str!("../../../tests/fixtures/contracts/herdr_pane/claude-2.1.187/remote-control-setup.txt"),
            crate::agents::HarnessKind::Claude,
        ).unwrap();
        assert_eq!(pane.dialog.as_deref(), Some("Choose [1/2] (default: 1):"));
        assert!(!pane.prompt);
        assert!(!pane.execution_output);
        assert!(!pane.background_work);
        assert!(!pane.waiting);
        assert_eq!(pane.working_secs, None);
    }

    #[test]
    #[trace("FR-034-AC-24", "FR-053-AC-3")]
    fn contract_dialog_is_preserved_as_pane_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Store::open(&dir.path().join("activity.sqlite3")).unwrap();
        let pane = db
            .observe(
                "host:team:lane",
                "Would you like to run the following command?\n› 1. Yes, proceed\n  2. No",
                crate::agents::HarnessKind::Codex,
                1,
            )
            .unwrap();
        assert_eq!(
            pane.dialog.as_deref(),
            Some("Would you like to run the following command?")
        );
    }

    #[test]
    #[trace("FR-034-AC-24", "FR-053-AC-3")]
    fn status_survives_tip_line_and_json_looking_plain_text() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Store::open(&dir.path().join("activity.sqlite3")).unwrap();
        let waiting = db
            .observe(
                "host:team:lane",
                "• Waiting for background terminal (14h 17m 0s • esc to interrupt) · 2 background terminals running · /ps to view · /stop to close\n└ Tip: a harmless footer tip\n›\nGPT-5 · /tmp\n? for shortcuts",
                crate::agents::HarnessKind::Codex,
                1,
            )
            .unwrap();
        assert!(waiting.waiting);
        assert!(waiting.background_work);
        assert_eq!(waiting.wait_secs, Some(51_420));

        let json_text = db
            .observe(
                "host:team:player",
                "{\"ordinary\":\"plain terminal text\"}\n›\nGPT-5 · /tmp\n? for shortcuts",
                crate::agents::HarnessKind::Codex,
                2,
            )
            .unwrap();
        assert!(json_text.prompt);
        assert_eq!(json_text.dialog, None);
    }

    #[test]
    #[trace("FR-034-AC-24", "FR-034-AC-26")]
    fn simultaneous_host_observations_wait_for_writer_instead_of_failing_lock_upgrade() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("activity.sqlite3");
        let db = Store::open(&path).unwrap();
        let ready = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            let tasks = (0..4)
                .map(|host| {
                    let path = &path;
                    let ready = &ready;
                    scope.spawn(move || {
                        let mut store = Store::open(path).unwrap();
                        ready.wait();
                        for now in 1..=10 {
                            let pane = store
                                .observe(
                                    &format!("host-{host}:team:lane"),
                                    "›",
                                    crate::agents::HarnessKind::Codex,
                                    now,
                                )
                                .unwrap();
                            assert_eq!(pane.stale, (now > 1).then_some(true));
                        }
                    })
                })
                .collect::<Vec<_>>();
            for task in tasks {
                task.join().unwrap();
            }
        });
        let count: i64 =
            db.0.query_row("SELECT COUNT(*) FROM pane_poll", [], |row| row.get(0))
                .unwrap();
        assert_eq!(count, 4);
    }

    #[test]
    #[trace("FR-034-AC-24")]
    fn expired_persistence_deadline_does_not_write_a_poll() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Store::open(&dir.path().join("activity.sqlite3")).unwrap();
        assert!(
            db.observe_before(
                "host-a:team:lane",
                "›",
                crate::agents::HarnessKind::Codex,
                1,
                std::time::Instant::now()
            )
            .unwrap_err()
            .contains("deadline")
        );
        let count: i64 =
            db.0.query_row("SELECT COUNT(*) FROM pane_poll", [], |row| row.get(0))
                .unwrap();
        assert_eq!(count, 0);
    }
}
