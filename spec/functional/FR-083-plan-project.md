---
id: FR-083
title: Project when each batch of a program's plan starts and finishes
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
provenance:
  source: SWM-1078
---
# FR-083: Project when each batch of a program's plan starts and finishes

## Description

`ix-board plan project --program <P> [--change-pack <DIR>] [--lanes <N>] [--no-pull-requests] [--merged-within <T>] [--no-record]` SHALL print, for the program's stored plan (FR-075), its landing groups, batches and tickets with the pull requests of each ticket, each one's merge order, its current stage, what it waits for, and when it is projected to start and finish, as a median and a range. It writes no plan or program. It appends each finish range it issues (the plan's and each batch's), with the plan revision, the observation cutoff and the inputs it was made under, to a forecast history (`IX_BOARD_FORECAST_PATH`, else next to the fleet ledger), and scores a saved range unchanged once its subject has a recorded finish; a range with the same program, subject, revision and cutoff is saved once and scored once. It also appends one `forecast_issued` event to the factory log ([FR-088](./FR-088-factory-event-log.md)) naming the forecast by id. `--no-record` appends neither the history nor the event. A history that cannot be read or written is a failed run.

`--change-pack` may be given as `IX_BOARD_PLAN_CHANGE_PACK`. `--no-pull-requests` skips the GitHub read, and `--merged-within` bounds the merged pull requests read. The projection reports where its lanes came from as `lanes_source`: `flag`, `roster`, or `assumed` when the program names no lanes.

The same projection is printed as JSON with `--json`: one type, `plan-projection/1`, which a timeline draws. The estimates are made here and nowhere else.

## Behavior

### Where the estimates come from

A stage's duration for a ticket is the time the ticket spent in the state, revisits added, taken from the tickets that have left it. The tickets are those whose stays the factory log of the program holds ([FR-088](./FR-088-factory-event-log.md)); `plan project` takes no other history. A state needs three tickets for an estimate: its median and the first and third quartile. Fewer give `no estimate` with the number found. The state a ticket is in is not part of any estimate, as it is not over.

### What is left of a ticket

The stages left are the shortest run of declared moves from its state to the state most finished changes ended in. Time off that run, such as a fix after review or a block, is added as `rework`: the median and quartiles of what finished changes spent off the run. Stages at the start of the run that no stay was ever recorded in are the wait for a lane, which the schedule models, and count as zero. The time already spent in the current stage is taken off that stage alone, so a stage that has overrun its estimate leaves the later stages whole. A stage with one or two stays is thin history, reported as `no estimate`; only a stage with no stay at all counts as zero. A ticket now in a stage off the run has that stage's remaining time on its run and also the rework allowance, which is conservative. A final state is taken as the end whatever it is called; an operation the pack marks `cancels: true` is the cancellation, and a cancelled state is not told apart otherwise.

### Schedule

Tickets are scheduled in landing order on `--lanes` lanes, else the program's lanes with their slots. A ticket a lane already holds keeps its lane until its own work is done; a ticket delayed by merge order frees its lane then, not at its merge-ordered finish. Only a ticket's own lane counts: a batch's lane is not given to its members. Another starts when a lane is free and every ticket it waits on is done. A hold on a ticket or batch of the plan is a wait on it. A batch's own hold is in the batch's states, so its members wait on what it names and are routed from their own states; a hold on anything else, or none named, gives `no estimate` with the hold's reason. A ticket does not finish before the ticket merged before it, within its batch and its landing group. A ticket that waits on a ticket without an estimate has none and says so. The schedule is run for the median stages and for the quicker and the slower quarter, which give the range.

Starting prerequisites use the same eligibility check as dispatch. The projection reads recorded waits, open ticket dependencies (including tracker dependencies observed in the factory log), explicit waits on unfinished batches and conflicts with occupied lanes or files. Landing order constrains finish. A recorded start remains visible when its prerequisites are still open.

### Critical path

The critical path is the chain of tickets, each waiting on the one before it for a dependency, merge order or a lane, that ends at the ticket finishing last at the median.

### Backtest

There is none in this requirement. A forecast is scored only when it has been issued and its items have finished, against its unchanged range ([FR-091](./FR-091-forecasts-and-resource-scheduling.md)); a prediction made from other journeys that may include later evidence is not a score.

### Pull requests

A pull request belongs to a ticket of the plan when its title, branch or description names the ticket and it is in the ticket's repository. A source that cannot be read is listed in the notes.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | the projection was printed |
| 3 | the program is unknown, or the change pack is missing or malformed |
| 4 | the program store or the factory log could not be read |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-083-AC-1 | Tickets are listed under their batch in merge order, numbered across the batches of a landing group, each with the batch's place in the group and what it merges after. | Test |
| FR-083-AC-2 | A stage with fewer than three tickets has no estimate and says how many were found; otherwise it has the median and quartiles of time per ticket. | Test |
| FR-083-AC-3 | Finish times follow the number of lanes: with one lane a queued ticket starts when the running one finishes, with two it starts now. The range is the same schedule on the quicker and slower quarter. | Test |
| FR-083-AC-4 | A hold on a ticket of the plan delays the held ticket until that ticket is done. An explicit batch wait delays its tickets until the prerequisite batch's work can finish. A hold on a person has no estimate and gives the hold's reason. No estimate passes to what waits on it. | Test |
| FR-083-AC-5 | The critical path is the chain of waits, with the kind of each, that ends at the last ticket to finish. | Test |
| FR-083-AC-6 | The projection reports no backtest; accuracy is the scoreboard of issued forecasts (FR-091). | Inspection |
| FR-083-AC-7 | The JSON output is the `plan-projection/1` type and reads back as the same value. | Test |
| FR-083-AC-8 | The command changes neither the plan nor the program. | Inspection |

## Dependencies

FR-075 stores the plan. FR-088 holds the events the stages are read from. [FR-091](./FR-091-forecasts-and-resource-scheduling.md) extends this schedule with resource limits and replaces the backtest.
