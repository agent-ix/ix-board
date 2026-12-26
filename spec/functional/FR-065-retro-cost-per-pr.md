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
export per-ticket token counters. With no scopes configured, `ix-team-exporter` SHALL run in
cost-only mode, serving only the session series and making no tracker or GitHub request. `ix-board retro snapshot` SHALL read those
counters from the configured Prometheus and report a `cost` family: tokens and
notional cost per merged pull request by role, model and harness, per-dispatch
context measures, and lead overhead that names no ticket.
`ix-board retro snapshot` SHALL report each number exactly for every exporter
that served session series inside the range. `ix-board retro snapshot` SHALL report a source that cannot be read, a
window the collector did not cover, or a counter it cannot read exactly as
unavailable with a reason, never as zero.
`ix-board retro cost-local` SHALL report the same rows from this host's session
files for a stated window, without Prometheus or collector state.

## Behavior

### Session collector

- The collector is enabled by the exporter's `session_cost` object. It reads
  Claude session files under `claude_projects` (default
  `$HOME/.claude/projects`) and Codex rollout files under `codex_sessions`
  (default `$HOME/.codex/sessions`). A missing directory is a readable, empty
  source; an unreadable directory or file makes that harness's source down.
- Claude: a session is `<project>/<session>.jsonl` (the main session) plus
  `<project>/<session>/subagents/agent-<id>.jsonl` with `agent-<id>.meta.json`
  beside it. Usage comes from `assistant` lines: `input_tokens` (fresh input),
  `cache_creation_input_tokens` (cache write), `cache_read_input_tokens`
  (cache read) and `output_tokens` (output). Request identity is host-wide: a
  request id is counted once, in the file that shows it first, whichever
  session that file belongs to. The same request appears on several lines, a
  forked subagent's file repeats the requests it inherited, and a resumed or
  branched session's new file repeats earlier requests; none of these repeats
  is counted again. Within a session files are read main session first, then
  subagents in ascending `spawnDepth`. Request ids are kept, with the file
  that showed each first, in the collector state and dropped once no file has
  shown them within `retention_seconds`. A call whose own line `timestamp` is
  older than `retention_seconds` is never counted, whatever file it appears
  in, because its id may have been dropped; a call with no readable timestamp
  follows the rules above. The model is the line's `message.model`;
  `<synthetic>` lines carry no usage.
- Codex: each rollout file is one thread, named by its first `session_meta`.
  A fork rollout copies its parent's `session_meta` and history after its own;
  that and any later `session_meta` are ignored. Usage is the delta between
  consecutive cumulative `token_count` totals (`info.total_token_usage`);
  repeated totals and `token_count` events without `info` add nothing. Fresh
  input is `input_tokens - cached_input_tokens`, cache read is
  `cached_input_tokens`, cache write is `cache_write_input_tokens` and output is
  `output_tokens`. The model is the latest `turn_context` model. A thread whose
  first `session_meta` source is `cli` is a main session; a `thread_spawn`
  thread is a subagent whose dispatch description is its agent path; any other
  subagent source (such as an approval guardian) has no ticket and key `unattributed`; its role is `guardian` for an
  approval guardian and `unknown` otherwise. A spawned thread's own items start at its first
  `agent_message` whose `recipient` is the thread's own agent path: totals
  before it are a base and are not counted, and user messages before it are
  inherited and are not dispatch text. Inherited `agent_message` items
  addressed to another agent, such as reports other subagents sent to the
  parent, are never read for a ticket or a role.
- A subagent's dispatch text is its own user-authored text before its first
  own model call: for a Claude fork, the text after the last inherited call;
  for a Codex spawned thread, the `agent_message` items addressed to it and
  later user messages. Its ticket is the first tracker id in the dispatch description,
  otherwise the first in the dispatch text. Tracker ids match
  `<KEY>-<number>`, where the keys are the `linear_team` keys of the exporter's
  configured programs; the order they are configured in does not matter. The
  exporter does not choose a program: a ticket series is labelled with its
  tracker key, which several programs may share. A subagent that names no
  ticket keeps the key of its main session or parent thread, and does not
  change the parent's key.
