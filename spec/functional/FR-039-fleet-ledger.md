---
id: FR-039
title: Record fleet state durations, idle minutes and actions in a SQLite ledger
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-034"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-033"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-067"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-068"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-071"
    type: depends_on
---
# FR-039: Record fleet state durations, idle minutes and actions in a SQLite ledger

## Description

Each `fleet status` and `fleet tick` run SHALL append to a schema-versioned SQLite
ledger stored outside project git work trees, using the atomic-commit journal pattern
of [FR-033](./FR-033-team-flow-effort-export.md). The ledger lets an evaluator and
a director count idle minutes and time-to-action from stored facts.

## Behavior

Tables (version 1): `lane_interval` (lane, host, class, reason, started_at,
ended_at, focus), `idle_minutes` view (lane, host, day, minutes per non-WORKING
class, and minutes while ready work existed), `action` (id, tick id, kind, lane,
project, requested_count, emitted_at, executed_at, resolved_at), `defect`, `assignment_history`,
`ground_truth_sample` (lane, time, active or inactive, derived from hook events; at tick `t` the command writes labels for `t-W` and never for `t`, because truth at a time needs events up to `W` later; [FR-040](./FR-040-fleet-calibrate.md)), `calibration_run`,
`audit_sample`, `saturation_sample` ([FR-041](./FR-041-fleet-saturation.md)),
`tick` (id, started_at, committed_at), `run` (sequence, kind, `relay_ms`, `host_ms`, `relay_unavailable`, and the `tick_interval_s`, `cycle_interval_s` and `grace_s` in force) and `host_tick` (run sequence, host, relay time, lanes, working and not working lanes: the per-host figures of [FR-034](./FR-034-fleet-lane-status.md), written by every run that reads the relay). A `need_ready_tickets` action stores its owning `project`, current positive `requested_count`, first `emitted_at` and `resolved_at` tick when the deficit clears; other action kinds leave the new fields empty. A run whose relay read failed stores the host clock in `host_ms` with `relay_unavailable` set and `relay_ms` empty, writes no `lane_tick` or `host_tick` row, closes no defect and prunes nothing, so host time never enters a relay-time column. The interval and grace are stored per run so views score each run with the configuration that was in force when it was written.

- **Writers.** A writer SHALL hold an exclusive single-writer lock and assign a
  monotonic sequence number to its run; a concurrent run waits up to a bounded time
  and then fails without writing. Intervals are closed in sequence order.
- **Cadence and gaps.** The tick interval is configured (default 5m). The gap rule
  applies at tick cadence: when no committed tick exists for more than twice the
  tick interval, the span is recorded as a gap interval, never as the prior class.
  An ad-hoc `status` run appends observations and does not alter the gap rule.
- **Time.** All times are relay server time ([FR-034](./FR-034-fleet-lane-status.md)).
- **Time to action.** The command computes `executed_at` as the first transition of
  the target lane into the action's expected state after emission: `push_next_ticket`
  expects the lane focus ([FR-037](./FR-037-fleet-focus-and-drift.md)) to match the pushed ticket, `resend_order` expects an
  `Acted` receipt for the resent order, `answer_dialog` expects the lane out of BLOCKED after an
  `answer_dialog` action was emitted (a fallback to `escalate_block` is not execution) and
  `investigate_lane` expects a determined class (neither UNKNOWN nor UNREACHABLE) with no
  lane-scoped evidence defect ([FR-038](./FR-038-fleet-tick.md)). Only positive evidence sets
  `executed_at`: a `push_next_ticket` is executed when the lane is WORKING with its derived focus on the
  pushed ticket (the head of its FR-072 list), never for any WORKING lane. Storing the pushed ticket on the action row and settling `executed_at` in a later tick within the focus window is deferred to SWM-255; until then a push is judged only in the tick its condition resolves, against the list head of that tick, so an execution can be missed but is never falsely credited. `resend_order` is deferred to SWM-255 (the `Acted` receipt join): until it lands a
  `resend_order` has no `executed_at`.
  A lane already in the expected state at emission does not count. An action aimed
  at a lead or a project (`escalate_*`, `need_ready_tickets`, `fix_source`) has no
  `executed_at` and resolves when its condition clears. Time-to-action is the elapsed time from a lane entering a
  non-WORKING class to the first run in which it is WORKING.
