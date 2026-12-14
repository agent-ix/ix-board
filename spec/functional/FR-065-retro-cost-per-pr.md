---
id: FR-065
title: Report tokens and notional cost per merged pull request from session transcripts
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: implements
  - target: "ix://agent-ix/ix-board/FR-024"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-026"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-033"
    type: depends_on
---
# FR-065: Report tokens and notional cost per merged pull request from session transcripts

## Description

`ix-team-exporter` SHALL read the local Claude Code and Codex session files and
export per-ticket token counters. `ix-board retro snapshot` SHALL read those
counters from the configured Prometheus and report a `cost` family: tokens and
notional cost per merged pull request by role, model and harness, per-dispatch
context measures, and lead overhead that names no ticket. `retro snapshot` SHALL report a source that cannot be read, or a window the
collector did not cover, as unavailable, never as zero.
`ix-board retro cost-local` SHALL report the same rows from this host's session
files for a stated window, without Prometheus or collector state.

## Behavior

### Session collector

- The collector is enabled by the exporter's `session_cost` object. It reads
  Claude session files under `claude_projects` (default
  `$HOME/.claude/projects`) and Codex rollout files under `codex_sessions`
  (default `$HOME/.codex/sessions`). Files not modified within the exporter's
  `retention_seconds` are not read. A missing directory is a readable, empty
  source; an unreadable directory or file makes that harness's source down.
- Claude: a session is `<project>/<session>.jsonl` (the main session) plus
  `<project>/<session>/subagents/agent-<id>.jsonl` with `agent-<id>.meta.json`
  beside it. Usage comes from `assistant` lines: `input_tokens` (fresh input),
  `cache_creation_input_tokens` (cache write), `cache_read_input_tokens`
  (cache read) and `output_tokens` (output). One request is counted once by
  `requestId` across every file of its session: the same request appears on
  several lines, and a forked subagent's file repeats the requests it
  inherited. Files are read main session first, then subagents in ascending
  `spawnDepth`, so an inherited request stays with its first owner. The model
  is the line's `message.model`; `<synthetic>` lines carry no usage.
- Codex: each rollout file is one thread. Usage is the delta between
  consecutive cumulative `token_count` totals (`info.total_token_usage`);
  repeated totals and `token_count` events without `info` add nothing. Fresh
  input is `input_tokens - cached_input_tokens`, cache read is
  `cached_input_tokens`, cache write is `cache_write_input_tokens` and output is
  `output_tokens`. The model is the latest `turn_context` model. A thread whose
  `session_meta` source is `cli` is a main session; a `thread_spawn` thread is a
  subagent whose dispatch description is its agent path; any other subagent
  source (such as an approval guardian) has role `unknown` and no ticket.
- A subagent's dispatch text is its user-authored text before its first own
  model call; for a fork, the text after the last inherited call. Its ticket
  is the first tracker id in the dispatch description, otherwise the first in
  the dispatch text. Tracker ids match `<KEY>-<number>`, where the keys are the
  `linear_team` keys of the exporter's configured programs; the matching key
  names the program, and when programs share a key the first configured one
  names it. A subagent that names no ticket keeps the program of its main
  session.
- Main-session usage carries no ticket: it is lead overhead. Its program is the
  program of the first tracker id in the session's first prompt, otherwise
  `unattributed`.
- Role comes from the dispatch text (main session: its first prompt), first
  match wins: `fix round` gives `fix_round`; `disposition` gives
  `disposition`; `/reviewer` gives `reviewer`; `/coder` gives `coder`;
  `/code-lead` gives `lead`; `/program-manager`, `/team-minder`,
  `/fleet-orchestrator` or `/qsl-minder` gives `coordinator`; otherwise
  `unknown`. A skill matches as `/<skill>` or as `<plugin>:<skill>` (for
  example `dev-team:coder`). A role word that is only the subject of the work,
  such as `minder`, gives no role.
- The exporter serves `ix_session_tokens_total` labelled `program`, `ticket`,
  `role`, `model`, `harness` and `kind` (`input`, `cache_write`,
  `cache_read`, `output`); `ix_session_calls_total`,
  `ix_session_dispatches_total` and
  `ix_session_first_call_input_tokens_total` with the same labels except
  `kind`; `ix_session_cost_source_up{harness}`; and
  `ix_session_cost_counting_since_seconds`. No session, thread or file id is a
  label. A call's context is fresh input plus cache write plus cache read;
  a dispatch's first-call input is the context of its first own call.
- Series that have not grown within `retention_seconds` are dropped. At most
  `max_series` series (default 4,000) are kept; a pass that would exceed it
  marks the affected harness down instead of adding series.
- Counters, file offsets and the counting start are persisted in
  `session_cost.state_path`. On restart the collector restores them and counts
  only bytes beyond each stored offset, so lines written while it was stopped
  are counted once. On a first run, or for a file older than the saved state,
  existing content sets attribution and de-duplication only and is not
  counted. Partial trailing lines are not read until complete.

### Retro `cost` family

- `retro snapshot` adds a `cost` object to the record when a Prometheus URL is
  configured (`IX_PROMETHEUS_URL` or `[fleet].prometheus_url`); otherwise the
  object is unavailable with reason `Prometheus URL is not configured`.
- The retro configuration may set `cost.lookback` (default `7d`) and
  `cost.prices`, a map from model id to USD per million tokens for `input`,
  `cache_write`, `cache_read` and `output`. When `cost.prices` is absent the
  default table applies: `claude-fable-5-2` 8 / 10 / 0.20 / 40,
  `claude-opus-5-5` 4 / 5 / 0.20 / 20, `claude-sonnet-5-5` 2 / 2.5 / 0.10 / 10.