- Main-session usage carries no ticket: it is lead overhead. Its key is the key
  of the first tracker id in the session's first prompt, otherwise
  `unattributed`.
- Role: the role line is the first place the dispatch (description, then text;
  main session: its first prompt) names a role skill. `/reviewer` gives
  `reviewer`; `/coder` gives `coder`; `/code-lead` gives `lead`;
  `/coordinator`, `/program-manager`, `/team-minder`, `/fleet-orchestrator` or
  `/qsl-minder` gives `coordinator`. A skill matches as `/<skill>` or
  `dev-team:<skill>` when the name does not go on (`/coder.rs`, `/coder-x` are
  other words). `fix round` (or `fix-round`) within the first 300 characters of
  the dispatch gives `fix_round`, and otherwise `disposition` within them gives
  `disposition`; the same words later in the body do not change the role.
  With no role skill, a lane session is named by its address or its first
  order: `You are <host>:<TEAM>:<lane>` within the first 300 characters gives
  `lead`, or `coordinator` when the lane contains `plan`, `minder` or `coord`;
  a first line that starts `COORDINATOR` followed by `:`, `,` or a space gives `lead`. Otherwise the role is
  `unknown`. A role word that is only the subject of the work, such as
  `minder`, gives no role. Codex's own injected user messages (project
  instructions and environment context) are not dispatch text.
- A series dropped after `retention_seconds` is first appended, as one JSON line
  with its labels, tokens by kind, calls, dispatches, `born` and last growth, to
  `<state stem>.records.jsonl` beside the state file; if the append fails the
  series stays and the pass fails; a torn last line is ended before the next append. `read_token_records` returns those records,
  a series life (labels and `born`) written twice once, as the later record, and skips a torn line. The file is never rewritten and no pass reads it.
- The exporter serves `ix_session_tokens_total` labelled `key`, `ticket`,
  `role`, `model`, `harness`, `born` (the Unix second the series began
  counting) and `kind` (`input`, `cache_write`,
  `cache_read`, `output`); `ix_session_calls_total`,
  `ix_session_dispatches_total` and
  `ix_session_first_call_input_tokens_total` with the same labels except
  `kind`; `ix_session_cost_source_up{harness}`; and
  `ix_session_cost_counting_since_seconds`; and
  `ix_session_cost_retention_seconds`, its `retention_seconds`. No session, thread or file id is a
  label. A call's context is fresh input plus cache write plus cache read;
  a dispatch's first-call input is the context of its first own call.
- `retention_seconds` (default 2,592,000, thirty days) is at least 1,209,600
  (fourteen days); the exporter refuses a configuration below it. Series that
  have not grown within `retention_seconds` are dropped from export; a dropped
  series that grows again is a new series with its own `born` label, starting
  from zero. At most
  `max_series` series (default 4,000) are kept; a pass that would exceed it
  does not add the series.
- `ix_session_cost_source_up` is 0 for a harness whose pass could not count
  every call: an unreadable directory or file, a read that failed part-way, a
  series refused at `max_series`, or a file reset. It stays 0 for
  `down_hold_secs` (default 900) after the last such pass, across restarts, so
  a scrape sees it.
- Counters, each file's read position and identity, request identity, held
  source events and the counting start are persisted in
  `session_cost.state_path`. A file's read position is kept while the file
  exists, whatever its age: a file that changes again, even after
  `retention_seconds`, is counted only beyond its position. A file shorter than
  its position, or replaced by another file at the same path, is a reset:
  nothing in it is counted and the harness is held down. On restart lines
  written while the collector was stopped are counted once. On a first run,
  with no state, every existing file is read to its end for request identity
  and thread keys, and nothing in it is counted; a file that first appears later is counted from its
  start. Partial trailing lines are not read until complete. A Codex read that
  fails part-way leaves the thread's totals as they were, so the next read
  neither loses nor recounts a delta.

