---
id: FR-086
title: Split stage time into working and waiting, time a batch, and set planned against actual
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-084"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-083"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-081"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-085"
    type: depends_on
provenance:
  source: SWM-1078
---
# FR-086: Split stage time into working and waiting, time a batch, and set planned against actual

## Description

`ix-board flow ticket-report` SHALL split each ticket's finished stages into working and waiting time. `ix-board flow batch-report --program <P> [--batch <NAME>]…` SHALL print, for each batch of the program's plan, its time and its figures with the plan's side next to the recorded one. Both print `--json` for the timeline. Every figure with no record is printed `not recorded` with the reason; none is estimated or defaulted to zero. Both commands write nothing.

## Behavior

### Working and waiting

A stage is a state of the lifecycle the change pack declares (`--change-pack`, or `IX_BOARD_PLAN_CHANGE_PACK`). It is `waiting` when the lifecycle gives it an operation back to where it came from (FR-075: the declared wait) or is the lifecycle's start state, where nothing has begun, and `working` when it is neither that nor final. A state the lifecycle does not declare, a final state, and every state when no change pack is named, are `not_recorded` with the reason; their seconds are summed apart and never into working or waiting. Only stays that ended are summed. The stay in progress is a segment with no end.

A ticket's stays come from the factory log (FR-088) for the changes `--change TICKET=CHANGE` names. `--lifecycle` defaults to the change pack's. `flow batch-report` takes a ticket's stays from the log when `--change` names its change and the log holds it, and otherwise from the plan events of the log for the ticket, whose states are the same lifecycle.

### Segments

Each stay is a segment `{item, state, kind, reason?, start_ms, end_ms?, seconds}`. `kind` is `working`, `waiting` or `not_recorded`. `seconds` of an open segment counts to now.

### Batch time

A batch's time is from the first member entering a working stage to the last member entering a final state. It is `not recorded` when no member has a recorded working stage, and when a member has no recorded stage or has not ended; the reason names the member.

### Planned against actual

For each ticket of a batch, the plan's side is the change's radius (FR-081) and the actual side is read as follows.

| Figure | Planned | Actual |
|--------|---------|--------|
| time | estimate, likely and high | `actuals.time_s` when recorded, else the measured time from the first working stage to the final state |
| builds | `expected_builds` | finished requests of `--builds` (FR-084) |
| tokens | estimate, likely | the durable total and the live total of FR-084, listed apart and not added |
| files | the radius's files | the files recorded when the ticket closed: `plan radius set --actual-file <path>`, repeatable, replacing the list |
| risk level | the radius's risk level | none: the level is the plan's |
| reviews | | records, rounds, findings and findings introduced by fixes (FR-082) with `--reviews` |
| quality | | defects after merge: no record exists, so `not recorded` |

The files of a pull request are not read from GitHub: that is a request per pull request. Where the plan records no actual files the figure is `not recorded` and says how to record them.

A batch, and each risk level of its tickets, sums a figure over its tickets only when every ticket has it; otherwise the sum is `not recorded` and names the tickets that lack it. Files are the union, with the files recorded and not planned, and planned and not recorded.

### JSON for the timeline

`flow ticket-report --json` is `flow-ticket-report/1`. Each ticket has `ticket`, `stages`, `work_wait` (`working_seconds`, `waiting_seconds`, `not_recorded_seconds`, `stages[]` with `stage`, `kind`, `reason?`, `seconds`), `segments` (above), `builds`, `reviews` and `tokens`. A `Figure` is `{status: "recorded", value}` or `{status: "not_recorded", reason}`.

`flow batch-report --json` is `flow-batch-report/1`: `format`, `program`, `batches[]` and `unavailable[]`. A batch has `name`, `repository`, `state`, `finished`, `time` (`start_ms`, `end_ms`, `seconds`), `work_wait`, `by_risk[]` (`level`, `tickets[]` and the figures below), `risk_not_recorded[]`, the figures `time_seconds`, `planned_time_high_seconds`, `builds`, `tokens`, `files`, `reviews`, `quality`, and `tickets[]`, each with `ticket`, `repository`, `risk`, `ended` (its stays reach a final state), `work_wait` and the same figures. `time_seconds` and `builds` are `{planned, actual}`; `tokens` is `{planned, actual_durable, actual_live}`; `files` is `{planned, actual, unplanned[], not_touched[]}`.

`ix-board logjam --json` (FR-085) gives the stuck marks: each flag has `stuck_since_ms`, the time the mark begins, with `cause`, `action` and `owner`.

### Exit status

0 when every source named was read; 1 when one was not; 3 when the program or a batch is not in the plan.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-086-AC-1 | A stay in a wait state of the lifecycle is waiting, one in a state that is neither a wait nor final is working, and a state the lifecycle does not declare, a final state, or any state with no lifecycle is `not_recorded` with the reason. | Test |
| FR-086-AC-2 | Working and waiting seconds sum the stays that ended; the stay in progress is a segment with no end and counts in neither; a ticket with no ended stay is `not recorded`. | Test |
| FR-086-AC-3 | A batch's time runs from the first member's working stage to the last member's final state, and is `not recorded` naming the member when one has not ended or has no stay. | Test |
| FR-086-AC-4 | A batch and each of its risk levels sum a figure only over a complete set of tickets, otherwise `not recorded` naming the tickets that lack it. | Test |
| FR-086-AC-5 | A finished ticket shows planned and actual files and the risk level side by side, with the files recorded and not planned and planned and not recorded; actual files that were never recorded are `not recorded`. | Test |
| FR-086-AC-6 | `--json` carries the documented fields for segments, batches and tickets. | Test |
| FR-086-AC-7 | `plan radius set --actual-file` records the files a change changed, replacing the list. | Test |

## Dependencies

- [FR-084](./FR-084-flow-ticket-report.md), the per-ticket sources.
- [FR-083](./FR-083-plan-project.md) and [FR-081](./FR-081-blast-radius-and-risk.md), the plan's batches and radius.
- [FR-085](./FR-085-logjam-flags.md), the stuck marks.