- Merged pull requests are those of the program's repositories merged inside
  the window. A ticket is joined to a merged pull request when the ticket's
  Linear attachments link it. Each row is one ticket with its merged pull
  requests, its usage over `lookback` ending at the snapshot, and a breakdown
  by role, model and harness.
- Every breakdown reports the four token kinds, calls, dispatches, mean
  first-call input tokens per dispatch and mean context per call. Notional
  cost is the sum over token kinds of tokens times the model's price; a model
  with no price reports its tokens and a null cost with reason `no price for
  model <id>`, and the row total is then null with the same reason.
- `overhead` rows report usage with no ticket over the window, by role, model
  and harness, with tokens per day.
- The family is unavailable with a reason, and reports no rows, when the
  Prometheus query fails, when any harness's `ix_session_cost_source_up` is
  absent or below 1 within the lookback, when any exporter's counting start
  is after the lookback start, or when the merged pull requests or Linear
  attachments cannot be read completely.
- `retro snapshot --json` writes the family under `cost`; text output prints
  one line per ticket row and per overhead row, or the reason the family is
  unavailable.

### Local report

- `ix-board retro cost-local --program <p> | --config <file> --since <bound>
  [--until <bound>] [--claude-projects <dir>] [--codex-sessions <dir>] [--json]`
  reads this host's session files directly for the window `[since, until)`. A bound
  is a duration back from now (`7d`), a UTC date or a UTC timestamp; `--until`
  defaults to now. It reads no Prometheus and no collector state, writes no file
  and changes no exported counter.
- It uses the collector's readers, attribution and de-duplication, reading each
  session file changed at or after `since` from its start; a call counts when its
  line `timestamp` is inside the window. Tracker keys are the reported
  program's `linear_team` key, which names that program, then the other
  registered programs' keys. A call without a readable timestamp, or a source
  that cannot be read, makes the report unavailable with a reason and no rows.
- Rows have the shape of the snapshot family, priced from the same table: one
  per ticket of the program with usage in the window or a pull request merged in
  it, and overhead rows with tokens per day. Tickets are joined to pull requests
  merged in the window by the snapshot's rule. When Linear or GitHub cannot be
  read, the tickets are still reported and `pull_request_join` is `unavailable`
  with the reason.
- The output states that it covers this host only and the window given.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-065-AC-1 | Given a synthetic Claude session whose main file and subagent files repeat requests on several lines and whose fork repeats inherited requests, each request is counted once in the four token kinds, inherited requests stay with the main session or lower-depth subagent, and `<synthetic>` lines add nothing. | Test |
| FR-065-AC-2 | Given a synthetic Codex rollout with cumulative `token_count` events, repeated totals and events without `info`, the counted usage is the sum of positive deltas with fresh input excluding cached input, and the model is the latest `turn_context` model. | Test |
| FR-065-AC-3 | The ticket comes from the dispatch description before the dispatch text, matches only configured tracker keys, gives the program of its key (the first configured program when programs share a key), and a fork's ticket comes from its own directive rather than the inherited prompt; main-session usage carries no ticket. | Test |
| FR-065-AC-4 | Role is `fix_round`, `disposition`, `reviewer`, `coder`, `lead`, `coordinator` or `unknown` by the first matching rule. | Test |
| FR-065-AC-5 | Exported series carry only the `program`, `ticket`, `role`, `model`, `harness` and `kind` labels; an unreadable source sets `ix_session_cost_source_up` to 0; a missing directory sets it to 1 with no usage; exceeding `max_series` sets it to 0 without adding series. | Test |
| FR-065-AC-6 | After a restart from the persisted state, lines appended while the collector was stopped are counted once and earlier lines are not counted again; on a first run existing lines are not counted, and a partial trailing line is counted only after it is completed. | Test |
| FR-065-AC-7 | A ticket attached to a pull request merged in the window yields a row with the merged pull request, token kinds, calls, dispatches, mean first-call input and mean context per call by role, model and harness, and notional cost from the price table; a model without a price has tokens and a null cost with its reason. | Test |
| FR-065-AC-8 | `cost.prices` replaces the default price table and `cost.lookback` sets the usage range; an absent `cost` uses the stated defaults. | Test |
| FR-065-AC-9 | A failed query, a harness source below 1 or absent in the lookback, a counting start after the lookback start, or an unreadable pull-request or attachment source makes the family unavailable with a reason and no rows, never zero. | Test |
| FR-065-AC-10 | Usage with no ticket is reported in `overhead` rows by role, model and harness with tokens per day, and is not added to any pull-request row. | Test |
| FR-065-AC-11 | `retro cost-local` over synthetic session files counts only calls whose line time is inside `[since, until)` with the collector's attribution and de-duplication, writes no collector state, accepts duration, date and timestamp bounds, and makes the report unavailable with no rows when a source cannot be read or a call has no timestamp. | Test |
| FR-065-AC-12 | The local report states that it covers this host only and its window; with Linear and GitHub readable it lists each ticket's pull requests merged in the window, and with either unreadable it still reports every ticket with usage and marks `pull_request_join` unavailable with the reason. | Test |

## Dependencies

- **Upstream**: [FR-024](./FR-024-retro-snapshot.md), [FR-026](./FR-026-retro-unavailable-not-zero.md), [FR-033](./FR-033-team-flow-effort-export.md).