### Cost-only exporter

- A host that only counts session cost runs the exporter in cost-only mode: a
  configuration with no `scopes` (absent or empty), a `session_cost` object and
  `programs`, a non-empty list of distinct registered program names of any
  length (the series stay bounded by `session_cost.max_series`). It may also
  set `version` (1), `listen` and `activity_interval_seconds` (the pass
  interval), and nothing else. Each program is resolved through the program
  registry, as a scope's program is ([FR-033](./FR-033-team-flow-effort-export.md));
  its `linear_team` is a tracker key. An unregistered program or one without
  `linear_team` is refused.
- A configuration with neither scopes nor `session_cost`, cost-only mode without
  `programs`, a repeated program, any other key in cost-only mode, or
  `programs` together with scopes is refused before the exporter binds or reads
  a source. With scopes, `state_path` is required and the tracker keys are the
  scopes' Linear teams.
- In cost-only mode the exporter reads the program documents from the relay to
  resolve `programs`, and nothing else from the relay. It opens no team
  journal, constructs no tracker, GitHub, relay registration or Herdr collector,
  and makes no tracker or GitHub request. `/metrics` serves only the
  `ix_session_*` series; `/healthz` and `/readyz` behave as in team mode, with
  readiness following the session collector's passes. The exporter serves no
  process-level series in either mode.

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
  Linear attachments link it. Ticket series are selected by those ticket ids,
  whatever key they carry. Each row is one ticket with its merged pull
  requests, its usage over `lookback` ending at the snapshot, and a breakdown
  by role, model and harness.
- Usage of a series is its counter value at the end of the range minus its
  value at the start, per exporter. A series absent at the start, from an
  exporter that was served then, had not been born and started at zero. A
  series present at the start and absent at the end, from an exporter served
  at the end, was dropped after `retention_seconds` without growing, so it
  grew by zero. A
  counter that went down inside the range, a series that stopped being served
  inside it, a series from an exporter not served at the start, or a value that
  is not a whole count makes that ticket's row (or the overhead) unavailable
  with the reason: tokens and cost are null and the breakdown is empty.
- A merged ticket with no usage series has null tokens and cost with reason
  `no usage recorded on the hosts that report`.
- Every breakdown reports the four token kinds, calls, dispatches, mean
  first-call input tokens per dispatch and mean context per call. Notional
  cost is the sum over token kinds of tokens times the model's price; a model
  with no price reports its tokens and a null cost with reason `no price for
  model <id>`, and the row total is then null with the same reason.
- `overhead` rows report usage with no ticket over the window under the
  program's tracker keys and `unattributed`, by key, role, model and harness,
  with tokens per day. `shared_keys` lists the program's keys that another
  registered program also uses, whose overhead is not the program's alone;
  when the registry cannot be read, `shared_keys_reason` says so.
- The family is unavailable with a reason, and reports no rows, when the
  Prometheus query fails, when any harness's `ix_session_cost_source_up` is
  absent or below 1 within the lookback, when any exporter's counting start
  is after the lookback start, when an exporter instance that served
  `ix_session_cost_source_up` at any time in the lookback has no sample at the
  snapshot (the reason gives their number and the instance labels Prometheus
  carries), when no `ix_session_cost_retention_seconds` is served, when the
  lookback plus a one-day margin is not below the smallest served retention,
  or when the merged pull requests or Linear
  attachments cannot be read completely.
- `retro snapshot --json` writes the family under `cost`; text output prints
  one line per ticket row, per overhead row and per shared key, or the reason
  the family is unavailable.

### Local report

