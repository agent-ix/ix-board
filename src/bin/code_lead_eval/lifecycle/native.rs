// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

use chrono::DateTime;
use ix_trace_rs::implements;
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct Native {
    pub(crate) first_ms: i64,
    pub(crate) last_ms: i64,
    pub(super) settings: Vec<Setting>,
    pub(super) approvals: Vec<i64>,
    pub(super) uncertain_turns: Vec<i64>,
    pub(super) uncertain_handoff_inputs: Vec<i64>,
    pub(super) hooks: Vec<Text>,
    pub(super) inputs: Vec<Text>,
    pub(super) turns: Vec<Turn>,
    pub(super) activity: Vec<i64>,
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
    pub(super) root_completion: bool,
    pub(super) final_message: Option<Text>,
    pub(super) work: Vec<Work>,
    pub(super) dispatch: Vec<Work>,
    pub(super) terminal_tracker_updates: Vec<(i64, String)>,
    handoff_inputs: Vec<(Text, bool)>,
    bootstrap_work_items: usize,
    launcher_probe: Option<LauncherProbe>,
    launcher_response: bool,
}

struct LauncherProbe {
    command: Text,
    run_root: PathBuf,
}

pub(crate) struct CompletedTurn<'a> {
    pub(crate) start_ms: i64,
    pub(crate) final_ms: i64,
    pub(crate) end_ms: i64,
    pub(crate) assistant: &'a str,
}

pub(super) struct Work {
    pub(super) at_ms: i64,
    pub(super) item: Value,
}

impl Native {
    pub(super) fn read(source: &str, session: &str) -> Result<Self, String> {
        Self::read_records(source.lines().map(Ok), session, i64::MIN)
    }