- **Integrity.** Each run commits atomically; a crash leaves the previous state.
  The default location is the user state directory, overridable by configuration,
  and a path inside a git work tree is refused unless the enclosing root is the resolved `HOME` directory and the resolved path is untracked and under the XDG state or data directory. The directories default to `~/.local/state` and `~/.local/share`, with absolute `XDG_STATE_HOME` and `XDG_DATA_HOME` overrides. Tracked paths (even when missing from the working tree) and nested project work trees are always refused. A documented read-only `fleet ledger query`
  command and direct SQLite read serve the evaluator. An unsupported schema version
  is refused without rewriting. Retention is configurable and prunes by age.

### Schema version 2: evidence for the role specs

Version 2 adds the tables below and the columns named for existing tables. The
migration from version 1 is additive and keeps every row. The dev-team
orchestrator and minder role specs evaluate their rules by query references
`ledger.<name>`; each reference resolves to a read-only view named `<name>`
in the ledger, defined here or in the requirement named with it, so an
evaluator reads stored facts and computes nothing itself. The ledger holds
these records so that one store joins them to lane intervals, actions and ticks
under one retention rule; the relay holds transport records of bounded age only.
Capacity discovery history and its saturation/throttle evidence are exempt from
age pruning: role-spec evaluations and the current sustainable level depend on
the complete capacity history.

### Schema version 3: capacity measurement provenance

Version 3 adds a `source_basis` JSON object to `capacity_step` and
`capacity_step_lane_output`. It stores each measurement's availability, source,
reason, coverage and observation time. The migration from version 2 is
additive, preserves all rows and defaults provenance to an empty object only
for historical records that predate this evidence. Newly recorded steps must
include a basis for every field, including unavailable fields; a measurement
with under 90% coverage is null with a reason, never a substituted zero. The
capacity status JSON exposes these values and bases together. [FR-041](./FR-041-fleet-saturation.md)
defines the capacity fields and their source contracts.

### Schema version 4: resumable capacity holds

Version 4 adds `capacity_window`, a single open hold per discovery run. It
persists the step number, repeat reference, host, lane count, lane-added time
and ramp-up end so a later orchestrator invocation can collect measurements
through the injected capacity measurement source. A successful measurement
and its lane-attributed output commit before the open hold is removed. The
migration from version 3 is additive and preserves prior rows.

### Schema version 6: capacity history and planner ready-buffer action facts

Version 6 completes the capacity-history schema in [FR-041](./FR-041-fleet-saturation.md)
and adds nullable `project` and `requested_count` columns to `action`. The migration
is additive and preserves historical action rows. A `need_ready_tickets`
row uses these columns while retaining its first `emitted_at` and the condition-clear
`resolved_at` timestamps; other action kinds leave them empty.