- `ix-board retro cost-local --program <p> | --config <file> --since <bound>
  [--until <bound>] [--claude-projects <dir>] [--codex-sessions <dir>] [--json]`
  reads this host's session files directly for the window `[since, until)`. A
  bound is a duration back from now (`7d`), a UTC date or a UTC timestamp;
  `--until` defaults to now. It reads no Prometheus and no collector state,
  writes no file and changes no exported counter.
- It uses the collector's readers, attribution and request identity, reading
  each session file changed at or after `since` from its start, and a Codex
  parent thread older than the window without counting it, so a spawned thread
  keeps its parent's key. A call counts when its line `timestamp` is inside the
  window. Tracker keys are every registered program's `linear_team` key and the
  program's own. A call without a readable timestamp, a source that cannot be
  read, or a program registry that cannot be read makes the report unavailable
  with a reason and no rows.
- Rows have the shape of the snapshot family, priced from the same table: one
  per ticket of the program's tracker keys with usage in the window, and one per
  ticket attached to a pull request of the program merged in it; a ticket with
  no usage on this host has null tokens and cost with reason `no usage recorded
  on this host in the window`. Overhead rows are by tracker key with tokens per
  day. `shared_keys` lists the program's keys another program also uses.
  Tickets are joined to pull requests merged in the window by the snapshot's
  rule. When Linear or GitHub cannot be read, the tickets are still reported and
  `pull_request_join` is `unavailable` with the reason.
