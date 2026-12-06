---
id: FR-053
title: Parse every outside fleet source through one checked adapter
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-034"
    type: constrains
---
# FR-053: Parse every outside fleet source through one checked adapter

## Description

Fleet status reads output that other tools produce: Herdr, Codex, Claude Code, ix-build and
the relay. Each source SHALL have exactly one adapter in ix-board. Only that adapter SHALL
parse the source's output. An adapter holds a written contract for the output: the shapes it
accepts and the facts it produces from them. Output that breaks the contract SHALL produce a
named violation, never a guessed fact. The `ix-board fleet contracts check` command SHALL run
every adapter against live output on every host, so a producer's format change is reported on
the day it lands.

## Sources

| Source | Interface | Contract |
|---|---|---|
| `herdr_list` | `herdr agent list`, `tab list`, `workspace list` and `machine list --json` (JSON) | Unknown fields are accepted. A missing required field or undecodable JSON is `herdr_list_decode`. Agent required fields are `pane_id`, `agent`, `agent_status`, `tab_id`, `workspace_id` and `cwd`. `agent_status` is the closed set `working`, `idle`, `done`, `blocked`, `unknown`; any other value is `herdr_agent_status_unknown`. |
| `herdr_pane` | `herdr agent read <pane> --lines N` (text) | The output is plain text, or exactly one Herdr error object `{"error":{"code","message"},"id"}` when the whole output parses as that object. Any other output, including text that begins with `{`, is plain text. An error object yields unknown pane facts with the Herdr error code. Plain text is checked with the line grammar below. |
| `codex_rollout` | `~/.codex/sessions/**/rollout-*.jsonl` | Declared record types are `session_meta`, `event_msg`, `response_item`, `turn_context`, `token_usage_record` and `compacted`. Declared `event_msg` types are `task_started`, `turn_started`, `task_complete`, `turn_complete`, `turn_aborted`, `task_cancelled`, `token_count`, `item_completed`, `collab_waiting_begin` and `collab_waiting_end`; declared `response_item` types include `function_call`, `function_call_output`, `custom_tool_call` and `custom_tool_call_output`. Other record and event types are counted, not fatal. A line that is not a JSON object with a `type` is `rollout_record_decode`. A window that starts at the file head without a first `session_meta` record is `rollout_session_meta_missing`. A turn close whose turn was not opened is `rollout_turn_close_without_open`. |
| `claude_transcript` | `~/.claude/projects/**/<session>.jsonl` | Declared record types are `user`, `assistant` and `system`; other types are counted. A line that is not a JSON object with a `type` is `transcript_record_decode`. A `user` or `assistant` record without `sessionId` or `timestamp` is `transcript_identity_missing`. A typed user prompt opens immediately; an `isMeta` user record or one containing `<task-notification`, `<agent-message` or `<cross-session-message` is a pending opener until an assistant record confirms the turn, using the pending record's timestamp. A `turn_duration` may close a pending opener without an assistant. Local command records (`<command-name>`, `<command-message>`, `<local-command-stdout>`, `<local-command-stderr>`, `<local-command-caveat>`) never open or pend a turn. An assistant record opens a turn when none is open and no pending opener exists. None of these records restarts an open turn. A Head window reports `transcript_turn_close_without_open` when a `system` `turn_duration` has no open turn or pending opener; a Tail window may start with a close whose opener is outside the window. |
| `ix_build` | `ix-build status` (JSON) | Request rows decode into the shared ix-build request projection plus `owner`. Undecodable status JSON, a missing `requests` array or an undecodable row is `ixbuild_status_decode`. The owner is `user@host:label` or an exact `host:workspace:tab` lane address; any other shape is `ixbuild_owner_shape` and keeps the raw owner. |
| `relay` | Relay registrations, activity events and the blocked series | Records decode through the relay-core types. A record that does not decode is `relay_record_decode`, one violation per record. |

A turn-pairing rule applies only where the window can show the open: in a window that starts at
the file head every close needs an open turn or pending opener; in a tail window the first close
before an in-window open or pending opener is accepted, because its open may lie before the window.

