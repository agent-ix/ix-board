// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Streaming harness adapters. Only bounded lifecycle facts survive a record.

use super::lifecycle::{
    AgentId, EvidenceSource, Lifecycle, PendingCall, ToolDirectoryGeneration, WorkerRole,
    WorkerState,
};
use ix_trace_rs::implements;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Coding-agent harnesses with a transcript adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HarnessKind {
    /// Claude Code.
    Claude,
    /// Codex CLI.
    Codex,
    /// An injected adapter.
    Other,
}
impl HarnessKind {
    /// Name reported in evidence.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Other => "other",
        }
    }
}

/// Translates structured records into the shared lifecycle contract.
pub trait Harness: Sync {
    /// Harness represented by this adapter.
    fn kind(&self) -> HarnessKind;
    /// Applies one record without retaining prompts, instructions or tool result text.
    fn observe_record(&self, record: &Value, state: &mut Lifecycle);
    /// Evidence provenance.
    fn evidence_source(&self) -> EvidenceSource;
    /// Extracts the latest assistant message from a bounded transcript sample.
    fn last_assistant_message(&self, tail: &str) -> Option<String> {
        let mut state = Lifecycle::default();
        for line in tail.lines() {
            if let Ok(record) = serde_json::from_str(line) {
                self.observe_record(&record, &mut state);
            }
        }
        state.assistant
    }
}
struct Claude;
struct Codex {
    governed_children: bool,
}
static CLAUDE: Claude = Claude;
static CODEX: Codex = Codex {
    governed_children: false,
};
static GOVERNED_CODEX: Codex = Codex {
    governed_children: true,
};

pub(super) fn governed_codex() -> &'static dyn Harness {
    &GOVERNED_CODEX
}
/// Registered filesystem adapter, if this harness is supported.
pub fn adapter_for(name: &str) -> Option<&'static dyn Harness> {
    match name {
        "claude" => Some(&CLAUDE),
        "codex" => Some(&CODEX),
        _ => None,
    }
}

pub(super) fn record_time(record: &Value) -> Option<u64> {
    u64::try_from(
        chrono::DateTime::parse_from_rfc3339(record["timestamp"].as_str()?)
            .ok()?
            .timestamp(),
    )
    .ok()
}
fn activity(state: &mut Lifecycle, at: Option<u64>) {
    state.last_activity_at = state.last_activity_at.into_iter().chain(at).max();
}

#[implements("FR-057-AC-12")]
fn tool_directory(state: &mut Lifecycle, value: &Value, at: Option<u64>) {
    let Some(cwd) = value.as_str().filter(|_| state.tool_directories.len() <= 4) else {
        return;
    };
    // Codex CommandExecution receipts use file URLs. Never resolve remote
    // authorities or normalize an invalid location into a usable binding.
    let path = if cwd.len() > 4096 {
        None
    } else if cwd.starts_with("file:") {
        reqwest::Url::parse(cwd)
            .ok()
            .filter(|url| {
                url.host_str().is_none() && url.query().is_none() && url.fragment().is_none()
            })
            .and_then(|url| url.to_file_path().ok())
            .and_then(|path| path.into_os_string().into_string().ok())
    } else {
        std::path::Path::new(cwd)
            .is_absolute()
            .then(|| cwd.to_owned())
    };
    // A malformed location makes attribution fail closed for this generation.
    let path = path.unwrap_or_default();
    state.tool_directories.insert(path.clone());
    if let Some(at) = at {
        state
            .tool_directory_times
            .entry(path)
            .and_modify(|old| *old = (*old).max(at))
            .or_insert(at);
    }
}

const MAX_TOOL_DIRECTORY_GENERATIONS: usize = 128;

fn begin_codex_generation(state: &mut Lifecycle, at: Option<u64>) {
    if !state.tool_directories.is_empty() {
        if state.tool_directory_history.len() < MAX_TOOL_DIRECTORY_GENERATIONS {
            state.tool_directory_history.push(ToolDirectoryGeneration {
                directories: std::mem::take(&mut state.tool_directories),
                directory_times: std::mem::take(&mut state.tool_directory_times),
            });
        } else {
            state.tool_directory_history.clear();
            state.tool_directory_history_overflowed = true;
        }
    }
    state.tool_directories.clear();
    state.tool_directory_times.clear();
    state.execution_started_at = at;
}

