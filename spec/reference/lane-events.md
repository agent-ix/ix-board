---
type: reference
title: Lane events
description: Local agent event schema and collector command reference.
---
# Lane events

A lane event is a local record of agent activity associated with a lane and session.
The collector turns complete records into counters and timestamps for node_exporter.

## Commands

```text
ix-board lane-event emit [PAYLOAD]
ix-board lane-events collect --textfile METRICS.prom [--spool DIRECTORY] [--sessions DIRECTORY]
```

`emit` accepts Claude Code hook JSON on stdin or Codex notify JSON as `PAYLOAD`.
It exits zero on malformed input, missing identity, and filesystem errors.
It performs local operations only and emits no stdout.
Normal input is bounded to 64 KiB; malformed or oversized JSON becomes `unparsed`.
The steady-state hook budget is 50 ms on a healthy local filesystem, including at most 20 ms waiting for an append lock.
Operating-system verification of a newly linked executable can delay its first launch.

Set `IX_LANE` to the lane identity.
`IX_RELAY_IDENTITY` supplies a fallback binding established by the caller's relay integration.
The emitter detects the host using the operating system's node name.
Missing lane identity suppresses emission; missing session identity prevents rollout association.

`collect` reads spools from `~/.ix/lane-events/` and rollouts from `~/.codex/sessions/` by default.
`IX_LANE_METRICS_FILE` supplies the textfile destination when `--textfile` is omitted.
The command exits one on collection or publication errors and two on invalid arguments.
A failed pass preserves the previous checkpoint and published metrics.
If publication fails after checkpointing, the next pass republishes stored counters.

## Schema version 1

Each spool line contains one JSON object with these fields.

| Field | Type | Meaning |
| --- | --- | --- |
| schema_version | integer | Exactly 1 |
| lane | string | Environment-provided lane identity |
| host | string | Detected operating-system node name |
| session | string | Harness session or thread ID |
| ts | number | Unix timestamp in seconds |
| kind | string | Normalized event kind |
| tool | string or null | Tool name |
| turn | string or null | Harness turn ID |

The spool reader rejects unknown fields and unsupported schema versions.
Upstream payloads may contain additional fields; the emitter projects only activity fields.
Prompts, tool inputs, notification text, and assistant messages are discarded.

Claude hooks map to these kinds: `UserPromptSubmit` → `user_prompt_submit`,
`PreToolUse` → `pre_tool_use`, `PostToolUse` → `post_tool_use`,
`SubagentStop` → `subagent_stop`, `Stop` → `stop`, and `Notification` → `notification`.
Codex `agent-turn-complete` maps to `stop`; `turn-started` maps to `user_prompt_submit`.
Codex `thread-id` and `turn-id` supply session and turn identities.
Unrecognized or malformed payloads map to `unparsed`.

## Collection and metrics

The collector binds Codex `session_meta.payload.id` to a session recorded in a spool.
It leaves unbound rollout events unread until a binding arrives.
A session associated with multiple lanes causes an explicit collection error.

Codex `event_msg` lifecycle events `task_started` and `turn_started` open turns.
`task_complete`, `turn_complete`, `agent_turn_complete`, and `turn_aborted` close them.
A `turn_context` with an explicit turn ID also opens that turn, deduplicating its start.
`user_message` supplies a notification signal.
`response_item` function and custom-tool calls supply tool events; their outputs supply completion events.
`token_count.info.total_token_usage` supplies cumulative input and output token counts.
Repeated or lower cumulative counts add zero tokens.

All metrics carry `lane` and `host` labels.

| Metric | Additional label | Value |
| --- | --- | --- |
| ix_lane_last_event_timestamp_seconds | — | Latest recorded event time |
| ix_lane_events_total | kind | Number of normalized events |
| ix_lane_tokens_total | direction | Cumulative input or output tokens |
| ix_lane_turns_total | — | Started turns, deduplicated by explicit ID |
| ix_lane_tool_calls_total | — | Started tool calls |
| ix_lane_open_turn | — | One if any bound session is open |

A Stop closes its own session; SubagentStop leaves the parent turn open.
Control events use event timestamps, so replaying older rollout starts cannot reopen a newer stopped turn.
Label values escape quotes, backslashes, and newlines using Prometheus text format.

The collector reads at most 1 MiB per file and 8 MiB per pass.
It discovers at most 4,096 files in either input tree, with rollout recursion limited to eight levels.
Discovery examines at most 16,384 directory entries per input tree.
Oversized lines are discarded in bounded chunks; ordinary partial final lines wait for the next pass.
Checkpoints retain at most 8,192 files, 16,384 sessions, and 16,384 explicit turns per session within 32 MiB.
Exceeding a limit returns an error and leaves the prior checkpoint intact.

Spools use a SHA-256 lane filename, one active file and one retained rotation.
Each file is capped at 1 MiB; collect frequently enough to read the retained rotation before it is replaced.
A lock serializes append and rotation; a separate lock prevents concurrent collectors.
Checkpoints track device, inode, offset and a prefix to detect replacement or truncation.
Metrics use a temporary file beside the destination followed by atomic rename.

## Cadence job

A cadence manifest accepts this job alongside its other configured jobs.
The destination must be a node_exporter textfile collector directory writable by the job user.

```json
{
  "jobs": [{
    "program": "example-program",
    "team": "example-team",
    "id": "lane-events",
    "interval_secs": 60,
    "kind": "lane_events",
    "command": ["lane-events", "collect", "--textfile", "/var/lib/node_exporter/textfile_collector/lane-events.prom"],
    "owner_role": "minder"
  }]
}
```
