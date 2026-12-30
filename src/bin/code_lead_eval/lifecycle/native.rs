// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::{Component, Path, PathBuf};

use chrono::DateTime;
use serde_json::Value;

#[derive(Default)]
pub(super) struct Native {
    pub(super) first_ms: i64,
    pub(super) last_ms: i64,
    pub(super) settings: Vec<Setting>,
    pub(super) approvals: Vec<i64>,
    pub(super) uncertain_turns: Vec<i64>,
    pub(super) hooks: Vec<Text>,
    pub(super) inputs: Vec<Text>,
    pub(super) turns: Vec<Turn>,
    pub(super) activity: Vec<(i64, i64)>,
    pub(super) work: Vec<Work>,
}

pub(super) struct Setting {
    pub(super) at_ms: i64,
    pub(super) full_access: bool,
}

pub(super) struct Text {
    pub(super) at_ms: i64,
    pub(super) value: String,
}

pub(super) struct Turn {
    pub(super) id: String,
    pub(super) start: i64,
    pub(super) end: Option<i64>,
    pub(super) completed: bool,
    pub(super) final_message: Option<Text>,
}

pub(super) struct Work {
    pub(super) at_ms: i64,
    pub(super) turn: String,
    pub(super) paths: Vec<PathBuf>,
}