#[implements("FR-018-AC-20", "FR-034-AC-33", "FR-053-AC-6")]
fn claude_turn_is_open(state: &Lifecycle) -> bool {
    state.execution_started_at.is_some() && state.execution_ended_at.is_none()
}

#[implements("FR-018-AC-20")]
fn claude_assignment(record: &Value) -> bool {
    if record["isMeta"] == true || record["isCompactSummary"] == true {
        return false;
    }
    let contains_assignment_text = |text: &str| {
        !text.starts_with("[Request interrupted by user")
            && !text.contains("<agent-message")
            && !text.contains("<task-notification")
    };
    match &record["message"]["content"] {
        Value::String(text) => contains_assignment_text(text),
        Value::Array(blocks) => blocks.iter().any(|block| {
            block["type"] == "text" && block["text"].as_str().is_some_and(contains_assignment_text)
        }),
        _ => false,
    }
}
fn text_blocks(value: &Value, kind: &str) -> String {
    if let Some(text) = value.as_str() {
        return text.chars().take(4096).collect();
    }
    let mut text = String::new();
    for block in value.as_array().into_iter().flatten() {
        if block["type"] == kind
            && let Some(part) = block["text"].as_str()
        {
            let remaining = 4096usize.saturating_sub(text.chars().count());
            text.extend(part.chars().take(remaining));
        }
    }
    text
}
fn assistant(state: &mut Lifecycle, text: String, at: Option<u64>) {
    if !text.trim().is_empty() {
        state.assistant = Some(text);
        state.assistant_at = at;
    }
}
fn clear_assistant(state: &mut Lifecycle) {
    state.assistant = None;
    state.assistant_at = None;
}
fn insert_child(state: &mut Lifecycle, id: &str) {
    if id.len() > 512 || state.expected_children.len() >= 1024 {
        state.issue("child_state_limit");
    } else {
        state.expected_children.insert(id.into());
    }
}

impl Harness for Claude {
    fn kind(&self) -> HarnessKind {
        HarnessKind::Claude
    }
    fn evidence_source(&self) -> EvidenceSource {
        EvidenceSource::Claude
    }
    #[implements(
        "FR-018-AC-20",
        "FR-034-AC-33",
        "FR-034-AC-35",
        "FR-053-AC-6",
        "FR-057-AC-12"
    )]
    fn observe_record(&self, record: &Value, state: &mut Lifecycle) {
        let at = record_time(record);
        if let Some(id) = bounded_string(&record["agentId"]) {
            if state
                .record_agent_id
                .as_ref()
                .is_some_and(|old| old.0 != id)
            {
                state.issue("child_record_identity_conflict");
            }
            state.record_agent_id = Some(AgentId(id));
        }
        if let Some(id) = bounded_string(&record["sessionId"]) {
            if state
                .root_session_id
                .as_ref()
                .is_some_and(|old| old.0 != id)
            {
                state.issue("child_root_identity_conflict");
            }
            state.root_session_id = Some(AgentId(id));
        }

        match record["type"].as_str() {
            Some("user") if crate::fleet::contract::transcript::is_interrupt(record) => {
                state.pending_execution_started_at = None;
                state.transition(WorkerState::Stopped, at);
                activity(state, at);
            }
            Some("user") => {
                if crate::fleet::contract::transcript::is_typed_prompt(record)
                    && !claude_turn_is_open(state)
                {
                    state.pending_execution_started_at = None;
                    if claude_assignment(record) {
                        state.tool_directories.clear();
                        state.tool_directory_times.clear();
                        state.assignment_starts = state.assignment_starts.saturating_add(1);
                    }
                    state.execution_started_at = at;
                    state.transition(WorkerState::Running, at);
                    activity(state, at);
                    clear_assistant(state);
                } else if !claude_turn_is_open(state)
                    && state.pending_execution_started_at.is_none()
                    && crate::fleet::contract::transcript::is_pending_opener(record)
                {
                    state.pending_execution_started_at = at;
                }
                // Structured launch receipts are authoritative; arbitrary tool text is not.
                let receipt = &record["toolUseResult"];
                if receipt["status"] == "async_launched"
                    && let Some(id) = receipt["agentId"].as_str()
                {
                    insert_child(state, id);
                }
                for block in record["message"]["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|block| block["type"] == "tool_result")
                {
                    if let Some(id) = block["tool_use_id"].as_str() {
                        state.calls.remove(id);
                    }
                }
            }
            Some("assistant") => {
                if !claude_turn_is_open(state) {
                    let started_at = state.pending_execution_started_at.take().or(at);
                    state.execution_started_at = started_at;
                    state.transition(WorkerState::Running, started_at);
                }
                activity(state, at);
                assistant(
                    state,
                    text_blocks(&record["message"]["content"], "text"),
                    at,
                );
                for block in record["message"]["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if block["type"] == "tool_use" {
                        tool_directory(state, &record["cwd"], at);
                        clear_assistant(state);
                        if let (Some(id), Some(name)) =
                            (block["id"].as_str(), block["name"].as_str())
                        {
                            if state.calls.len() >= 1024 {
                                state.issue("pending_call_limit");
                            } else {
                                state.calls.insert(
                                    id.to_owned(),
                                    PendingCall {
                                        name: name.to_owned(),
                                        target: block["input"]["target"]
                                            .as_str()
                                            .map(str::to_owned),
                                        generation: state.generation.clone(),
                                        at,
                                    },
                                );
                            }
                        } else {
                            state.issue("call_identity_missing");
                        }
                        if block["name"] == "TaskOutput" {
                            state.transition(WorkerState::Waiting, at);
                        }
                    }
                }
            }
            Some("system") if record["subtype"] == "turn_duration" => {
                // A lead turn ended, but this does not complete a worker assignment.
                activity(state, at);
                state.pending_execution_started_at = None;
                state.execution_ended_at = at;
            }
            _ => {}
        }
    }
}