| Table | Columns | Written by |
|-------|---------|------------|
| `plan_coverage_tick` | tick id, `unowned_ready_count`, `short_queue_count`, `stale_assignment_count`, `unavailable_lists` | `fleet tick` ([FR-036](./FR-036-fleet-plan-coverage.md)) |
| `plan_coverage_gap` | gap id, `kind` (`unowned_ready`, `short_queue`, `stale_assignment`), subject (ticket or lane), detail, `opened_tick`, `opened_at`, `closed_tick`, `closed_at` | `fleet tick` ([FR-036](./FR-036-fleet-plan-coverage.md)) |
| `lane_tick` | run sequence, `source` (`status` or `tick`), tick id (empty for a `status` row), lane, host, class, reason, `remaining_assigned`, `ready_work_available`, `observed_ms` (relay time of the run), evidence | `fleet tick` and `fleet status`; a `status` row leaves `remaining_assigned` and `ready_work_available` empty |
| `drift_finding` | finding id, lane, rule, focus, `opened_tick`, `opened_at`, `closed_at`, evidence times | `fleet tick` ([FR-037](./FR-037-fleet-focus-and-drift.md)) |
| `assignment_history` (extended) | adds `order_id`, `expect_ticket`, `sent_at`, `deadline_at`, `result` (`pending`, `confirmed`, `acted_not_focused`, `ack_expired`, `timed_out`), `result_at`, `confirm_latency_s` (empty for an unconfirmed result), `focus_at_deadline`, `sender_role`, `sender_addr` | `fleet assign` ([FR-035](./FR-035-fleet-assign.md)) |
| `order_focus_at_deadline` | `order_id`, `sender_role` (`orchestrator`, `minder`, `other`), `sender_addr`, lane, `expect_ticket`, `deadline_at`, `focus_ticket`, `focus_state`, `outcome` (`confirmed`, `acted_not_focused`, `ack_expired`, `timed_out`), `followup_at` | `fleet assign`, plus `fleet tick` and `fleet status` for externally sent orders exposed by the relay expired-order index |
| `action` (extended) | adds `severity`, `due_by`, `target_role` (`lane`, `lead`, `orchestrator`, `planner`, `host`), `target_addr`, `condition_started_at`, `parent_action_id`, `rung` (0 to 3), `project` and `requested_count` | `fleet tick` ([FR-038](./FR-038-fleet-tick.md)); SWM-217 writes `need_ready_tickets` rows with project/count |
| `action_send` | `action_id`, `sent_at`, `sender_addr`, `recipient_addr`, unique receipt id | `fleet tick` and `fleet status`, matched from queued relay receipts by the configured minder sender and recipient; one receipt satisfies at most one action, oldest action first |
| `tick` (extended) | adds `session_addr` and `session_role` | `fleet tick` |
| `session_turn` | `session_addr`, `session_role`, `started_at` | `fleet tick` and `fleet status`, from hook `prompt` events of the configured minder and orchestrator addresses. **Deferred to SWM-255**: not written yet |
| `cycle_event` | `cycle_id`, `session_addr`, `started_at`, `ended_at`, `ended_reason` (`ended`, `superseded`), `interval_s` | `fleet cycle` ([FR-044](./FR-044-fleet-cycle-and-dialog-answer-log.md)) |
| `cycle_missed` | `session_addr`, `last_ended_at`, `expected_by`, `detected_at` | `fleet tick` (below). **Deferred to SWM-255**: not written yet |
| `defect` (existing, columns fixed) | `defect_id`, `source`, `host`, `lane`, `kind`, `first_seen_at`, `closed_at`, `routed_ticket`, `routed_at`; `first_seen_at` is relay time and is empty for a defect first seen in a run without relay time, whose host clock is kept in `first_seen_host_ms` | `fleet status` and `fleet tick` |
| `dialog_answer` | see [FR-044](./FR-044-fleet-cycle-and-dialog-answer-log.md) | `fleet answer-log record` |
| `capacity_run`, `capacity_window`, `capacity_step`, `capacity_step_lane_output`, `capacity_level`, `capacity_event`, `host_output_sample`, `saturation_sample`, `capacity_throttle_sample`, `capacity_overload_state` | see [FR-041](./FR-041-fleet-saturation.md) | `fleet capacity`, `fleet saturation collect` and `fleet tick` |

### Schema version 7: role-spec metric producers

The additive version 7 migration adds relay order snapshots and sender/session
attribution needed by role metrics, and creates `host_build_pause_interval`
for a future pause producer. Planner requests already use the version 6
`action.project` and `action.requested_count` columns; these remain nullable,
and `need_ready_tickets` rows leave `action.lane` NULL. Emission and resolution
times remain relay milliseconds. No build-pause producer exists yet, so an
evaluator reports that metric as not applicable with reason `no pause producer`,
never as zero. The migration recreates views transactionally and preserves all
version 6 rows. Each query below is read-only and available through
`fleet ledger query <name>`.