impl Native {
    pub(super) fn read(source: &str, session: &str) -> Result<Self, String> {
        let mut result = Self::default();
        let mut last_ordinal = None::<u64>;
        let mut cursor = None::<usize>;
        for (index, line) in source.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let row: Value = serde_json::from_str(line)
                .map_err(|_| format!("invalid native rollout record on line {}", index + 1))?;
            let ordinal = row["ordinal"]
                .as_u64()
                .ok_or("native rollout has no record ordinal")?;
            let at_ms = row["timestamp"]
                .as_str()
                .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
                .map(|time| time.timestamp_millis())
                .ok_or("native rollout has no valid timestamp")?;
            if let Some(last) = last_ordinal {
                if last.checked_add(1) != Some(ordinal) || at_ms < result.last_ms {
                    return Err("native rollout has a gap or reordered record".into());
                }
            } else if row["type"] != "session_meta" || ordinal != 0 {
                return Err("native rollout needs its complete session header".into());
            } else {
                result.first_ms = at_ms;
            }
            last_ordinal = Some(ordinal);
            result.last_ms = at_ms;
            let payload = &row["payload"];
            match row["type"].as_str() {
                Some("session_meta") if payload["id"] != session => {
                    return Err("rollout belongs to another native session".into());
                }
                Some("event_msg") => result.observe(payload, session, at_ms, &mut cursor)?,
                Some("token_usage_record")
                    if payload["thread_id"] == session && cursor.is_some() =>
                {
                    result.activity.push((at_ms, at_ms));
                }
                _ => {}
            }
        }
        if last_ordinal.is_none() {
            return Err("native rollout is empty".into());
        }
        Ok(result)
    }

    fn observe(
        &mut self,
        payload: &Value,
        session: &str,
        at_ms: i64,
        cursor: &mut Option<usize>,
    ) -> Result<(), String> {
        match payload["type"].as_str() {
            Some("task_started" | "turn_started") => {
                let id = payload["turn_id"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .ok_or("native turn identity is unavailable")?;
                if payload["root_turn_id"] != id {
                    return Err("native turn opens without its root identity".into());
                }
                if cursor.is_some() || self.turns.iter().any(|turn| turn.id == id) {
                    self.uncertain_turns.push(at_ms);
                }
                self.turns.push(Turn {
                    id: id.into(),
                    start: at_ms,
                    end: None,
                    completed: false,
                    final_message: None,
                });
                *cursor = Some(self.turns.len() - 1);
            }
            Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled") => {
                if let Some(turn) = cursor
                    .take()
                    .and_then(|index| self.turns.get_mut(index))
                    .filter(|turn| payload["turn_id"] == turn.id)
                {
                    turn.end = Some(at_ms);
                    turn.completed = matches!(
                        payload["type"].as_str(),
                        Some("task_complete" | "turn_complete")
                    );
                } else {
                    self.uncertain_turns.push(at_ms);
                }
            }
            Some("thread_settings_applied") if payload["thread_id"] == session => {
                let settings = &payload["thread_settings"];
                self.settings.push(Setting {
                    at_ms,
                    full_access: settings["approval_policy"] == "never"
                        && settings["permission_profile"]["type"] == "disabled",
                });
            }
            Some(
                "exec_approval_request" | "apply_patch_approval_request" | "request_permissions",
            ) => {
                self.approvals.push(at_ms);
            }
            Some("item_completed") if payload["thread_id"] == session => {
                if let Some(index) = *cursor
                    && self.turns[index].id == payload["turn_id"]
                {
                    self.item(
                        index,
                        &payload["item"],
                        payload["started_at_ms"].as_i64(),
                        at_ms,
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn item(
        &mut self,
        index: usize,
        item: &Value,
        started: Option<i64>,
        at_ms: i64,
    ) -> Result<(), String> {
        match item["type"].as_str() {
            Some("UserMessage") => self.inputs.push(Text {
                at_ms,
                value: text(item)?,
            }),
            Some("HookPrompt") => {
                let fragments = item["fragments"]
                    .as_array()
                    .ok_or("native hook event has no fragments")?;
                for part in fragments {
                    self.hooks.push(Text {
                        at_ms,
                        value: part["hookRunId"]
                            .as_str()
                            .ok_or("native hook has no run ID")?
                            .into(),
                    });
                    let text = part["text"]
                        .as_str()
                        .ok_or("native hook fragment has no text")?;
                    if text.contains("[ix-relay] from ") {
                        self.inputs.push(Text {
                            at_ms,
                            value: text.into(),
                        });
                    }
                }
            }
            Some("AgentMessage") => {
                let text = text(item)?;
                self.activity.push((at_ms, at_ms));
                if item["phase"] == "final_answer" {
                    self.turns[index].final_message = Some(Text { at_ms, value: text });
                }
            }
            Some("CommandExecution" | "FileChange") => {
                let turn = &self.turns[index];
                let start = started
                    .filter(|start| (turn.start..=at_ms).contains(start))
                    .unwrap_or(at_ms);
                self.activity.push((start, at_ms));
                if item["status"] == "completed" {
                    let paths = work_paths(item);
                    if !paths.is_empty() {
                        self.work.push(Work {
                            at_ms,
                            turn: turn.id.clone(),
                            paths,
                        });
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn text(item: &Value) -> Result<String, String> {
    let parts = item["content"]
        .as_array()
        .ok_or("native message content is unavailable")?;
    Ok(parts
        .iter()
        .filter_map(|part| part["text"].as_str())
        .collect::<String>())
}

fn work_paths(item: &Value) -> Vec<PathBuf> {
    if item["type"] == "FileChange" {
        return item["changes"]
            .as_object()
            .into_iter()
            .flat_map(|paths| paths.keys())
            .map(PathBuf::from)
            .collect();
    }
    if item["exit_code"] != 0 {
        return Vec::new();
    }
    let cwd = item["cwd"].as_str().and_then(|cwd| {
        if cwd.starts_with("file:") {
            reqwest::Url::parse(cwd).ok()?.to_file_path().ok()
        } else {
            Some(PathBuf::from(cwd))
        }
    });
    let Some(cwd) = cwd.filter(|cwd| safe_absolute(cwd)) else {
        return Vec::new();
    };
    item["parsed_cmd"]
        .as_array()
        .and_then(|commands| {
            commands
                .iter()
                .map(|cmd| {
                    if !matches!(cmd["type"].as_str(), Some("read" | "search" | "list_files")) {
                        return None;
                    }
                    cmd["path"]
                        .as_str()
                        .filter(|path| !path.is_empty())
                        .map(|path| cwd.join(path))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn safe_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && !path.components().any(|part| part == Component::ParentDir)
}