    /// Stream the original verified rollout, checking every complete record in order.
    pub(crate) fn read_file(path: &Path, session: &str, retain_from: i64) -> Result<Self, String> {
        const MAX_RECORD_BYTES: u64 = 32 * 1024 * 1024;
        let file = File::open(path).map_err(|_| "verified native rollout could not be opened")?;
        let before = file
            .metadata()
            .map_err(|_| "verified native rollout metadata is unavailable")?;
        if !before.is_file() {
            return Err("verified native rollout is not a regular file".into());
        }
        let mut reader = BufReader::new(file.take(before.len()));
        let deadline = Instant::now() + Duration::from_secs(60);
        let rows = std::iter::from_fn(|| {
            if Instant::now() >= deadline {
                return Some(Err(
                    "verified native rollout stream exceeded its 60-second read bound".into(),
                ));
            }
            let mut line = String::new();
            match (&mut reader)
                .take(MAX_RECORD_BYTES + 1)
                .read_line(&mut line)
            {
                Ok(0) => None,
                Ok(size) if size as u64 > MAX_RECORD_BYTES => {
                    Some(Err("native rollout record exceeds its read bound".into()))
                }
                Ok(_) if !line.ends_with('\n') => None, // The live writer can be appending this record.
                Ok(_) => Some(Ok(line)),
                Err(_) => Some(Err("native rollout stream is unreadable".into())),
            }
        });
        let native = Self::read_records(rows, session, retain_from)?;
        let after = fs::metadata(path)
            .map_err(|_| "verified native rollout disappeared during streaming")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (before.dev(), before.ino()) != (after.dev(), after.ino()) {
                return Err("verified native rollout was replaced during streaming".into());
            }
        }
        if after.len() < before.len() {
            return Err("verified native rollout was truncated during streaming".into());
        }
        Ok(native)
    }

    pub(crate) fn work_items(&self) -> impl Iterator<Item = (i64, &Value)> {
        self.turns
            .iter()
            .flat_map(|turn| turn.work.iter().map(|work| (work.at_ms, &work.item)))
    }

    /// A native user input can appear in both projections. Match the occurrences
    /// one for one in the same turn, preserving additional inputs in either.
    pub(super) fn handoff_inputs(&self, lane: &str) -> Vec<&Text> {
        let mut inputs = Vec::new();
        let workspace = lane.split(':').nth(1);
        for (index, turn) in self.turns.iter().enumerate() {
            if index == 0
                && turn.completed
                && turn.root_completion
                && turn.launcher_response
                && turn.bootstrap_work_items == 1
                && turn.handoff_inputs.len() == 1
                && turn.dispatch.is_empty()
                && turn.launcher_probe.as_ref().is_some_and(|probe| {
                    probe.run_root.file_name().and_then(|name| name.to_str()) == workspace
                })
            {
                continue;
            }
            let mut response = std::collections::BTreeMap::new();
            for (text, is_response) in &turn.handoff_inputs {
                if *is_response {
                    *response.entry(text.value.as_str()).or_insert(0) += 1;
                }
            }
            inputs.extend(
                turn.handoff_inputs
                    .iter()
                    .filter_map(|(text, is_response)| {
                        if !is_response
                            && let Some(copies) = response.get_mut(text.value.as_str())
                            && *copies > 0
                        {
                            *copies -= 1;
                            None
                        } else {
                            Some(text)
                        }
                    }),
            );
        }
        inputs
    }

    /// Return millisecond evidence for the latest closed root turn.
    pub(crate) fn completed_root_turn(&self, id: &str) -> Option<CompletedTurn<'_>> {
        let turn = self.turns.last()?;
        let end_ms = turn.end?;
        let final_message = turn.final_message.as_ref()?;
        if turn.id != id
            || !turn.completed
            || !turn.root_completion
            || !(turn.start..=end_ms).contains(&final_message.at_ms)
            || self
                .uncertain_turns
                .iter()
                .any(|time| (turn.start..=end_ms).contains(time))
        {
            return None;
        }
        Some(CompletedTurn {
            start_ms: turn.start,
            final_ms: final_message.at_ms,
            end_ms,
            assistant: &final_message.value,
        })
    }

    fn read_records(
        source: impl IntoIterator<Item = Result<impl AsRef<str>, String>>,
        session: &str,
        retain_from: i64,
    ) -> Result<Self, String> {
        let mut result = Self::default();
        let mut last_ordinal = None::<u64>;
        let mut cursor = None::<usize>;
        for (index, line) in source.into_iter().enumerate() {
            let line = line?;
            let line = line.as_ref();
            if line.trim().is_empty() {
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
                Some("event_msg") => {
                    result.observe(payload, session, at_ms, at_ms >= retain_from, &mut cursor)?
                }
                Some("response_item")
                    if at_ms >= retain_from
                        && payload["type"] == "message"
                        && payload["role"] == "user" =>
                {
                    result.observe_user_response(payload, at_ms, cursor);
                }
                Some("response_item")
                    if at_ms >= retain_from
                        && (payload["type"] == "function_call_output"
                            || payload["type"] == "function_call"
                                && payload["name"] == "spawn_agent") =>
                {
                    let turn_id = payload["turn_id"].as_str().or_else(|| {
                        payload["internal_chat_message_metadata_passthrough"]["turn_id"].as_str()
                    });
                    if let Some(index) =
                        cursor.filter(|index| turn_id == Some(result.turns[*index].id.as_str()))
                    {
                        result.turns[index].dispatch.push(Work {
                            at_ms,
                            item: payload.clone(),
                        });
                    }
                }
                Some("token_usage_record")
                    if payload["thread_id"] == session
                        && cursor.is_some()
                        && at_ms >= retain_from =>
                {
                    result.activity.push(at_ms);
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
        retain: bool,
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
                    root_completion: false,
                    final_message: None,
                    work: Vec::new(),
                    dispatch: Vec::new(),
                    terminal_tracker_updates: Vec::new(),
                    handoff_inputs: Vec::new(),
                    bootstrap_work_items: 0,
                    launcher_probe: None,
                    launcher_response: false,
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
                    turn.root_completion = payload["root_turn_id"] == turn.id;
                } else {
                    self.uncertain_turns.push(at_ms);
                }
            }
            Some("thread_settings_applied") if payload["thread_id"] == session && retain => {
                let settings = &payload["thread_settings"];
                self.settings.push(Setting {
                    at_ms,
                    full_access: settings["approval_policy"] == "never"
                        && settings["permission_profile"]["type"] == "disabled",
                });
            }
            Some(
                "exec_approval_request" | "apply_patch_approval_request" | "request_permissions",
            ) if retain => {
                self.approvals.push(at_ms);
            }
            Some("item_completed") if payload["thread_id"] == session && retain => {
                if let Some(index) = *cursor
                    && self.turns[index].id == payload["turn_id"]
                {
                    self.item(index, &payload["item"], at_ms)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn observe_user_response(&mut self, payload: &Value, at_ms: i64, cursor: Option<usize>) {
        let metadata = &payload["internal_chat_message_metadata_passthrough"];
        let mut value = String::new();
        let Some(parts) = payload["content"].as_array() else {
            self.uncertain_handoff_inputs.push(at_ms);
            return;
        };
        let kinds = metadata["content_item_kinds"].as_array();
        let provenance = metadata["content_item_metadata"].as_array();
        for (index, part) in parts.iter().enumerate() {
            let kind = kinds
                .and_then(|items| items.get(index))
                .and_then(Value::as_str);
            let source = provenance
                .and_then(|items| items.get(index))
                .map(|item| &item["provenance"]);
            if source.is_some_and(|source| {
                (source["type"] == "agents_md" && kind == Some("agents_md.instructions"))
                    || (source["type"] == "harness"
                        && source["hook"] == false
                        && kind == Some("environments.environment_context"))
                    || (source["type"] == "harness"
                        && source["hook"] == true
                        && part["text"]
                            .as_str()
                            .is_some_and(|text| !text.contains("[ix-relay] from ")))
            }) {
                continue;
            }
            let Some(text) = part["text"].as_str() else {
                self.uncertain_handoff_inputs.push(at_ms);
                continue;
            };
            value.push_str(text);
        }
        if !value.is_empty() {
            let turn = payload["turn_id"]
                .as_str()
                .or_else(|| metadata["turn_id"].as_str());
            if let Some(index) = cursor.filter(|index| turn == Some(self.turns[*index].id.as_str()))
            {
                let turn = &mut self.turns[index];
                turn.launcher_response |= index == 0
                    && turn.handoff_inputs.is_empty()
                    && turn.launcher_probe.as_ref().is_some_and(|probe| {
                        at_ms >= probe.command.at_ms
                            && launcher_response(payload, &probe.command.value)
                    });
                turn.handoff_inputs.push((Text { at_ms, value }, true));
            } else {
                self.uncertain_handoff_inputs.push(at_ms);
            }
        }
    }

    #[implements("FR-053-AC-6")]
    fn item(&mut self, index: usize, item: &Value, at_ms: i64) -> Result<(), String> {
        if index == 0
            && matches!(
                item["type"].as_str(),
                Some("CommandExecution" | "FileChange" | "AgentMessage")
            )
        {
            let turn = &mut self.turns[index];
            turn.bootstrap_work_items += 1;
            if item["type"] == "CommandExecution" && item["source"] == "user_shell" {
                turn.launcher_probe = launcher_probe(item, at_ms);
            }
        }
        match item["type"].as_str() {
            Some("UserMessage") => {
                let value = text(item)?;
                self.turns[index].handoff_inputs.push((
                    Text {
                        at_ms,
                        value: value.clone(),
                    },
                    false,
                ));
                self.inputs.push(Text { at_ms, value });
            }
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
                        self.turns[index].handoff_inputs.push((
                            Text {
                                at_ms,
                                value: text.into(),
                            },
                            false,
                        ));
                        self.inputs.push(Text {
                            at_ms,
                            value: text.into(),
                        });
                    }
                }
            }
            Some("AgentMessage") => {
                let text = text(item)?;
                self.activity.push(at_ms);
                if item["phase"] == "final_answer" {
                    self.turns[index].final_message = Some(Text { at_ms, value: text });
                }
            }
            Some("CommandExecution" | "FileChange") if item["status"] == "completed" => {
                if item["type"] == "CommandExecution"
                    && item["exit_code"] == 0
                    && matches!(
                        item["source"].as_str(),
                        Some("unified_exec_startup" | "unified_exec_interaction")
                    )
                    && let Some(output) = item["aggregated_output"].as_str()
                {
                    self.turns[index].terminal_tracker_updates.extend(
                        super::tracker_update::completed_tickets(&item["command"], output)
                            .into_iter()
                            .map(|ticket| (at_ms, ticket.to_owned())),
                    );
                }
                if item["type"] == "FileChange"
                    && item["changes"].as_object().is_some_and(|changes| {
                        changes.values().any(|change| {
                            ["unified_diff", "content"].iter().any(|key| {
                                change[key].as_str().is_some_and(|text| !text.is_empty())
                            })
                        })
                    })
                {
                    self.activity.push(at_ms);
                }
                if let Some(item) = retained_work(item) {
                    self.turns[index].work.push(Work { at_ms, item });
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn launcher_probe(item: &Value, at_ms: i64) -> Option<LauncherProbe> {
    if item["status"] != "completed" || item["exit_code"] != 0 || item["aggregated_output"] != "" {
        return None;
    }
    let [shell, flag, command] = item["command"].as_array()?.as_slice() else {
        return None;
    };
    if shell != "/bin/bash" || flag != "-lc" {
        return None;
    }
    let command = command.as_str()?;
    // The stock launcher resolves the configured Board and Relay paths and
    // publishes the readback by renaming the file in its one probe directory.
    let rest = command.strip_prefix(concat!(
        r#"umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- "$resolved") && "#,
        r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- "$relay_resolved") && [ "$relay_resolved" = '"#,
    ))?;
    let (link, rest) = rest.split_once(r#"' ] && [ "$relay_real" = '"#)?;
    let root = link.strip_suffix("/lead-home/.role-bin/agent-msg")?;
    if !safe_absolute(Path::new(root)) || root.chars().any(char::is_control) || root.contains('\'')
    {
        return None;
    }
    let (target, rest) = rest.split_once(
        r#"' ] && printf "%s\\n" "$CODEX_THREAD_ID" "$resolved" "$target" "$relay_resolved" "$relay_real" > '"#,
    )?;
    if target != format!("{root}/artifacts/agent-msg") {
        return None;
    }
    let (pending, rename) = rest.split_once("' && /usr/bin/mv -- '")?;
    let proof_dir = pending.strip_suffix("/pending")?;
    let nonce = proof_dir.strip_prefix(&format!("{root}/lead-home/.role-bin/launch-proof."))?;
    if nonce.len() != 8
        || !nonce.bytes().all(|byte| byte.is_ascii_alphanumeric())
        || rename != format!("{pending}' '{proof_dir}/readback'")
    {
        return None;
    }
    Some(LauncherProbe {
        command: Text {
            at_ms,
            value: command.into(),
        },
        run_root: PathBuf::from(root),
    })
}

fn launcher_response(payload: &Value, command: &str) -> bool {
    let metadata = &payload["internal_chat_message_metadata_passthrough"];
    if metadata["content_item_kinds"] != json!(["shell.user_command"])
        || metadata["content_item_metadata"]
            != json!([{"provenance":{"type":"harness","hook":false}}])
    {
        return false;
    }
    let Some([part]) = payload["content"].as_array().map(Vec::as_slice) else {
        return false;
    };
    part["type"] == "input_text"
        && part["text"]
            .as_str()
            .and_then(|text| {
                text.strip_prefix("<user_shell_command>\n<command>\n")?
                    .strip_suffix(" seconds\nOutput:\n\n</result>\n</user_shell_command>")?
                    .split_once("\n</command>\n<result>\nExit code: 0\nDuration: ")
            })
            .is_some_and(|(recorded, duration)| {
                recorded == command
                    && duration
                        .parse::<f64>()
                        .is_ok_and(|seconds| seconds.is_finite() && seconds >= 0.0)
            })
}

fn retained_work(item: &Value) -> Option<Value> {
    if item["type"] == "FileChange" {
        let changes: serde_json::Map<String, Value> = item["changes"]
            .as_object()?
            .iter()
            .map(|(path, change)| {
                let first = ["unified_diff", "content"]
                    .iter()
                    .find_map(|field| change[*field].as_str().and_then(|text| text.chars().next()));
                (
                    path.clone(),
                    json!({"content":first.map(|character| character.to_string())}),
                )
            })
            .collect();
        return Some(json!({"type":"FileChange","status":"completed","changes":changes}));
    }
    if item["exit_code"] != 0 {
        return None;
    }
    let args: Vec<_> = item["command"]
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    let words: Vec<_> = match args.as_slice() {
        [shell, "-lc" | "-c", instruction]
            if matches!(shell.rsplit('/').next(), Some("bash" | "sh" | "zsh")) =>
        {
            instruction.split_ascii_whitespace().collect()
        }
        _ => args,
    };
    let executable = words.first()?.rsplit('/').next()?.trim_matches('\'');
    let rest = words.get(1..)?;
    let output = item["aggregated_output"].as_str()?;
    let output = match (executable, rest) {
        ("ix-build", ["run", ..]) => output
            .lines()
            .filter(|line| line.trim_start().starts_with("result request="))
            .collect::<Vec<_>>()
            .join("\n"),
        ("git", ["worktree", "list", "--porcelain"] | ["remote", "get-url", "origin"])
        | ("gh", ["pr", "view", ..]) => output.to_owned(),
        (exe, ["lead", "check", ..] | ["issues", ..])
            if exe == "ix-board" || exe.starts_with("ix-board-") =>
        {
            output.to_owned()
        }
        _ => return None,
    };
    Some(
        json!({"type":"CommandExecution","status":"completed","command":item["command"],"cwd":item["cwd"],
        "exit_code":item["exit_code"],"aggregated_output":output}),
    )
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

pub(super) fn safe_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && !path.components().any(|part| part == Component::ParentDir)
}