| View | Rows and measure |
|------|------------------|
| `idle_capacity_minutes_with_ready_work` | One row per UTC day; `slot_minutes` sums valid IDLE lane spans with ready work across hosts |
| `time_to_action_p90` | One row per UTC day; `p90_minutes` is nearest-rank p90 from the beginning of a non-WORKING episode to its next WORKING transition; the view includes all due episodes and returns NULL with a non-zero `unbounded_count` if any episode has no observed transition |
| `assignment_confirm_latency_p90` | One row per UTC day; nearest-rank p90 of sent assignment confirmation latencies after deadline; includes unconfirmed assignments as unbounded and returns NULL with a non-zero `unbounded_count` if any are present |
| `drift_lane_minutes_share` | One row per UTC day; `share_percent` is lane-minutes with an open `not_assigned`, `not_in_plan` or `priority_inversion` finding over valid WORKING lane-minutes |
| `missed_idle_minutes` | One row per lane, host and UTC day; `minutes` sums valid IDLE spans with `remaining_assigned > 0` |
| `detection_to_action_p90` | One row per UTC day; nearest-rank p90 of all lane-targeted actions; an action without `executed_at` is unbounded and makes the p90 NULL with a non-zero `unbounded_count` |
| `blocked_lane_minutes` | One row per lane, host and UTC day; `minutes` sums valid BLOCKED spans |
| `idle_lane_minutes_during_build_pause` | Unavailable until a build-pause producer exists; returns NULL `minutes`, `available=0`, and `unavailable_reason='no pause producer'` |
| `need_ready_tickets_actions` | `need_ready_tickets` action rows with tick, `action.project`, requested count, target role/address and emission time; `action.lane` is NULL for these rows |
| `need_ready_tickets_due` | Planner requests with project and requested count, keyed at `emitted_at + 24h` |
| `need_ready_tickets_without_planner_order` | `need_ready_tickets` actions with no recorded send to the target planner |
| `relay_order_snapshot` | One all-orders read attempt, with relay observation time, requested enqueue-time window, source complete-coverage boundary, availability, reason and skipped row count |
| `relay_order` | Verbatim order fields from every page in a complete relay snapshot, including `deadline_at`, `enqueued_at`, `acted_at`, `expired`, and stored `state` |
| `lane_orders_due` | Orders whose source `deadline_at` is at or before the complete snapshot observation time and that have no later order to the same lane enqueued before their deadline; uses source `enqueued_at` to determine order sequence and emits `available=0` with the latest source reason when the read is incomplete |
| `lane_orders_not_taken_up` | Due orders where Relay reports `expired=1` and no `acted_at`; the same later-order rule applies, and incomplete snapshots emit the same unavailable sentinel |
| `failed_probe_ticks` | Failed probe defects with host, source, first-seen time and matching tick when present |
| `probe_failure_without_routed_defect` | Failed probe defect rows with no routed ticket |
| `session_turn_rows` | Prompt turns attributed to configured sessions, readable by address and role with `started_at` and relay-time `at_ms` |

`fleet ledger route-defect <defect-id> <ticket> --at-ms <relay-ms>` writes a
one-time ticket relation for an open `probe:%` defect. The caller supplies the
relay timestamp; an absent, already-routed or non-probe defect is refused.

Duration views exclude spans longer than twice the tick interval, matching the
ledger gap rule. Percentiles use nearest-rank `ceil(0.9 * n)` independently per
UTC day. `--since` filters each view by its UTC day or event `at_ms`.

