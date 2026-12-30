---
id: FR-038
title: Emit a deterministic action list for the minder
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-034"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-035"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-041"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-039"
    type: depends_on
---
# FR-038: Emit a deterministic action list for the minder

## Description

The `ix-board fleet tick --json` command SHALL evaluate the fleet state once and
return an ordered list of actions for an agent minder to execute. The minder
executes the list and does not re-derive it. The command SHALL NOT perform any
action except to record the tick and its emitted actions in the ledger
([FR-039](./FR-039-fleet-ledger.md)).
The orchestrator, minder, lane leads and project planners come from the program document of the
selected program (`--program P`, else the caller's program, [FR-055](./FR-055-one-scope.md)) in
the program registry ([FR-019](./FR-019-program-scope-check.md)).

## Behavior

Each action has `id`, `kind`, target lane or project, `reason`, evidence
references, `severity` and `due_by`. An action id stays stable across ticks while
its condition persists. Kinds and rules:

| Kind | Condition | Target |
|------|-----------|--------|
| `push_next_ticket` | lane is IDLE with actionable assigned work. Carry the first actionable ticket and its original zero-based position in the ix-relay FR-072 list, preserving the stored list and reservations. Repeat while the lane stays IDLE with that actionable assignment. | the lane |
| `answer_dialog` | lane is BLOCKED(dialog) and the SWM-226 standing-order file is readable; carries the block reason, and the order id and answer once the file format specifies them | the lane |
| `escalate_block` | lane is BLOCKED(question); or BLOCKED(dialog) and the SWM-226 file is missing or unreadable. Severity high; carries the block reason | the lane's lead |
| `escalate_stuck` | lane is STUCK or LOOP | the lane's lead |
| `add_lane` | a host's fresh busy ratio is below its target busy ratio (per-host configuration, default 0.85), ready unassigned tickets exist and a lane slot is free (lanes below `[fleet.capacity_limits.<host>].lane_capacity`). Busy ratio comes from `ix_fleet_host_busy_ratio{host}` in the bounded per-host FR-034 read. Missing, invalid, duplicate or stale readings create a host-scoped `prometheus.host_busy` defect and make only that host ineligible. Ready-work reading is owned by SWM-212. | the host |
| `escalate_stale_pr` | a lane-owned pull request has had no head or review activity longer than `stale_pr_after` (configurable, default 3h); the live reader maps relay assignment tickets to Linear PR links and queries GitHub `updated_at` | the lane's lead |
| `need_ready_tickets` | ready-buffer deficit greater than zero ([FR-041](./FR-041-fleet-saturation.md)) | the owning planner project |
| `investigate_lane` | the lane's class is `UNKNOWN` for any reason, including `UNKNOWN(contradiction)`, or a reachable lane, on a host that is not `UNREACHABLE`, has a lane-scoped evidence defect: `no_events`, or a `stale_source` or `unreadable_source` defect naming that lane. Carries the class reason or defect, both sides of each contradiction and the lane's evidence list. The minder executes it by checking the lane's pane and never pushes work to the lane on its account; an `UNKNOWN` lane never receives `push_next_ticket` or `route_idle_lane`. A relay message to a BLOCKED pane is pane input, so for a lane whose class is BLOCKED the action is addressed to the lane's lead instead, with reason `lane_blocked_route_to_lead` | the lane, or its lead when the lane is BLOCKED |
| `ladder_rung` | a condition with a ladder persists past a rung time (below). Carries the parent action id, `rung` 2 or 3 and the recipient | the lane's lead (rung 2) or the orchestrator (rung 3) |
| `escalate_drain` | a lane marked draining ([FR-041](./FR-041-fleet-saturation.md)) is still draining after the drain cap (configurable, default 4h) | the lane's lead |
| `fix_source` | a source-defect row exists, emitted in the tick in which it first appears. A source the tick reads itself (the FR-072 assignment lists) that fails to read is such a defect (source `tick.<source>`); a source with no reader yet (a seam named above) is not. A cadence job whose latest run failed ([FR-049](./FR-049-cadence.md)) is a `cadence_failed` defect with source `cadence:<program>/<team>/<job>`; it gets `fix_source` but does not make the report partial | the orchestrator, who fixes it or routes it to the owning repository |
| `route_dead_lane` | lane is DEAD; carries its status evidence | the orchestrator |
| `route_idle_lane` | lane is IDLE and its FR-072 assignment list is readable and empty or fully terminal. Include status evidence. | the orchestrator |

Actions are sorted by severity, lane and kind. The output for identical evidence is
identical. A lane with an unresolved defect is not excluded. An unreadable
SWM-226 configuration never produces `answer_dialog`.

The busy-ratio input is read once per host with the FR-034 watcher series. A
ratio is usable only when exactly one finite sample in `[0, 1]` exists and its
age is no more than twice the configured push interval. A missing, malformed,
duplicate or stale ratio records a host-scoped `prometheus.host_busy` defect;
the tick keeps other hosts' valid ratios and status evidence. It reuses the
status read and does not issue another Prometheus query for busy ratios.

### Caller guard

`fleet tick` commits actions and escalation rungs, and a second runner would consume rungs the minder must deliver, so only the program's minder runs it. Before it reads a source or opens the ledger, the tick SHALL resolve its caller from the shared native identity (`agent-msg whoami`), revalidated against the fresh relay registry: one verified registration of that address, on this machine, for this Herdr pane. That is the same identity `fleet assign` and the coordinator guard read ([FR-054](./FR-054-coordinator-guard.md)). The caller is then one of three classes:

| Caller | Rule |
|--------|------|
| Verified session | Runs only when its address is the selected program's `coordinator` (the minder role). Any other address, the orchestrator's included, is refused with `not_coordinator`, whatever it passes. A coordinator that also holds the orchestrator role runs, because its address is the minder's. A program with no coordinator refuses every session. |
| No session (not under Herdr and not a placed lead: a cadence timer, cron or an ssh run) | Runs only as a scheduled run: `--scheduled-job <job-id>` must name a job that the program's cadence manifest ([FR-049](./FR-049-cadence.md)) lists with kind `fleet_tick`. No job, an unknown job, a job of another kind and an unreadable manifest are refused with `caller_unresolved`. `cadence run` passes `--scheduled-job` with the job's own id to every `fleet_tick` job, so cadence timers keep working. |
| Unverified session (a Herdr session whose identity cannot be verified: not a placed lead, no verified address, a stale or foreign registration, or an unreadable registry or `agent-msg`) | Refused with `caller_unresolved`, whatever it passes. |

The scheduled class binds a run with no session to a configured tick job: there is no bare scheduled flag, and a caller with a resolvable session is never treated as scheduled whatever it passes. An ssh run with no session is a scheduled-class caller only through a manifest job. The guard stops mistaken and unauthorized ticks by sessions; it cannot stop a session that hides both its Herdr pane and `agent-msg` and names a configured tick job, and a subagent of the minder's session shares the minder's pane and identity, as under FR-054.

A refused tick reads no source, opens no ledger, writes no row and exits 2 with the error code and a message naming the caller and the program's minder; with `--json` it prints `{"error": "<code>", "message": ...}`. The tick records the `--session` value as its session, else the verified caller address; a scheduled run records none.

### Undetermined lanes

A lane whose own evidence is missing, defective or contradictory is a per-lane condition, distinct from a host-wide one. A host whose registry lease is stale keeps its lanes `UNREACHABLE` ([FR-034](./FR-034-fleet-lane-status.md)) and is handled through `fix_source`; it never produces `investigate_lane`. For a reachable host, a lane that is `UNKNOWN`, or that has a lane-scoped defect, gets one `investigate_lane` action. The minder looks at the lane's pane and reports what it sees; it never treats the lane as idle. Its expected state, for `executed_at` ([FR-039](./FR-039-fleet-ledger.md)), is a determined class with the defect cleared. The action resolves when the lane has a determined class and no lane-scoped defect.

### Standing-order seam

The machine-readable format of the SWM-226 standing-order file and its match conditions are not yet specified. Until they are, a readable file is the match: the tick emits `answer_dialog` carrying the block reason and no order id for a BLOCKED(dialog), and the minder selects the order from the standing-orders reference. A missing or unreadable file emits `escalate_block`, and BLOCKED(question) always emits `escalate_block`.

### In-fleet escalation ladder

The tick owns one in-fleet ladder; the owner is paged only by Alertmanager and the tick emits no action addressed to the owner, so no condition is paged twice. A condition is an action of kind `push_next_ticket`, `investigate_lane`, `answer_dialog`, `escalate_block`, `escalate_stuck`, `escalate_stale_pr`, `escalate_drain`, `route_dead_lane` or `route_idle_lane`; its `condition_started_at` is the relay time of the tick that first emitted it, kept while its action id persists, including across a gap in ticks.

- **Rung 0** is the condition's own action, sent to that action's target in the same tick.
- **Rung 1** is the minder's own action. At 1 tick interval from `condition_started_at` the tick records a rung 1 row with target role `minder` and sends it to no one; no rung is ever sent to the worker lane, so the ladder pushes nothing into a session.
- **Rungs 2 and 3.** While the condition persists the tick emits a `ladder_rung` action to the lane's lead (rung 2) and the orchestrator (rung 3), each in the first committed tick at or after 2 and 3 tick intervals from `condition_started_at`. Each is emitted once. A rung is emitted even when its recipient already received an earlier rung, and its `due_by` is the next tick interval. Its latency from the rung time is therefore at most one tick interval.
- **The ladder ends** in the tick after the condition clears; no further rung is emitted.
- **Owners.** `escalate_stuck` goes to the lane's lead, `escalate_stale_pr` to the lead of the lane that owns the pull request, and `escalate_drain` to the lane's lead. The lead of every `[[lanes]]` entry is the `coordinator` of the selected program. A lane with no lead (not listed, or no coordinator set) gives the action the orchestrator as its owner and the reason `lead_unresolved`. `fix_source` goes to the orchestrator; nothing the tick emits is addressed to the owner.
- **No lead for rung 2.** When the lane's lead cannot be resolved the tick does not address rung 2 to a missing recipient: at the rung 2 time it records a rung 2 row with reason `lead_unresolved` and emits rung 3 to the orchestrator in that same tick with reason `lead_unresolved_fallthrough`, instead of at 3 tick intervals. It is not emitted twice.
- **Recording.** Every rung 0 to 3 is an `action` row with `rung`, `parent_action_id`, `target_role`, `target_addr` and `condition_started_at`; the `escalation_rung` view of [FR-039](./FR-039-fleet-ledger.md) joins rungs 0, 2 and 3 to the relay send and leaves out rung 1, which is never sent.

### `add_lane` suppression

The tick emits no `add_lane` for a host in any of these states and records each suppression in its output and in the ledger with the reason: `discovery_active` (a capacity run is open for the host, [FR-041](./FR-041-fleet-saturation.md)), `no_recorded_level` (the host has no recorded sustainable level), `at_recorded_level` (the host's non-draining lane count is at or above its recorded level) or `cool_off` (within the hysteresis ceiling after a step-down). Otherwise the existing `add_lane` condition applies. A draining lane counts toward neither the lane count nor a free slot.

The exporter ([FR-033](./FR-033-team-flow-effort-export.md)) SHALL read the last committed tick in the ledger as the source of the metrics `ix_fleet_tick_timestamp_seconds` and `ix_fleet_tick_actions{kind}`, and omits them when
the last tick is older than twice the configured tick interval, so an external alert sees a missing tick. A tick that cannot evaluate emits an error and commits
no tick record.

The public tick command SHALL default to a 45-second total wall-clock deadline, configurable with `--timeout`. The fleet engine SHALL run with the configured host budget, as `fleet status` does, and SHALL NOT be cut to a share of the deadline. Independent fact sources SHALL then run concurrently under one bound: the deadline left after the engine, less a commit reserve. Timeout results SHALL retain completed facts, name incomplete sources and emit valid JSON with a defined exit code. A total deadline SHALL cancel the worker process group. An unacknowledged result uses `tick_id=0`; the ledger may contain a transaction committed before cancellation.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-038-AC-1 | Each action kind is emitted by its fixture condition and not by its negation, with boundaries at exactly `stale_pr_after` and the busy-ratio target. | Test |
| FR-038-AC-2 | Identical inputs give byte-identical action lists in the specified order, and ids persist across two ticks while the condition persists. | Test |
| FR-038-AC-3 | `answer_dialog` is emitted only with a matching SWM-226 standing order; no match, a missing file and an unreadable file each emit `escalate_block` and no `answer_dialog`. | Test |
| FR-038-AC-4 | BLOCKED(question) emits `escalate_block` targeted at the lane's lead with severity high; STUCK and LOOP emit `escalate_stuck`. | Test |
| FR-038-AC-5 | `stale_pr_after` default is 3h, a configured value overrides it, and the action targets the PR's lane lead. A PR held by a lane outside the program roster emits no action. | Test |
| FR-038-AC-6 | A host below its configured busy-ratio target (default 0.85) with unassigned ready work and a free slot emits `add_lane`; at the target it does not. | Test |
| FR-038-AC-7 | The tick metric reflects the ledger's last committed tick, is omitted when older than twice the tick interval, and a failed tick commits no record. | Test |
| FR-038-AC-8 | `tick` makes no relay, Linear or GitHub write; a recording fake sees none. | Test |
| FR-038-AC-9 | A failed source appears as `fix_source` in the tick in which it first appears, keeps its action id while it persists, and the lane's other actions are still emitted. Classified registration and history states and no-event observations produce no `fix_source`; actual unreadable and stale sources still do. | Test |
| FR-038-AC-10 | An `UNKNOWN` lane, an `UNKNOWN(contradiction)` lane and a lane with a `no_events` defect on a reachable host each emit one `investigate_lane` action targeted at the lane (its lead when the lane is BLOCKED, AC-21), carrying the reason and evidence and no `treat_as` field; none of them emits `push_next_ticket` or `route_idle_lane`; a lane of a host with a stale registry lease emits `fix_source` and no `investigate_lane`. | Test |
| FR-038-AC-11 | A persisting `escalate_stuck` condition records rung 1 as the minder's action (not emitted, not sent) and emits rung 2 to its lead and rung 3 to the orchestrator in the first tick at or after 1, 2 and 3 tick intervals from the first emission, each once, at a 5 minute and at a 2 minute interval; the action id and `condition_started_at` persist across a missed tick. | Test |
| FR-038-AC-12 | A rung is emitted although the same recipient already received an earlier rung or the rung 0 action; once the condition clears no further rung is emitted; no emitted action has an owner as recipient. | Test |
| FR-038-AC-13 | `escalate_stuck` and `escalate_stale_pr` carry the lane's lead and the pull-request lane's lead as owner; a roster lane with no configured lead gives owner orchestrator with reason `lead_unresolved`, and a lane outside the roster gives no action. | Test |
| FR-038-AC-16 | A lane with no resolvable lead gets a rung 2 row with reason `lead_unresolved` and rung 3 to the orchestrator emitted in the same tick, not again at 3 intervals; `fix_source` is addressed to the orchestrator and no emitted action has `target_role` other than `lane`, `lead`, `orchestrator`, `planner` or `host`. | Test |
| FR-038-AC-14 | `add_lane` is not emitted for a host in an open capacity run, a host with no recorded level, a host at its recorded level or within its cool-off, each recorded with its reason; a host below its recorded level with ready work and a free slot emits it, and a draining lane counts as neither a lane nor a free slot. | Test |
| FR-038-AC-15 | A lane draining longer than the drain cap emits `escalate_drain` to the lane's lead and one still within the cap does not. | Test |
| FR-038-AC-17 | No `ladder_rung` is addressed to the worker lane, whatever its class; rung 1 is a recorded minder row with no send and is absent from the `escalation_rung` view, and rungs 2 and 3 are emitted at 2 and 3 tick intervals. | Test |
| FR-038-AC-18 | BLOCKED(dialog) emits `answer_dialog` carrying the block reason when the standing-order file is readable, and `escalate_block` when it is missing or unreadable; BLOCKED(question) emits `escalate_block` in every case. | Test |
| FR-038-AC-19 | A DEAD lane emits `route_dead_lane` to the orchestrator as a rung 0 action with its ladder, and a WORKING lane does not. | Test |
| FR-038-AC-20 | An IDLE lane with a readable empty or fully terminal FR-072 list emits `route_idle_lane` to the orchestrator. An actionable assignment emits `push_next_ticket`. An unreadable or wholly blocked list emits neither. | Test |
| FR-038-AC-21 | `investigate_lane` for a BLOCKED lane is addressed to the lane's lead and never to the lane; for any other class it is addressed to the lane. | Test |
| FR-038-AC-22 | A failed read of a source the tick reads itself is a source defect in its own tick (`evidence_complete` false, one `fix_source` to the orchestrator, closed when the read works again), and a source with no reader yet raises no defect. | Test |
| FR-038-AC-23 | The tick reuses bounded status host-series reads for busy ratios; missing, invalid, duplicate or older-than-two-push-interval ratios produce a defect for that host and do not discard another host's valid ratio or status evidence. | Test |
| FR-038-AC-24 | In `ready_queue` mode, a positive ready-buffer deficit emits one `need_ready_tickets` action per owning planner project and writes its requested ticket count, project, `emitted_at` and eventual `resolved_at` to the action ledger row; the action is resolved only when that project's deficit clears. | Test |
| FR-038-AC-25 | A slow source cannot hide completed facts; incomplete sources are named and generate source defects. The engine runs with the configured host budget rather than a share of the deadline, and the fact sources share the deadline left after it, less a commit reserve. A nonresponsive worker is cancelled at the command deadline; fleet tick --json returns valid JSON on timeout and early source failure, with exit 1 for a deadline, an unreadable relay or no readable lane, or the defined worker error code; a committed tick whose fleet status was partial exits 0 and reports `evidence_complete: false` with the lanes and hosts lacking evidence in `incomplete_lanes` and `incomplete_hosts`. WAITING lanes receive no idle or stuck action solely from parent hook silence. | Test |
| FR-038-AC-26 | Every live tick on an IDLE lane excludes Completed, Canceled and Duplicate tickets using a Linear snapshot no older than the cache TTL; an older snapshot is refreshed once within a bounded deadline before the decision. The next actionable ticket and its original list position drive `push_next_ticket` without changing ownership. Absent, stale or future evidence, unknown tickets and tickets outside program scope anywhere in the assignment produce a lane evidence defect and neither a push nor an empty-lane route. A WORKING lane gets no push. | Test |
| FR-038-AC-27 | For the selected program, the tick's orchestrator is the program's `orchestrator`, its minder is the program's `coordinator`, each `lanes` entry's lead is the coordinator, and each scope project's planner is the program's `planner`. `[fleet_tick]` `orchestrator`, `minder`, `leads` and `planners` are refused with an error naming the program field. | Test |
| FR-038-AC-28 | A cadence job whose latest run failed (`cadence_job_run` outcome `failed`) adds a `cadence_failed` defect with source `cadence:<program>/<team>/<job>` and one `fix_source` action to the orchestrator, and does not make the report partial; a job whose latest run succeeded, a job the current cadence manifest no longer has, and a job of another program add neither. | Test |
| FR-038-AC-29 | The tick bounds a host's free lane slots by `[fleet.capacity_limits.<host>].lane_capacity`, the setting saturation reads; a `[fleet_tick].lane_capacity` key is refused at configuration load with a message naming the replacement. | Test |
| FR-038-AC-30 | Count every open assignment, including blocked work. Existing Started duties remain actionable. New starts require unstarted Specced work in a Started project with all recursive prerequisites proven completed under FR-001. Backlog, Specify, paused projects and missing or unresolved blockers supply no new starts. The next fresh tick after a prerequisite completes emits one push for the first eligible assignment in original order. Partial assignment evidence emits no duplicate push. | Test |
| FR-038-AC-31 | A verified caller whose address is the program's coordinator (case-insensitive) runs the tick, also when the same address holds the orchestrator role; any other verified address, the orchestrator's included, and every address of a program with no coordinator, is refused with `not_coordinator` naming the caller and the coordinator, whatever `--scheduled-job` it passes. The caller is verified only when its native identity, a single fresh verified registration, this machine and this Herdr pane agree; another pane, a stale registration, another machine or an unreadable registry leaves it unverified. | Test |
| FR-038-AC-32 | A caller with no session runs the tick only with `--scheduled-job` naming a job the program's cadence manifest lists with kind `fleet_tick`; with no job, an unknown job, a job of another kind or an unreadable manifest it is refused with `caller_unresolved`. An unverified Herdr session is refused with `caller_unresolved` whatever it passes. A refusal exits 2 before any source is read or the ledger is opened, and with `--json` prints a JSON object with `error` and `message`. `--scheduled` is not an option. | Test |
| FR-038-AC-33 | `cadence run` runs a `fleet_tick` job with `--scheduled-job <its id>` appended, replacing any `--scheduled-job` in its command, with the manifest it read named to the child, and runs every other job kind with its command unchanged. | Test |
| FR-038-AC-34 | Outside `ready_queue` mode the tick emits no `need_ready_tickets` action and no `tick.need_ready_tickets` defect, reads no saturation for it, and resolves open `need_ready_tickets` actions. | Test |
| FR-038-AC-35 | For a selected program, no tick action, ladder rung or condition targets a lane outside the program roster. Relay scopes, assignment history, work events, the assignments fact, capacity drains and lane defects are limited to the roster before planning, and the plan drops any remaining off-roster condition as suppressed with reason `off_roster`. | Test |
| FR-038-AC-36 | The tick output (`lost_sources`, and one `lost source` text line each) names every source with an `unreadable_source` or `stale_source` defect: its source, its host, the seconds since the fleet ledger first saw the loss, what it leaves incomplete (`all_lanes`, `host:<host>`, `lane:<lane>` or `none`, by the defect's scope of [FR-034](./FR-034-fleet-lane-status.md)) and the reason. | Test |

## Dependencies

- The minder sends `escalate_drain` as a tick action; that discharges the orchestrator's drain-cap escalation (orchestrator role spec ORCH-R30), and the role spec is to be updated to say so.
- [FR-034](./FR-034-fleet-lane-status.md), [FR-035](./FR-035-fleet-assign.md), [FR-039](./FR-039-fleet-ledger.md), [FR-041](./FR-041-fleet-saturation.md). Standing orders come from the SWM-226 configuration file. Host busy ratio and capacity come from the ix-relay watcher series (Prometheus HTTP API).