### Pane line grammar

The complete `herdr pane list` inventory also contains ordinary shell panes. Their required
`agent` field is absent or null; the remaining identity fields and `agent_status` retain the list contract.
`herdr agent list` continues to require a string harness. Shell panes remain in the complete
inventory so a registration's existing pane cannot be mistaken for closed history.

The pane adapter is given the harness kind from the Herdr agent list. It locates the bottom
status region and classifies every line in it as one declared kind. An unclassified line in the
region is `pane_grammar_violation`; it is never skipped. A Codex or Claude pane with no prompt,
dialog or queued-input anchor is `pane_anchor_missing`.

- **Codex region.** The composer prompt line (`›` at column 0) and everything below it, plus the
  lines above it up to and including the live status line. Kinds below the prompt: `prompt_input`
  (the draft's continuation lines), `blank`, `model_line` (the line above the composer hint) and
  `composer_hint` (`? for shortcuts`, `← for agents`, or `enter/esc latest · ? shortcuts`,
  optionally prefixed with `New activity · `, or `New activity · esc latest`). A typed draft may
  hide the hint; a final indented `GPT-` model/directory line remains `model_line` before any
  trailing padded notices or collapsed-row markers. Kinds above the prompt: `blank`, `notice`
  (a right-aligned line indented by at least 20 columns), `stream_warning`, `codex_error` (`■ `),
  the queued-input block (`queued_header`, `queued_input`, `queued_hint`), `tip` (`└ Tip:`),
  `terminal_detail` (`└ ` under the status line) and the status line. The status line has the
  form `• <label> (<elapsed> • esc to interrupt)`, optionally followed by
  `· <n> background terminal(s) running · /ps to view · /stop to close`, singular or plural. Label
  `Waiting for background terminal` is `codex_waiting_terminal`; any other label is
  `codex_working`. A column-0 `• ` line that contains `esc to interrupt` but does not fit this
  form is a violation. An optional `/ps` and `/stop` hint may be clipped with `…` only when
  the visible text is a prefix of the known hint; the label, duration and terminal count must
  be complete. A `└` block whose head is a transcript cell, not a status line, ends the
  region and belongs to the transcript.
- **Claude region.** The prompt box between two `rule` lines (a horizontal rule, optionally
  carrying the session name), the lines below it and the lines directly above it. Kinds:
  `prompt` and `prompt_input` inside the box; `claude_footer` (the mode line, such as `⏵⏵ …`,
  `⏸ …` or `? for shortcuts`), `background_list` (`● main`, `⏺ main` and `◯ <agent>` rows) and
  `blank` below it; `notice`, `blank` and `claude_spinner` above it. A spinner line starts with a
  spinner glyph and reads `<verb>…` (active), `<verb>ed for <elapsed>` with optional `· done <time>`
  and `· <n> … still running`, or `Waiting for <n> background agent(s) to finish` (active).
- **Display chrome.** `↓ <positive integer> more` is a `notice`, with no inferred worker count.
  A right-side column separated by a vertical border is outside the pane when a blank-left
  row establishes that border column and the parsed line has at least 20 spaces before it.
  A trailing empty right border retains the existing resized-box treatment.
- **Dialogs.** `dialog_question` (a question line ending in `?` directly above the options),
  `dialog_option` (numbered options, optionally selected with `›` or `❯`) and `dialog_hint`
  (`esc to cancel`, `enter to confirm`, or `enter select · esc back`) form a dialog anchor in
  either harness.
  Claude remote-control setup is also a dialog when its complete `Spawn mode for this project:`
  block contains the `same-dir` and `worktree` choices and ends with `Choose [1/2] (default: 1):`.
  Setup yields neither an agent composer prompt nor background-work facts.

The adapter reports, as facts: the Codex status kind with its elapsed seconds and background
terminal count; the Claude spinner and whether it is active; the Claude background-task count
from the footer and the background-list rows; and any dialog question. A fact absent from the
region is absent, never a negative fact.

### Facts, violations and versions

Every fact an adapter produces is `Known(value, observed_at)` or `Unknown(reason)`. A violation
carries `source`, `rule` and a bounded, redacted `sample` of the offending output, and yields
`Unknown(contract_violation)` for every fact that output would have produced; it never yields a
default, a false or a zero. Fleet status reports each violation as a row defect naming the
source and rule.

Each adapter records the producer version of its sample: `herdr --version`, `codex --version`
(and the rollout's `cli_version`), the Claude Code `version` field of the transcript, and
`ix-build --version`. Each contract lists the versions its fixtures were captured from. An
unlisted version is a notice, not a failure: the grammar still decides.

Fixtures live under `tests/fixtures/contracts/<source>/<version>/` and hold real captured,
redacted output. Every fixture SHALL parse with zero violations; mutated fixtures SHALL produce
the named violation and unknown facts. A new producer version adds captures; it does not change
a parser without them.

### Contracts check

`ix-board fleet contracts check [--host H] [--json]` reads every configured host the way
`fleet status` does (locally or over ssh), captures each source, runs the adapters and prints,
per host and source, the producer version, the sample count, the violations with rule and
redacted sample, and notices for unlisted versions. Relay records are checked once per run.
A source that cannot be captured is reported with its reason and counts as a failure. The
command exits 0 when every source was captured with no violation, 1 on any violation or capture
failure, and 2 for invalid arguments, including a `--host` that names no configured host.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-053-AC-1 | Each source in the table has one adapter module, and the fleet collectors parse that source only through it. | Inspection |
| FR-053-AC-2 | Every captured pane fixture classifies every status-region line with zero violations, including Codex `Waiting for background terminal` with singular and plural terminal counts, a `Working` status with a terminal count, `└` detail and `└ Tip:` lines, a weekly-limit notice, the Claude spinner, footer and background list; an injected unknown line in the region, or a malformed `esc to interrupt` status line, is `pane_grammar_violation`, and a pane with no anchor is `pane_anchor_missing`. | Test |
| FR-053-AC-3 | The pane adapter reports the Codex status kind, elapsed seconds and terminal count from the status line when `└ Tip:` lines follow it, the Claude background-task count, and dialogs; pane text that begins with `{` is plain text, and only output that is exactly the Herdr error object is read as an error. | Test |
| FR-053-AC-4 | Owners of the form `user@host:label` parse into `BuildOwner { user, host, label }`; an exact `host:workspace:tab` lane address matches only that lane, case-insensitively; owners of any other shape are `ixbuild_owner_shape` with the raw owner kept, and the build facts they would have produced are unknown, never zero. | Test |
| FR-053-AC-5 | Herdr list fixtures parse with zero violations; an agent with a missing required field is `herdr_list_decode` and an unlisted `agent_status` value is `herdr_agent_status_unknown`. | Test |
| FR-053-AC-6 | Codex rollout and Claude transcript fixtures parse with zero violations and report the open turn, newest record time, open tool calls and producer version; a head window without `session_meta` and a Head-window turn close with no preceding turn-opening record are named violations; unknown event types are counted and are not violations. | Test |
| FR-053-AC-7 | A violation carries source, rule and a bounded redacted sample, and the facts it covers are `Unknown(contract_violation)`. | Test |
| FR-053-AC-8 | Each adapter records the producer version; a version with no fixture directory is a notice and does not fail the check. | Test |
| FR-053-AC-9 | `fleet contracts check` on a host whose sources match the fixtures exits 0; with an injected violation it exits 1 and names host, source and rule in text and JSON; an unknown `--host` exits 2. | Test |
| FR-053-AC-10 | Relay activity events and registrations that do not decode are `relay_record_decode`, one per record, and decodable records are unaffected. | Test |

## Dependencies

- Herdr 0.9.1, codex-cli 0.171.0 and 0.172.0, Claude Code 2.1.332 and ix-build 0.2.0 are the
  producer versions of the first fixtures.
- [FR-034](./FR-034-fleet-lane-status.md) consumes the facts and turns violations into row
  defects.
