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
        title: &str,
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
        self.observe(lane, tail, title, harness, now)
    }

    #[implements("FR-034-AC-24", "FR-034-AC-26")]
    pub(super) fn observe(
        &mut self,
        lane: &str,
        tail: &str,
        title: &str,
        harness: crate::agents::HarnessKind,
        now: u64,
    ) -> Result<Pane, String> {
        let mut pane = parse(tail);
        pane.dialog = crate::fleet::contract::pane::facts(tail, harness)
            .ok()
            .and_then(|facts| facts.dialog);
        let title = parse(title);
        // Titles may warn about a stale claimed run or wait, but never verify execution.
        pane.waiting |= title.waiting;
        pane.wait_secs = pane.wait_secs.into_iter().chain(title.wait_secs).max();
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

fn duration(text: &str) -> Option<u64> {
    let mut total = 0_u64;
    let mut number = String::new();
    let mut found = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            number.push(c);
        } else if matches!(c, 'h' | 'm' | 's')
            && !number.is_empty()
            && chars.peek().is_none_or(|next| !next.is_alphabetic())
        {
            let n = number.parse::<u64>().ok()?;
            let multiplier = match c {
                'h' => 3600,
                'm' => 60,
                _ => 1,
            };
            total = total.checked_add(n.checked_mul(multiplier)?)?;
            number.clear();
            found = true;
        } else if !c.is_whitespace() {
            number.clear();
        }
    }
    found.then_some(total)
}

#[implements("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-31")]
pub(super) fn parse(tail: &str) -> Pane {
    // Queued input is user content displayed below the live footer, not a prompt.
    let tail = if tail.trim_end().ends_with("⇧← edit last queued message") {
        tail.rsplit_once("\nQueued follow-up inputs")
            .map_or(tail, |(current, _)| current)
    } else {
        tail
    };
    // Inspect the live footer, not historical claims quoted above it.
    let lines = tail.lines().rev().take(12).collect::<Vec<_>>();
    let footer = lines.iter().rev().copied().collect::<Vec<_>>().join("\n");
    // Read activity from one current line, past inert harness footer chrome.
    // Any later question, dialog or login text stops the search.
    let current = footer.lines().rev().map(str::trim).find(|line| {
        !line.is_empty()
            && !matches!(*line, "❯" | "›" | ">" | "? for shortcuts")
            && !line.starts_with("› Ask Codex to ")
            && !line.starts_with("› Find and fix a bug in ")
            && !line.starts_with("← for agents · ? for shortcuts")
            && !(line.starts_with("GPT-") && line.contains(" · "))
            && !(line.contains("% left") && line.contains(" · "))
            && *line != "Warning: reconnecting background stream"
    });
    let current_lower = current.unwrap_or("").to_lowercase();
    let mut fenced = false;
    let mut current_fenced = false;
    for line in tail.lines() {
        let line = line.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
        }
        if Some(line) == current {
            current_fenced = fenced;
        }
    }
    let working_secs = current
        .filter(|line| {
            !current_fenced
                && line.starts_with("• Working (")
                && line.ends_with("esc to interrupt)")
        })
        .and_then(|line| {
            line.split_once("Working (")
                .and_then(|(_, timer)| duration(timer.split(')').next().unwrap_or(timer)))
        });
    let background = background_footer(tail);
    let terminal_line = current.and_then(|line| {
        if line.starts_with("└ ") {
            // Only the command immediately attached to this live status counts.
            // A fence, prompt or intervening result ends the association.
            footer
                .lines()
                .rev()
                .map(str::trim)
                .skip_while(|candidate| *candidate != line)
                .skip(1)
                .find(|candidate| !candidate.is_empty())
        } else {
            Some(line)
        }
    });
    let codex_terminal = !current_fenced
        && terminal_line.is_some_and(|line| {
            line.starts_with("• Waiting for background terminal (")
                && line.contains("esc to interrupt)")
                && line.contains("background terminal running · /ps to view · /stop to close")
        });
    let waiting = background
        || codex_terminal
        || current_lower.starts_with("waiting on")
        || current_lower.starts_with("waiting for")
        || current_lower.starts_with("wait_agent");
    let execution_output = working_secs.is_some() || waiting;
    let prompt = lines.iter().any(|line| {
        matches!(line.trim(), ">" | "❯" | "›")
            || line.trim_start().starts_with("❯ ")
            || line.trim_start().starts_with("› ")
    });
    Pane {
        background_work: background || codex_terminal,
        execution_output,
        prompt: (prompt || background) && working_secs.is_none(),
        working_secs,
        waiting,
        wait_secs: if waiting {
            duration(&current_lower)
        } else {
            None
        },
        ..Pane::default()
    }
}

#[implements("FR-034-AC-24", "FR-034-AC-25")]
fn background_footer(tail: &str) -> bool {
    let mut fence = None;
    let mut below_prompt = false;
    let mut background = false;
    for line in tail.lines().map(str::trim) {
        if let Some(marker @ ('`' | '~')) = line.chars().next() {
            let length = line.chars().take_while(|c| *c == marker).count();
            if length >= 3 {
                match fence {
                    None => fence = Some((marker, length)),
                    Some((open_marker, open_length))
                        if marker == open_marker
                            && length >= open_length
                            && line.chars().skip(length).all(char::is_whitespace) =>
                    {
                        fence = None;
                    }
                    Some(_) => {}
                }
                continue;
            }
        }
        if fence.is_some() {
            continue;
        }
        if matches!(line, "❯" | "›" | ">")
            || line.starts_with("❯ ")
            || line.starts_with("› ")
            || line.starts_with("> ")
        {
            // A later prompt ends the previous footer, including its controls.
            below_prompt = matches!(line, "❯" | "›" | ">");
            background = false;
            continue;
        }
        if below_prompt {
            background |= background_control(line);
        }
    }
    background
}

#[implements("FR-034-AC-24", "FR-034-AC-25")]
fn background_control(line: &str) -> bool {
    if let Some(row) = line.strip_prefix("◯ ") {
        return row
            .split_once("  waiting on ")
            .is_some_and(|(agent, work)| !agent.trim().is_empty() && !work.trim().is_empty());
    }
    if line.starts_with("general-purpose waiting on ") && line.contains("shell") {
        return true;
    }
    let Some(controls) = line.strip_suffix(" · ↓ to manage") else {
        return false;
    };
    let count = controls.rsplit(" · ").next().unwrap_or(controls);
    let words = count.split_whitespace().collect::<Vec<_>>();
    let positive = |number: &str| number.parse::<u32>().is_ok_and(|n| n > 0);
    match words.as_slice() {
        [number, "shell" | "shells" | "monitor" | "monitors"] => positive(number),
        [
            number,
            "shell," | "shells,",
            monitors,
            "monitor" | "monitors",
        ] => positive(number) || positive(monitors),
        [number, "background", "task" | "tasks"] => positive(number),
        [
            number,
            "background",
            "task," | "tasks,",
            monitors,
            "monitor" | "monitors",
        ] => positive(number) || positive(monitors),
        _ => false,
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-24", "FR-053-AC-3")]
    fn contract_dialog_is_preserved_as_pane_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Store::open(&dir.path().join("activity.sqlite3")).unwrap();
        let pane = db
            .observe(
                "host:team:lane",
                "Would you like to run the following command?\n› 1. Yes, proceed\n  2. No",
                "",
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
                                    "> ready",
                                    "",
                                    crate::agents::HarnessKind::Other,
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
                "> ready",
                "",
                crate::agents::HarnessKind::Other,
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
