---
id: FR-091
title: Forecast finish ranges under real resource limits, store each issued forecast and score it unchanged
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-089"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-083"
    type: depends_on
provenance:
  source: SWM-1160
---
# FR-091: Forecast finish ranges under real resource limits, store each issued forecast and score it unchanged

## Description

`ix-board factory forecast --program <P> [--issue]` SHALL schedule the open work of the program's plan on its resources ([FR-089](./FR-089-factory-model-and-contracts.md)) and give each batch and ticket a finish range, the chain of binding waits behind it, and the samples it rests on. With `--issue` it appends the forecast to the log as a `forecast_issued` event. An issued forecast is never changed. Once an item ends, the forecast is scored against the real finish, and the scores are published with their sample count.

This replaces `plan project` and its leave-one-out backtest ([FR-083](./FR-083-plan-project.md)); its estimator and list scheduling are kept and extended.

## Behavior

### Durations

A stage duration of a ticket comes from the stays of finished tickets of the same risk level and size class that the log shows between a state's entering and leaving events. A stay is counted only when both ends have `exact` time and no gap overlaps it. Stays that two logs or two hosts both observed are counted once, by event id and journey. A stage needs at least three distinct journeys (`MIN_SAMPLES`, from the round measures of the pack). With fewer the stage, and everything waiting on it, has `no estimate` with `FE_NO_ESTIMATE`, the number found and the number needed. The state a ticket is in now is not part of any sample.

Rework is the time that finished journeys spent off the usual run (fix after review, block), sampled with them, not added as a constant.

### Resources

The schedule reserves a resource only in the stages that use it: a named lane for a batch's coding, host units and memory for a build for its run, a reviewer for a review, a merge slot for a landing test, a token budget where one is observed with its reset. Resource demand per build comes from the batch's recorded targets and the history of builds of the same target; host availability comes from capacity events. A resource with unknown coverage is named as unknown in the forecast, and the forecast says it leaves the finish unbounded by it. It is never taken as free.

### Scheduling

Work is placed by a serial schedule generation scheme in plan order, with batch waits, ticket dependencies, file conflicts, landing order and the resources above as constraints. Durations are drawn by bootstrap from the comparable journeys, with the seed recorded, for at least `RUNS` replays (default 1000). The result for an item is the 10th, 50th and 90th percentile of its finish. The binding waits are the chain of constraints, each naming its kind (dependency, lane, host, reviewer, merge slot, hold), that decided the median finish of the last item. Alternative orders may be replayed with `--order <file>`; each is a separate, unissued forecast.

`factory forecast --scenario <file>` previews alternate compatible lane and environment capacity from the JSON maps `lane_slots` and `environment_slots`. The preview uses the same handoff and policy decisions, comparable samples, and observed bookings as the live calculation. A required environment without a confirmed booking or an explicit scenario assumption is undated.

### Issued forecasts

An issued forecast, `forecast-issued/1`, holds: its id, the plan revision, the observation cut-off, the model version, the seed and run count, the resources and whether each was known, for each item its range and sample count or its `no estimate` reason, for each item with a range when its remaining work can begin, the binding chain, and the goals and targets of [FR-100](./FR-100-forecast-what-is-delivered.md). It is appended once. A later plan or log change leaves it as it was. `plan project` appends it to the forecast history that SWM-1161 built (`IX_BOARD_FORECAST_PATH`, else next to the fleet ledger) and, unless `--no-record` is given, appends a `forecast_issued` event to the factory log naming it by id; the history is the record and the event holds no range. The lifecycle `SM-CODE-FACTORY-FORECAST` declares its states: `Issued`, `PartlyMatured` (some items ended), `Matured` (all ended) and `Voided`, the last moved by a `forecast_voided` event when a cancelled item voids it.

`forecast-issued/2` adds typed operation placements with proposed start and finish ranges, the scheduler identity used by binding constraints, and confirmed bookings. A preview may include an explicit scenario. The archive accepts forecasts from both versions and stores only issued calculations.