impl Harness for Codex {
    fn kind(&self) -> HarnessKind {
        HarnessKind::Codex
    }
    fn evidence_source(&self) -> EvidenceSource {
        EvidenceSource::Codex
    }
    #[implements(
        "FR-018-AC-20",
        "FR-018-AC-31",
        "FR-057-AC-12",
        "FR-034-AC-25",
        "FR-034-AC-33",
        "FR-034-AC-35"
    )]
    fn observe_record(&self, record: &Value, state: &mut Lifecycle) {
        let at = record_time(record);
        let p = &record["payload"];
        // A forked rollout copies the parent's history (compacted window, tool calls, the
        // parent's own turn close) ahead of the child's first turn. Those records are the
        // parent's lifecycle, not this thread's.
        if state.awaiting_own_start
            && !matches!(
                (record["type"].as_str(), p["type"].as_str()),
                (Some("event_msg"), Some("task_started" | "turn_started"))
            )
        {
            return;
        }
        match (record["type"].as_str(), p["type"].as_str()) {
            // Forked rollouts contain copied parent headers after their own
            // header. The first header owns this file's identity and ancestry.
            (Some("session_meta"), _) if state.identity.is_none() => {
                header(p, state);
                state.awaiting_own_start = p["forked_from_id"].as_str().is_some();
            }
            (Some("event_msg"), Some("task_started" | "turn_started")) => {
                state.awaiting_own_start = false;
                begin_codex_generation(state, at);
                if matches!(state.state, WorkerState::Completed | WorkerState::Stopped)
                    && state
                        .generation
                        .as_deref()
                        .zip(p["turn_id"].as_str())
                        .is_some_and(|(a, b)| a == b)
                {
                    state.issue("reused_terminal_generation");
                    return;
                }
                clear_assistant(state);
                activity(state, at);
                let generation = bounded_string(&p["turn_id"]);
                if generation != state.generation {
                    state.calls.clear();
                }
                state.generation = generation;
                if state.generation.is_none() {
                    state.issue("assignment_generation_missing");
                }
                state.transition(WorkerState::Running, at);
            }
            (
                Some("event_msg"),
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled"),
            ) => {
                if state
                    .generation
                    .as_deref()
                    .zip(p["turn_id"].as_str())
                    .is_some_and(|(a, b)| a != b)
                {
                    state.issue("generation_conflict");
                    return;
                }
                activity(state, at);
                let stopped = matches!(p["type"].as_str(), Some("turn_aborted" | "task_cancelled"));
                state.transition(
                    if stopped {
                        WorkerState::Stopped
                    } else {
                        WorkerState::Completed
                    },
                    at,
                );
                if let Some(text) = p["last_agent_message"].as_str() {
                    assistant(state, text.chars().take(4096).collect(), at);
                }
            }
            (Some("event_msg"), Some("exec_command_begin" | "exec_command_end"))
                if state.state.is_active()
                    && p["turn_id"]
                        .as_str()
                        .is_none_or(|id| state.generation.as_deref() == Some(id)) =>
            {
                tool_directory(state, &p["cwd"], at);
            }
            (Some("event_msg"), Some("collab_waiting_begin")) => {
                activity(state, at);
                execution_transition(state, WorkerState::Waiting, at, p["turn_id"].as_str());
            }
            (Some("event_msg"), Some("collab_waiting_end")) => {
                activity(state, at);
                execution_transition(state, WorkerState::Running, at, p["turn_id"].as_str());
            }
            (Some("response_item"), Some("message")) if p["role"] == "assistant" => {
                activity(state, at);
                assistant(state, text_blocks(&p["content"], "output_text"), at);
            }
            (Some("response_item"), Some("function_call" | "custom_tool_call")) => {
                call(p, state, at)
            }
            (Some("response_item"), Some("function_call_output" | "custom_tool_call_output")) => {
                result(p, state, at, self.governed_children)
            }
            (Some("event_msg"), Some("item_completed")) => {
                let item = &p["item"];
                if item["type"] == "CommandExecution"
                    && state.state.is_active()
                    && p["turn_id"]
                        .as_str()
                        .is_none_or(|id| state.generation.as_deref() == Some(id))
                {
                    tool_directory(state, &item["cwd"], at);
                }
                if item["type"] == "SubAgentActivity"
                    && item["kind"] == "interacted"
                    && let Some(id) = item["id"].as_str()
                    && state
                        .calls
                        .get(id)
                        .is_some_and(|call| call.name == "followup_task")
                {
                    if let Some(id) = item["agent_thread_id"].as_str() {
                        insert_child(state, id);
                    }
                    state.calls.remove(id);
                    activity(state, at);
                    // Interaction alone does not reopen the child's assignment.
                }
            }
            (Some("event_msg"), Some(kind))
                if kind.starts_with("task_") || kind.starts_with("turn_") =>
            {
                state.issue("unsupported_lifecycle_record")
            }
            _ => {}
        }
    }
}
fn bounded_string(v: &Value) -> Option<String> {
    v.as_str().filter(|s| s.len() <= 512).map(str::to_owned)
}