- The output states that it covers this host only and the window given.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-065-AC-1 | Given synthetic Claude sessions whose files repeat requests on several lines, whose fork repeats inherited requests, a resumed session whose new file repeats earlier requests before and after a restart, and a resumed copy of a session that existed before the first run, each request is counted once; a call whose timestamp is older than the retention is not counted while recent and undated calls are in the four token kinds, inherited requests stay with the main session or lower-depth subagent, and `<synthetic>` lines add nothing. | Test |
| FR-065-AC-2 | Given a synthetic Codex rollout with cumulative `token_count` events, repeated totals and events without `info`, the counted usage is the sum of positive deltas with fresh input excluding cached input, and the model is the latest `turn_context` model; in a fork rollout with two `session_meta` lines and an inherited `agent_message` addressed to the parent, the inherited totals are not counted. | Test |
| FR-065-AC-3 | The ticket comes from the dispatch description before the dispatch text and matches only configured tracker keys, with the same result whatever order the keys are configured in; series carry the ticket's tracker key; a Claude fork's ticket comes from its own directive and a Codex fork's from its own first `session_meta` and the first `agent_message` addressed to its agent path, not the inherited prompt or messages addressed to the parent; a fork with no ticket keeps the parent's key without changing it; main-session usage carries no ticket. | Test |
| FR-065-AC-4 | The role is the role skill first named in the dispatch, recognising `/<skill>` and `dev-team:<skill>` including `coordinator`; `fix round` or `disposition` within the first 300 characters refine it and later in the body do not; a word that only names the subject of the work or a path gives no role. A session with no role skill is a `lead` when addressed `You are <host>:<TEAM>:<lane>` or when its first line starts `COORDINATOR` followed by `:`, `,` or a space, a `coordinator` when the lane contains `plan`, `minder` or `coord`, and a Codex approval guardian is `guardian`; Codex-injected instructions and environment context do not hide the prompt. | Test |
| FR-065-AC-5 | Exported series carry only the `key`, `ticket`, `role`, `model`, `harness`, `born` and `kind` labels and the retention is exported; a `retention_seconds` below the minimum is refused; an unreadable source sets `ix_session_cost_source_up` to 0; a missing directory sets it to 1 with no usage; exceeding `max_series` sets it to 0 without adding series; a 0 stays for `down_hold_secs`, across a restart, before it returns to 1. | Test |
| FR-065-AC-6 | After a restart from the persisted state, lines appended while the collector was stopped are counted once and earlier lines are not counted again; on a first run existing lines are not counted; a partial trailing line is counted only after it is completed; a file that changes after its series left the retention is counted only beyond its read position; a file shorter than its read position counts nothing and holds the source down. | Test |
| FR-065-AC-7 | A ticket attached to a pull request merged in the window yields a row with the merged pull request, token kinds, calls, dispatches, mean first-call input and mean context per call by role, model and harness, and notional cost from the price table, where usage is the counter value at the end minus the value at the start, a series born inside the range counts its whole value, and a series dropped after its retention and born again counts only its new life; a model without a price has tokens and a null cost with its reason; a merged ticket with no usage series, or with a counter that went down, stopped being served or has no starting value, has null tokens and cost with the reason. | Test |
| FR-065-AC-8 | `cost.prices` replaces the default price table and `cost.lookback` sets the usage range; an absent `cost` uses the stated defaults. | Test |
| FR-065-AC-9 | A failed query, a harness source below 1 or absent in the lookback, an exporter instance seen in the lookback with no sample at the snapshot, a lookback not below the served retention less one day or no served retention, a counting start after the lookback start, or an unreadable pull-request or attachment source makes the family unavailable with a reason and no rows, never zero; a counter that cannot be read exactly makes only its own row unavailable. | Test |
| FR-065-AC-10 | Usage with no ticket is reported in `overhead` rows by tracker key, role, model and harness with tokens per day, and is not added to any pull-request row; a key the program shares with another registered program is listed in `shared_keys`, and an unreadable registry is reported in `shared_keys_reason` without changing the rows. | Test |
| FR-065-AC-11 | `retro cost-local` over synthetic session files counts only calls whose line time is inside `[since, until)` with the collector's attribution and request identity, writes no collector state, accepts duration, date and timestamp bounds, and makes the report unavailable with no rows when a source cannot be read, a call has no timestamp, or the program registry cannot be read. | Test |
| FR-065-AC-12 | The local report states that it covers this host only and its window; with Linear and GitHub readable it lists each ticket's pull requests merged in the window and reports a merged ticket with no local usage as unavailable; with either unreadable it still reports every ticket with usage and marks `pull_request_join` unavailable with the reason; it reports overhead of the program's keys only and lists shared keys. | Test |
| FR-065-AC-13 | A configuration with no scopes, a `session_cost` object and `programs` loads in cost-only mode, with any number of programs including more than 16; its tracker keys are the `linear_team` keys of the named programs resolved from the program registry, with an empty `scopes` list read as absent. | Test |
| FR-065-AC-14 | A configuration with neither scopes nor `session_cost`, cost-only mode without `programs`, a repeated or unregistered program, a program without `linear_team`, a key other than `version`, `listen`, `activity_interval_seconds`, `session_cost` and `programs` in cost-only mode, `programs` with scopes, or scopes without `state_path` is refused. | Test |
| FR-065-AC-15 | An exporter started in cost-only mode serves only `ix_session_*` series on `/metrics` and constructs no team collector or tracker worker, so it opens no team journal and makes no tracker or GitHub request. | Test |
| FR-065-AC-16 | A series dropped after the retention is appended to the durable record file before it leaves the state, readable with its labels, tokens, calls and dates, a series life written twice reads once as the later record, a torn line is skipped and the next append starts on its own line, and a record that cannot be written keeps the series and fails the pass. | Test |
| FR-065-AC-17 | Each durable record is a `token-record/2` line that names its `host` and the tickets it served, refuses an unknown field when read, and is read by the factory ingest ([FR-088](./FR-088-factory-event-log.md)) as one `usage_recorded` event whose id is the series, its `born` and its end, so a series read live and later from the records is one event. | Test |

## Dependencies

- **Upstream**: [FR-024](./FR-024-retro-snapshot.md), [FR-026](./FR-026-retro-unavailable-not-zero.md), [FR-033](./FR-033-team-flow-effort-export.md).