- **Gap rows.** A `plan_coverage_gap` row is opened by the first tick whose report
  contains the gap and closed by the first later tick whose report does not. A
  tick whose list is `unavailable` neither opens nor closes the gaps of that list.
  `open_cycles` of any row with an open time and a close time is
  `max(1, ceil((close_or_now - open - grace) / cycle_interval))`, where `cycle_interval`
  is the configured orchestrator cycle (default 10 minutes, the same value
  `fleet cycle` records as `interval_s`) and `grace` is one cycle of phase plus one tick of
  lag (default `cycle_interval` plus the tick interval, configurable). The grace exists because a gap
  can open just after a cycle began and the tick that reports its closing runs up to a tick after the
  orchestrator acts; an orchestrator that acts in its next cycle must read as 1, not as late. `close_or_now` is the close time, or
  the evaluation time while the row is open. Cycles are counted on this clock, not
  from `cycle_event` rows, so an orchestrator that stops running cycles cannot
  hold the count down: with the default 10 minute cycle and 5 minute tick (grace 15 minutes) a row closed within 25 minutes of opening counts 1 and one open for 26 minutes counts 2. The role specs' thresholds of at most 1
  cycle therefore mean "closed within one cycle plus the grace", that is, acted on in the orchestrator's next cycle. The orchestrator's own cycles
  are still recorded as `cycle_event` rows; `fleet tick` writes a `cycle_missed`
  row when the configured orchestrator session has no `cycle_event.ended_at`
  (or, with a cycle open, no `ended_at` after `started_at`) for more than twice
  `interval_s` (`expected_by` is the last end plus twice the interval), once for each such span, and the
  `cycle_missed` rows count against the orchestrator.
- **Ready work per lane.** `ready_work_available` is true for a lane in a tick when
  the lane has a remaining assigned ticket, or when an unowned ready ticket in
  the same tick's plan-coverage report belongs to a team or project the lane is
  eligible for (the lane's configured teams and projects; a lane with none
  configured is eligible for all).
- **Run rows.** `lane_tick` rows are written by every committed `fleet status` and `fleet tick` run with the run's `source`. The views read `lane_tick_rows`, which keeps one row per lane per `observed_ms`, a `tick` row winning over a `status` row of the same relay time, so a status run and a tick at the same time never count twice. A `status` row leaves `ready_work_available` empty, so it never counts as ready work. Retention prunes an interval-like row (a gap, finding, action, cycle or capacity level) by the time it closed, so a row that is still open is never pruned.
- **Order focus at the deadline.** `fleet assign` records its order and outcome
  directly. For externally sent orders, the first `fleet tick` or `fleet status`
  after an unacted order expires records the relay's `expired_orders` entry,
  including its source deadline; the sender role is resolved from
  `[fleet_tick].orchestrator` and `[fleet_tick].minder`, otherwise `other`.
  The expiry API exposes only unacted orders and reports truncation, skipped
  rows, and its indexing start. The command emits a ledger defect when that
  coverage is incomplete; it does not infer an ack deadline for acted external
  orders because receipt events do not carry one. `focus_ticket` is the lane's
  derived focus ([FR-037](./FR-037-fleet-focus-and-drift.md)) computed with the
  focus window ending at `deadline_at`, not at the run time. `followup_at` is
  the relay time of the first later order or message from the same sender session
  to the lane or its lead, and stays empty until one exists.
- **Action sends.** `action_send` rows join an action to the relay receipt of the
  message that carried it, matched by sender address (the configured session
  address of the executing role), recipient address and time after `emitted_at`,
  because receipts carry no message body. One receipt satisfies at most one
  action: when several open actions share a recipient, receipts are matched in
  order of `emitted_at` then rung, oldest action first, so one message cannot
  mark both a rung 0 action and a later rung sent. A run records a send once.
- **Session attribution.** `fleet tick` records the address of the session that ran
  it (the `--session` value, else the relay-resolved caller address) and the role
  configured for that address (`minder`, `orchestrator` or `other`). A run from an
  address with no configured role records role `other`.

Role-spec query views owned by this requirement (the capacity views are defined
in [FR-041](./FR-041-fleet-saturation.md); `answer_dialog_latency_max` and
`dialog_answer_violations` in [FR-044](./FR-044-fleet-cycle-and-dialog-answer-log.md)):