// Execution within an assignment cannot create a new assignment generation.
fn execution_transition(
    state: &mut Lifecycle,
    next: WorkerState,
    at: Option<u64>,
    generation: Option<&str>,
) {
    if generation
        .zip(state.generation.as_deref())
        .is_some_and(|(a, b)| a != b)
    {
        state.issue("execution_generation_conflict");
    } else if matches!(state.state, WorkerState::Completed | WorkerState::Stopped) {
        state.issue("execution_after_terminal_without_assignment");
    } else if state.state.is_active() {
        state.transition(next, at);
    } else {
        state.issue("execution_without_active_assignment");
    }
}

fn pending_wait(state: &Lifecycle) -> bool {
    state
        .calls
        .values()
        .any(|call| matches!(call.name.as_str(), "wait_agent" | "wait"))
}
fn header(p: &Value, state: &mut Lifecycle) {
    let nested = &p["source"]["subagent"]["thread_spawn"];
    let a = p["parent_thread_id"].as_str();
    let b = nested["parent_thread_id"].as_str();
    state.declared_depth = nested["depth"].as_u64();
    if a.zip(b).is_some_and(|(a, b)| a != b) {
        state.issue("parent_identity_conflict");
    }
    state.identity = bounded_string(&p["id"]).map(|id| {
        (
            AgentId(id),
            a.or(b)
                .filter(|s| s.len() <= 512)
                .map(|id| AgentId(id.into())),
        )
    });
    if state.identity.is_none() {
        state.issue("thread_identity_missing");
    }
    state.agent_path =
        bounded_string(&p["agent_path"]).or_else(|| bounded_string(&nested["agent_path"]));
    if state.agent_path.is_none() && a.or(b).is_none() {
        state.agent_path = Some("/root".into());
    }
    let source = p["source"].as_str().or_else(|| p["thread_source"].as_str());
    state.role = if matches!(
        source,
        Some("guardian_review" | "review" | "memory_consolidation")
    ) || p["source"]["subagent"].get("guardian_review").is_some()
        || matches!(
            p["source"]["subagent"].as_str(),
            Some("guardian_review" | "memory_consolidation" | "review")
        ) {
        WorkerRole::Internal
    } else if nested.is_object() || matches!(source, Some("cli" | "tui" | "exec" | "subagent")) {
        WorkerRole::Worker
    } else {
        WorkerRole::Unknown
    };
}
#[implements("FR-057-AC-12")]
fn call(p: &Value, state: &mut Lifecycle, at: Option<u64>) {
    activity(state, at);
    clear_assistant(state);
    let Some(name) = p["name"].as_str().and_then(|s| s.rsplit('.').next()) else {
        return;
    };
    if matches!(name, "wait_agent" | "wait") {
        execution_transition(state, WorkerState::Waiting, at, p["turn_id"].as_str());
    } else if !state.state.is_active() || !pending_wait(state) {
        execution_transition(state, WorkerState::Running, at, p["turn_id"].as_str());
    }
    let Some(id) = bounded_string(&p["call_id"]) else {
        state.issue("call_identity_missing");
        return;
    };
    if state.calls.len() >= 1024 {
        state.issue("pending_call_limit");
        return;
    }
    let parsed = p["arguments"]
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok());
    let args = parsed.as_ref().unwrap_or(&p["arguments"]);
    if name == "exec_command"
        && state.state.is_active()
        && p["turn_id"]
            .as_str()
            .is_none_or(|id| state.generation.as_deref() == Some(id))
    {
        tool_directory(state, &args["workdir"], at);
    }
    let target = bounded_string(&args["target"]);
    state.calls.insert(
        id,
        PendingCall {
            name: name.into(),
            target,
            generation: state.generation.clone(),
            at,
        },
    );
}
/// Codex error-string prefixes for a lifecycle tool call that did not run.
const FAILED_CALL_PREFIXES: [&str; 3] = [
    "failed to parse function arguments",
    "collab spawn failed:",
    "collab tool failed:",
];
#[implements("FR-018-AC-31")]
fn result(p: &Value, state: &mut Lifecycle, at: Option<u64>, governed_children: bool) {
    let Some(call) = p["call_id"].as_str().and_then(|id| state.calls.remove(id)) else {
        return;
    };
    if matches!(call.name.as_str(), "wait_agent" | "wait") {
        activity(state, at);
        if call.generation != state.generation {
            state.issue("wait_result_generation_conflict");
        } else if !pending_wait(state) {
            execution_transition(state, WorkerState::Running, at, call.generation.as_deref());
        }
        return;
    }
    if !matches!(
        call.name.as_str(),
        "spawn_agent" | "list_agents" | "followup_task"
    ) {
        return;
    }
    if governed_children {
        return;
    }
    // Codex reports a lifecycle call that did not run as a plain error string (observed
    // 2026-11-29..12-01: undecodable arguments, thread limit, unknown target, duplicate spawn
    // path). It changes no lifecycle state and is not an unsupported result shape.
    if p["output"].as_str().is_some_and(|output| {
        FAILED_CALL_PREFIXES
            .iter()
            .any(|prefix| output.starts_with(prefix))
            || (output.starts_with("live agent path ") && output.ends_with(" not found"))
            || (output.starts_with("agent path ") && output.ends_with(" already exists"))
            // Observed 2026-12-06..07 on list_agents: the call was cancelled before it ran.
            || output == "aborted before dispatch"
    }) {
        activity(state, at);
        return;
    }
    if call.name == "followup_task" {
        // Real successful follow-ups have empty output. A child task_started
        // with a new generation establishes execution; the output cannot.
        if p["output"] != "" {
            state.issue("unsupported_followup_result");
        }
        return;
    }
    let Some(value) = p["output"]
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
    else {
        state.issue("unsupported_lifecycle_tool_result");
        return;
    };
    match call.name.as_str() {
        "spawn_agent" => {
            if let Some(path) = value["task_name"].as_str() {
                insert_child(state, path);
            } else {
                state.issue("unsupported_spawn_result");
            }
        }
        "list_agents" => {
            let Some(rows) = value["agents"].as_array() else {
                state.issue("unsupported_child_snapshot");
                return;
            };
            for row in rows.iter().take(1025) {
                if state.child_states.len() >= 1024 {
                    state.issue("child_state_limit");
                    break;
                }
                let Some(name) = bounded_string(&row["agent_name"]) else {
                    state.issue("snapshot_identity_missing");
                    continue;
                };
                if Some(name.as_str()) == state.agent_path.as_deref() {
                    continue;
                }
                if state.agent_path.as_ref().is_some_and(|owner| {
                    !name
                        .strip_prefix(owner)
                        .is_some_and(|rest| rest.starts_with('/'))
                }) {
                    continue;
                }
                let status = &row["agent_status"];
                let status = if status.is_object() && status.get("completed").is_some() {
                    Some("completed")
                } else {
                    status.as_str()
                };
                let status = match status {
                    Some("running") => WorkerState::Running,
                    Some("waiting") => WorkerState::Waiting,
                    Some("idle") => WorkerState::Idle,
                    Some("completed") => WorkerState::Completed,
                    Some("interrupted" | "stopped") => WorkerState::Stopped,
                    _ => WorkerState::Unknown,
                };
                insert_child(state, &name);
                if let Some(at) = at {
                    if let Some((owner, _)) = &state.identity {
                        state.child_owners.insert(name.clone(), owner.clone());
                    }
                    state.child_states.insert(name, (at, status));
                } else {
                    state.issue("snapshot_timestamp_missing");
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-12")]
    fn codex_keeps_structured_worktree_evidence_across_later_root_only_turns() {
        let root = tempfile::tempdir().unwrap();
        let worktree = root.path().join("swm-1388-supervised-readiness");
        let mut life = Lifecycle::default();
        let adapter = adapter_for("codex").unwrap();
        let records = [
            serde_json::json!({
                "type":"session_meta",
                "payload":{"id":"child","parent_thread_id":"parent"}
            }),
            serde_json::json!({
                "timestamp":"2026-12-29T01:15:00Z",
                "type":"event_msg",
                "payload":{"type":"turn_started","turn_id":"ticket-turn"}
            }),
            serde_json::json!({
                "timestamp":"2026-12-29T01:16:05Z",
                "type":"event_msg",
                "payload":{
                    "type":"item_completed",
                    "turn_id":"ticket-turn",
                    "item":{"type":"CommandExecution","cwd":worktree.to_string_lossy().into_owned()}
                }
            }),
            serde_json::json!({
                "timestamp":"2026-12-29T01:16:06Z",
                "type":"event_msg",
                "payload":{"type":"turn_complete","turn_id":"ticket-turn"}
            }),
            serde_json::json!({
                "timestamp":"2026-12-29T02:28:00Z",
                "type":"event_msg",
                "payload":{"type":"turn_started","turn_id":"lab-turn"}
            }),
            serde_json::json!({
                "timestamp":"2026-12-29T02:28:01Z",
                "type":"event_msg",
                "payload":{
                    "type":"item_completed",
                    "turn_id":"lab-turn",
                    "item":{"type":"CommandExecution","cwd":"/home/peter/dev"}
                }
            }),
        ];
        for record in &records {
            adapter.observe_record(record, &mut life);
        }

        assert_eq!(life.identity.as_ref().unwrap().0.0, "child");
        assert_eq!(life.generation.as_deref(), Some("lab-turn"));
        assert_eq!(life.tool_directory_history.len(), 1);
        assert_eq!(
            life.tool_directory_history[0].directories,
            std::collections::BTreeSet::from([worktree.to_string_lossy().into_owned()])
        );
        assert_eq!(
            life.tool_directory_history[0]
                .directory_times
                .get(&worktree.to_string_lossy().into_owned()),
            crate::fleet::contract::unix_seconds("2026-12-29T01:16:05Z").as_ref()
        );
        assert_eq!(life.tool_directories.len(), 1);
        assert_eq!(life.tool_directory_times.len(), 1);
    }
}