`factory forecast --operation-model` selects operation placement and the version 2 archive. A governed member admission uses a compatible work lane according to the exported dispatch binding. A tracker hold at the same cut prevents a date until its prerequisite can be scheduled or its release is observed.

### Scoring

When an item of an issued forecast reaches its final state, its forecast matures. `forecast-score/1` is computed, never stored, from the issued range and the real finish: the signed and absolute error of the median, whether the real finish fell in the range, and the lead time. The scoreboard groups scores by lead-time band and reports the sample count, the median absolute error and the interval coverage against the range's nominal 80 percent. A forecast whose item was cancelled is voided and not scored. A score with fewer than `MIN_SCORED` (the pack's value) matured items in its band says `not enough scored` and a figure is not given as an accuracy.

### No date without evidence

A finish date is shown as a range only when its stages have enough distinct journeys, and while a source of its stages was in a gap it is `no estimate`. A duplicate observation never raises a sample count. No view or report turns a missing estimate into a date.

## Acceptance Criteria

Place typed operations using the scheduler's full dependency graph, comparable sampled durations and resource interval accounting. Record whether a window is proposed or booked. Use an approved owner's confirmed exclusive booking as observed capacity. An absent or stale observation remains unknown. An unissued scenario can change timing assumptions for compatible resources and preserves live evidence, booking provenance and any existing issued forecast.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-091-AC-1 | A stage with fewer than three distinct journeys has `no estimate` with the number found and needed, and so does everything that waits on it. | Test |
| FR-091-AC-2 | A journey observed in two logs or on two hosts is one sample; a stay that overlaps a gap or has a time that is not `exact` is not a sample. | Test |
| FR-091-AC-3 | With one lane, a queued batch starts after the running batch finishes; with two, it starts now; a resource with unknown coverage is named in the output and is not taken as free. | Test |
| FR-091-AC-4 | Two batches that need one host's memory are staggered by the capacity, and the binding chain names the host as the wait. | Test |
| FR-091-AC-5 | A landing test reserves the repository's one merge slot; two landing tests of one repository are serial and one of two repositories overlap. | Test |
| FR-091-AC-6 | The same log, seed and run count give the same forecast; the seed and run count are in its record. | Test |
| FR-091-AC-7 | The binding chain lists the constraints that decided the median finish of the last item, each with its kind. | Test |
| FR-091-AC-8 | `--issue` appends one `forecast_issued` event with plan revision, cut-off, assumptions, ranges and chain; a later plan change or log event leaves it unchanged. | Test |
| FR-091-AC-9 | A matured forecast is scored from its unchanged range: signed and absolute error, inside or outside the range, lead time; the scoreboard gives the sample count, median absolute error and coverage against 80 percent. | Test |
| FR-091-AC-10 | Historical replay retains recorded forecast voiding. An M63 cancellation excludes its item from scoring, and the forecast voids only under M63's whole-population or declared supersession guard. A band with too few matured items says `not enough scored`. | Test |
| FR-091-AC-11 | A forecast is never scored from evidence later than its cut-off, and no leave-one-out backtest exists. | Test |
| FR-091-AC-12 | Alternative orders are replayed without issuing, and issue nothing. | Test |
| FR-091-AC-13 | Forecast calculations leave the plan, program business definition and tracker unchanged. Authoritative issue can advance Board owner-journal metadata in the protected commit. | Inspection |
| FR-091-AC-14 | Alternative compatible slot counts, occupied windows and unknown resources affect placement at the same plan revision and evidence cut. A mandatory external handoff without a qualifying release stays undated under every scenario. | Test |
| FR-091-AC-15 | The record gives the 10th, 50th and 90th percentile of the start of each item with a range: the placement of its first remaining stage in which it is worked on, not of a stage in a queue, and for a batch or a ticket with named steps the earliest of its open parts. A record without starts is read as before. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the stays and gaps.
- [FR-083](./FR-083-plan-project.md), the estimator and list scheduling this extends.
- [FR-081](./FR-081-blast-radius-and-risk.md), the risk levels and radii.