| View (`ledger.<name>`) | Definition |
|------|------------|
| `lanes_with_ready_work` | `lane_tick` rows with `ready_work_available` |
| `plan_coverage_gap_rows` | `plan_coverage_gap` rows |
| `plan_coverage_gap_open_cycles_max` | maximum `open_cycles` over `plan_coverage_gap` rows |
| `short_queue_open_cycles_max` | the same, for `kind` `short_queue` |
| `idle_lane_with_ready_work_ticks` | `lane_tick` rows with class `IDLE` and `ready_work_available` |
| `idle_lane_episode_with_ready_work_max` | longest run of consecutive `lane_tick` rows of one lane in `idle_lane_with_ready_work_ticks`, as `open_cycles` from its first tick to the end of its last tick |
| `drift_findings` | `drift_finding` rows |
| `drift_finding_open_cycles_max` | maximum `open_cycles` over `drift_finding` rows |
| `drift_lane_minutes_share` | minutes of `drift_finding` overlapping `lane_interval` class `WORKING`, over all `WORKING` lane minutes |
| `assignments_sent` | `assignment_history` rows with `sent_at` |
| `unconfirmed_assign_results` | `assignment_history` rows with `result` in `acted_not_focused`, `ack_expired`, `timed_out` |
| `unconfirmed_assignments_without_followup` | rows of `unconfirmed_assign_results` with no orchestrator action within one `cycle_interval` after `result_at`: a later `assignment_history` row for the lane (a re-assignment), or an `action_send` whose sender is the orchestrator address and whose recipient is the lane or its lead. The tick's automatic `resend_order` action is not an orchestrator action and does not count |
| `assignment_confirm_latency_p90`, `assignment_confirm_latency_max` | p90 and maximum of `confirm_latency_s` over `assignments_sent` whose deadline has passed. An unconfirmed row has no latency and counts as unbounded: the view returns an empty value with a non-zero `unconfirmed` count whenever the p90 rank (or, for the maximum, any row) is unconfirmed, and the evaluator treats an empty value as a violation, never as the deadline length |
| `ladder_rungs_emitted` | `action` rows with `rung` 1 to 3, plus the `rung` 0 row of each condition that has a ladder |
| `escalation_rung` | `ladder_rungs_emitted` joined with `action_send`: action id, `condition_started_at`, `rung`, `target_role`, `target_addr`, `emitted_at`, `sent_at` |
| `orchestrator_rungs_emitted` | `ladder_rungs_emitted` with `target_role` `orchestrator` |
| `orchestrator_rung_open_cycles_max` | maximum `open_cycles` between `emitted_at` and `resolved_at` of `orchestrator_rungs_emitted` rows; the condition clearing resolves the rung |
| `escalation_rung_send_latency_max` | maximum of `sent_at - emitted_at` over `escalation_rung`, in tick intervals, an unsent row measured to the evaluation time |
| `escalation_rungs_suppressed` | `escalation_rung` rows with no `sent_at` after `due_by` |
| `defect_rows` | `defect` rows: id, source, host, lane, kind, `first_seen_at`, `closed_at`, `routed_ticket`, `routed_at` |
| `idle_lane_episodes_with_ready_work` | one row per episode counted by `idle_lane_episode_with_ready_work_max`: lane, `start_ms`, `end_ms`, ticks and `open_cycles`, computed with the interval and grace of the run that ended the episode |
| `lane_tick_rows` | `lane_tick` rows deduplicated by relay time as in the Run rows rule, with the interval and grace of their run; the base of the `lane_tick` views |
| `lane_span` | each `lane_tick_rows` row with the relay time of the lane's next row, the span `idle_minutes` sums; a span longer than twice the run's tick interval is a gap and yields no minutes |
| `add_lane_action_open_cycles_max` | maximum `open_cycles` between `emitted_at` and `resolved_at` of `add_lane` actions |
| `cycle_missed` | `cycle_missed` rows |
| `act_on_undetermined_actions`, `push_next_ticket_actions`, `answer_dialog_actions`, `escalate_block_actions`, `add_lane_actions` | `action` rows of that `kind` |
| `act_on_undetermined_unexecuted_ticks` | per action, the number of later committed ticks that emit it again with no `action_send` row and no `executed_at` |
| `minder_addressed_actions` | `action` rows with `target_role` `lane` or `lead` |
| `tick_actions_unexecuted_by_minder` | `minder_addressed_actions` past `due_by` with no `action_send` row and, for `answer_dialog`, no `dialog_answer` row |
| `minder_turns_without_committed_tick` | `session_turn` rows of role `minder` with no `tick` row of the same `session_addr` committed from the turn start to one tick interval later |
| `minder_orders_unconfirmed_at_deadline` | `order_focus_at_deadline` rows with `sender_role` `minder` and `outcome` other than `confirmed` |
| `unconfirmed_orders_not_resent_or_escalated` | those rows with no `followup_at` within one tick interval after `deadline_at` |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-039-AC-1 | A tick sequence WORKING, IDLE, IDLE, WORKING produces the expected closed intervals and idle minutes, and time-to-action equals the idle duration to the first WORKING run. | Test |
| FR-039-AC-2 | A span with no committed tick for more than twice the tick interval yields a gap interval and no minutes for any class; ad-hoc status runs do not change this. | Test |
| FR-039-AC-3 | Two concurrent writers serialize under the lock with strictly increasing sequence numbers; a writer that cannot take the lock in the bound fails without writing. | Test |
| FR-039-AC-4 | A simulated crash between interval write and cursor update leaves the previous committed state. | Test |
| FR-039-AC-5 | A ledger path inside a project git work tree is refused. A home-rooted repository permits untracked paths under the resolved XDG state/data directories (including their defaults); tracked paths and nested project repositories are refused. | Test |
| FR-039-AC-6 | The `executed_at` of a `push_next_ticket` equals the first transition of the target lane into WORKING with focus on the pushed ticket, and WORKING on another ticket gives none; that of an `answer_dialog` equals the first transition out of BLOCKED after an emitted answer, and an `escalate_block` fallback gives none; that of an `investigate_lane` equals the first transition to a determined class (not UNKNOWN or UNREACHABLE) with no lane-scoped evidence defect; a lane already in the expected state at emission has none until a later transition; an action aimed at a lead or project has none and resolves when its condition clears; a `resend_order` has no `executed_at` until SWM-255 adds the `Acted` receipt join. | Test |
| FR-039-AC-7 | `fleet ledger query` returns idle minutes per lane per day and actions with time-to-action in text and JSON without writing. | Test |
| FR-039-AC-8 | An unsupported schema version is refused with no change, retention prunes only eligible rows older than the configured age while preserving open intervals and capacity history, and replaced assignments, defects and ground-truth samples are stored with their timestamps. | Test |
| FR-039-AC-9 | Opening a version 1 ledger migrates it to the current version in one transaction under the writer lock with every earlier row unchanged; a crash injected mid-migration leaves the version 1 ledger intact and openable; a ledger of a later version is refused without a change. | Test |
| FR-039-AC-17 | Opening a version 2 ledger migrates it to version 3 under the writer lock, preserves every existing row, and adds provenance columns; a crash injected during migration leaves the version 2 ledger intact; new capacity steps expose one source-basis entry per measurement field in JSON. | Test |
| FR-039-AC-18 | Opening a version 3 ledger migrates it to version 4 under the writer lock, preserves previous rows and creates the resumable capacity-window table; a start, hold, measurement-source response, end and status read preserve per-field and per-lane source basis, while failed measurement leaves the open window intact. | Test |
| FR-039-AC-19 | Opening a version 5 ledger migrates to version 6 under the writer lock, preserves prior action rows and adds nullable `project` and `requested_count` columns. | Test |
| FR-039-AC-10 | A gap present in tick 1 and absent in tick 3 gives one `plan_coverage_gap` row with `opened_tick` 1 and `closed_tick` 3; an `unavailable` list in tick 2 neither closes nor reopens it; `open_cycles` equals `max(1, ceil((close_or_now - open - grace) / cycle_interval))` on the evaluation clock: with a 10 minute cycle and grace of 15 minutes (10 minutes plus a 5 minute tick) a gap closed at 4, 24 and 25 minutes counts 1 each (the later ones are an orchestrator that acted in its next cycle), one closed at 26 minutes counts 2, one closed at 36 minutes counts 3, and one still open counts by elapsed time while no `cycle_event` row is written. | Test |
| FR-039-AC-16 | With the orchestrator session writing no `cycle_event.ended_at` for more than twice `interval_s`, `fleet tick` writes one `cycle_missed` row for the span and not a second on the next tick; a session that ends cycles on time writes none. | Test |
| FR-039-AC-11 | `lane_tick` holds one row per lane per committed `fleet status` or `fleet tick` run with its `source`, class and `ready_work_available` (true exactly when the lane has a remaining ticket or an unowned ready ticket in one of the lane's eligible teams or projects exists, written by `fleet tick`; empty on a `status` row); a status row and a tick row at the same relay time count once in the views, the tick row winning; `idle_lane_with_ready_work_ticks` and `idle_lane_episode_with_ready_work_max` equal the hand-computed values on a fixture. | Test |
| FR-039-AC-12 | A `fleet assign` order and each externally sent unacted order available from the relay expiry index get one `order_focus_at_deadline` row with sender attribution, source deadline, focus computed over the window ending at `deadline_at`, and outcome matching receipts; truncated, skipped or uninitialized expiry-index coverage is surfaced as a ledger defect, and no ack deadline is fabricated for acted external orders. The ledger also snapshots the all-orders API only when every page is complete, preserves `state` and `expired`, and returns explicit unavailability for `complete=false`, any `skipped` row, missing operator confirmation, or an invalid cursor/page contract. The request starts at the later of the confirmed complete-coverage boundary and the eight-day retention floor; `oldest_available_at` remains the relay's complete boundary (not the requested-window clamp), and an earlier partial page never produces a partial view. | Test |
| FR-039-AC-13 | A relay send from the configured minder address to an action's target after `emitted_at` produces one `action_send` row, a repeated run does not add a second, and a send before `emitted_at`, from another sender or to another recipient produces none, and one receipt never satisfies two open actions to the same recipient (the older action takes it). | Test |
| FR-039-AC-14 | A tick run with `--session` records that address and its configured role; without it the relay-resolved caller address is recorded; an unconfigured address records role `other`; a minder `session_turn` with no tick within one interval appears in `minder_turns_without_committed_tick`. | Test |
| FR-039-AC-15 | Every view in the role-spec view tables exists in a fresh ledger under the name `<name>`, is readable through `fleet ledger query`, and returns the hand-computed value on its fixture; the v6-to-v7 migration preserves rows and installs all v7 views. | Test |
| FR-039-AC-20 | Routing an open probe defect to a ticket stores `routed_ticket` and a relay-millisecond `routed_at`; a duplicate, absent, already-routed, closed or non-probe defect is refused, and the defect leaves `probe_failure_without_routed_defect`. | Test |

## Dependencies

For AC-12, `[fleet].acknowledged_receipt_history_before_ms` is an optional positive
relay timestamp accepting missing receipt history strictly before that boundary.
Future boundaries are refused. Completion requests start no earlier than this
boundary; older assignment outcomes and deadline focus remain unresolved in the
ledger. Earlier actions and followups are not retrospectively attributed across
the gap. The CLI reports the acknowledgment on stderr. Missing receipts at or
after the boundary still fail completion. This setting neither deletes receipts
nor repairs or acknowledges an absent all-orders index. Without the setting,
all existing history checks apply.

- [FR-033](./FR-033-team-flow-effort-export.md) journal pattern; [FR-034](./FR-034-fleet-lane-status.md) classifications and relay-server-time rule.
- ix-relay receipts and orders ([FR-067](https://github.com/agent-ix/ix-relay), [FR-071](https://github.com/agent-ix/ix-relay)) feed `action_send` and `order_focus_at_deadline`; ix-relay FR-068 hook `prompt` events feed `session_turn`.
- Tables written under [FR-041](./FR-041-fleet-saturation.md) (`capacity_*`, `host_output_sample`) and [FR-044](./FR-044-fleet-cycle-and-dialog-answer-log.md) (`cycle_event`, `dialog_answer`) are owned by those requirements, which depend on this one; the views over them are defined there. [FR-036](./FR-036-fleet-plan-coverage.md) and [FR-037](./FR-037-fleet-focus-and-drift.md) write `plan_coverage_*` and `drift_finding` through this ledger.
