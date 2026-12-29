---
id: FR-095
title: Compare general metrics with how work went before and tighten their limits
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-024"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-076"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-086"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-087"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
provenance:
  source: SWM-1449
---
# FR-095: Compare general metrics with how work went before and tighten their limits

## Description

`ix-board flow metrics --program <P> --store <FILE> [--record] [--at <TIME>] [--change-pack <DIR>] [--builds <FILE>]… [--tokens <FILE>]…` SHALL read each general metric the change pack declares over the tickets that landed in one window, compare it with the program's own baseline, and flag a metric that is worse than its limit. A limit starts at the baseline and moves only in the better direction. With `--record` the reading is appended as one JSON line to the store; without it the command only prints.

The metrics describe the work of a program. Nothing compares one agent, model or role with another.

## Behavior

### Declaration

The metrics are declared in `metrics.json` of the change pack (`--change-pack`, or `[flow] pack` of the configuration file). `pack.json` does not name the file. ix-board holds no metric, window, tolerance or limit of its own.

| Field | Meaning |
|-------|---------|
| `format` | `flow-general-metrics/1` |
| `landed_state` | the final state of a ticket whose change landed; it is a final state of the pack's lifecycle |
| `landed_batch_state` | the state of a batch whose change landed, in the batch lifecycle; left out when no reading of the landing queue is declared |
| `window_seconds` | the length of the window a reading covers, above zero |
| `hold_seconds` | how long a better level is held before the limit moves to it: a whole number of windows, at least one |
| `minimum` | the fewest tickets, batches or pull requests a median rests on, above zero |
| `metrics[]` | `id` (the record that defines the metric), `title`, `reading`, `tolerance` (a fraction, zero or more), `slack` (the least room beyond the limit in the unit of the reading, zero when left out) and `ratchet` (true when left out) |

A reading is listed once. An unknown field, an unknown reading or another format is refused. So is a reading of the landing queue (`queue_time`, `ejected_landings`, `repeated_landing_tests`) without a `landed_batch_state`.

### Readings

The window of a reading made at `at` runs from `at - window_seconds`, excluded, to `at`, included. A ticket landed when it is a member of a batch of the plan and the last move the plan records of it, inside the window, is into `landed_state`. The plan's moves are the one record of a ticket's course, and the observation log is not read: a pull request that was given up or replaced changes nothing. A landed ticket gives figures only when it was seen from its start: its first working stage began before its end and was entered by a move the lifecycle declares. A change merged outside the plan is found in a later stage instead, or is carried through all its working stages in the one run that finds it, and gives none. `--at` moves the window; the figures of the tickets in it are those recorded now.

| Reading | Figure | Better |
|---------|--------|--------|
| `landed_tickets` | how many tickets landed | higher |
| `merge_time` | the median seconds from a pull request opening to its merge, over the pull requests merged in the window | lower |
| `waiting_time` | the median seconds a landed ticket spent in waiting states ([FR-086](./FR-086-flow-measures.md)) | lower |
| `batch_time` | the median seconds of a batch, over the batches that ended in the window with the landing of a ticket that no later batch of the plan holds, and whose landed tickets were all seen from their start | lower |
| `builds` | the median finished build requests of a landed ticket | lower |
| `tokens` | the median tokens of a landed ticket in the durable records, all roles and models | lower |
| `review_rounds` | the median review disposition rounds of a landed ticket | lower |
| `files_off_plan` | the median distance of a landed ticket's changed files from its planned files, `abs(actual / planned - 1)` | lower |
| `time_off_plan` | the same distance for its time and its likely estimate | lower |
| `unreviewed_merges` | the share of the pull requests of planned tickets merged in the window that have no review record in the factory log | lower |
| `queue_time` | the median seconds a batch waited in the landing queue, over the batches that landed from it in the window | lower |
| `ejected_landings` | the ejects from the landing queue in the window, over the batches that landed from it in the window | lower |
| `repeated_landing_tests` | the share of the landing group tests ended in the window that tested what an earlier test of the group had | lower |
| `escaped_defects` | the share of the pull requests of planned tickets, whose 14 days of follow-up ended in the window, that a defect names as the one that introduced it | lower |

Pull request and review facts are the events of the factory log ([FR-088](./FR-088-factory-event-log.md)). A median rests on the items that have the figure recorded.

#### The landing queue

A batch joins the queue with its move `join_landing` and leaves it with `eject`, `leave_landing` or its move into `landed_batch_state` ([FR-075](./FR-075-stored-plan.md)). All are moves of the plan, at the time the plan recorded them. A batch landed from the queue when it entered `landed_batch_state` while it was in the queue; one that merged without joining, or after it left, did not. Nor did one whose joining and landing have one time: it was found landed. Such a batch is in none of the queue's figures, but its ejects count.

- The wait of a batch is the sum of its stays in the queue. The time it was worked on after an eject is not in it.
- Each eject counts once, in the window it was made in, whether the batch lands later or not. Leaving with a group that ended is not an eject. The reason of an eject is free text, so an eject that a person chose counts like one after a failed test.
- A joining of a batch that is in the queue already, and an exit with no recorded joining, show that the plan's history is partial. A stay whose joining and exit are both missing cannot be seen. An exit has no recorded joining when it is an `eject` or `leave_landing` of a batch that the history does not have in the queue, or a landing of one that a landing group of the plan still holds and that has not left since it joined. A batch that landed and is in no such group landed outside the queue, and shows nothing.
- A test of a landing group is a build of the factory log that names the group, ran, and ended `succeeded`, or `failed` with the failure code `IB_COMMAND_EXIT` or none. Any other code says that the build was ended from outside its command, by the memory limit, a signal or lost supervision, and gave no result. The plan's history does not hold what a test ran on; the build does: the main head, and the pull request head of each ticket. A test is a repeat when both are the same as in an earlier test of the group. A test after main moved, after a pull request changed, after a member was taken out, or after a test that was cancelled, ran out of time or was killed is needed, and is no repeat. A test run again on the same commits because its gate is unreliable is a repeat.

#### Escaped defects

The cohort, the follow-up time and the attribution are those of the post-merge defect rate ([FR-024](./FR-024-retro-snapshot.md)): a defect is an issue with the label `defect`, and names a pull request with an `Introduced by` attachment. It counts when it was filed after the merge and within the follow-up. The issues are read from Linear, when the metric is declared, for the program's Linear team and the teams of its planned tickets. The merges are those of the factory log. So the reading is of work merged in the window that ended 14 days before `at`.

#### Figures that are not recorded

A figure is `not_recorded` with the reason, and is never a zero in its place, when:

- a median has fewer items than `minimum`;
- for `landed_tickets`, the plan's records start after the window does, or a ticket in the window has no working stage recorded before its end: it was first seen when it was over, and when it landed is not known;
- for `unreviewed_merges`, the log's first merge or its first review is later than the start of the window, or no such pull request merged;
- for `merge_time`, more than one in ten of the merged pull requests have no recorded opening;
- for each reading of the landing queue, a batch that left the queue in the window, in any way, has a stay up to then whose joining is not recorded;
- for `ejected_landings`, the plan's records start after the window does, or no batch landed from the queue in it;
- for `repeated_landing_tests`, the log's first test of a landing group is later than the start of the window, no such test ended in it, more than one in ten of the groups that batches landed from have no recorded test, or a test cannot be compared with an earlier one because a commit of either is not recorded;
- for `escaped_defects`, the log's first merge is later than the first merge the window can hold, no pull request ended its follow-up in the window, a defect filed in the time does not name one pull request, or no defect was filed in the time at all, which does not show that defects are filed;
- a source the figure rests on was named and not read, because a part of the records would read as a change in the work: the build records for `builds` and the token records for `tokens`, on this host and on the hosts of `[flow] hosts`, the defect issues for `escaped_defects`, and a source of pull requests, reviews or, for `repeated_landing_tests`, builds in which the factory log records a gap that has not ended.

For `builds` and `tokens`, a ticket whose work began before every host that has such records had its first one is left out, because only a part of it was recorded; when too few are left, the reason names the host with the latest start. A host that keeps no file of a kind is not a source of it. A host whose records stop while its file stays cannot be told from one that did no work.

### Baseline, limit and flag

The store is read oldest first. Only its lines with the same `landed_state` and `window_seconds` count, and for a metric only its entries of the same `reading` and `id`: another definition starts over. For a reading of the landing queue, only lines with the same `landed_batch_state` count.

1. The baseline of a metric is its first recorded figure, in the store or else now. It does not change. Zero is no baseline of a metric whose higher figure is better, because nothing could be worse.
2. The limit is the limit of the metric's last store entry that has one, else the baseline.
3. When the metric is ratcheted, and each window of the last `hold_seconds` up to `at` has a recorded figure of it, the worst recorded figure in that time becomes the limit if it is better than the limit. A limit never moves the other way.
4. The status is `worse` when the figure is beyond the limit by more than `tolerance` times the limit, or `slack` when that is more, `within` when it is not, and `not_recorded` when there is no figure. `worse_since` is the time of the first entry of the present unbroken run of `worse`. An entry that is `not_recorded` does not end the run.

A metric with `ratchet` false keeps the baseline as its limit.

### Record

A reading is one `flow-metrics-reading/1` object: `format`, `program`, `at`, `landed_state`, `landed_batch_state` when it is declared, `window_seconds`, `metrics[]` and `unavailable[]`. A metric has `id`, `title`, `reading`, `better` (`higher` or `lower`), `tolerance`, `slack`, `figure`, `status`, and, when there is one, `baseline` and `limit`, each `{value, at}`, `change` (the figure minus the baseline), and `worse_since`. `figure` is the `Figure` of [FR-086](./FR-086-flow-measures.md) over `{value, samples}`, with the value to four decimals. `at` of a limit is the time of the reading that set it.

`--at` makes the reading for a past time, so that how work went before is recorded from the same records and by the same rules as the readings that follow. A time after now, or not after the store's last line, is refused.

A `[flow]` key of the configuration file gives each source the command line leaves out, as for `flow round`.

The store is a JSON-lines file. Removing it is the only way to start a program over. A missing file is an empty store. A line that is not a reading, or is a reading of another program, is an error with its line number. `--record` appends and nothing rewrites a line.

### Schedule

The repository ships `ix-board-flow-metrics@.service` and `.timer`, which record one reading a day for a program. Installing them is a separate step, after the readings of past weeks, since a later reading closes the time before it. The records fetched from other hosts are kept in a directory of the program's own under `~/.cache/ix-board/metrics/`, so that two programs read at one time do not write each other's files.

### Exit status

0 when no metric is `worse` and every source named was read; 1 when a metric is `worse` or a source was not read; 3 when the program is unknown or the pack or its metrics are missing or invalid; 4 when the store or the factory log cannot be read or written, or `--at` is refused.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-095-AC-1 | The metrics, the window, the hold time, the minimum and each tolerance are read from `metrics.json` of the change pack. An unknown field or reading, a repeated reading, a `landed_state` that is not final, a reading of the landing queue without a `landed_batch_state`, or a value outside its range is refused. | Test |
| FR-095-AC-2 | Each reading of the table is computed over the tickets, batches and pull requests of its window. A ticket that was cancelled, that landed outside the window or that is not over does not count, one first seen when it was over gives no figure, and one in two batches counts once. | Test |
| FR-095-AC-3 | A figure with too few items, with records that start inside the window or after the work did, or with an unread source is `not_recorded` with the reason, and moves neither the baseline nor the limit. | Test |
| FR-095-AC-4 | The first recorded figure is the baseline and later readings show their change from it. The baseline stays when the limit moves. | Test |
| FR-095-AC-5 | The limit moves to the worst figure of the hold time only when that is better and each window of the hold time has a recorded figure. It never moves in the worse direction, and does not move for a metric with `ratchet` false. | Test |
| FR-095-AC-6 | A figure beyond the limit by more than the tolerance and the slack is `worse` with `worse_since`, and the command exits 1. A figure at the tolerance is `within`. | Test |
| FR-095-AC-7 | A line of the store reads back as the same value. Without `--record` nothing is written, and a malformed line, a reading of another program, a time after now and a time not after the last line are refused. | Test |
| FR-095-AC-8 | A changed `landed_state`, window or `id` starts a new baseline and limit from the first figure read under it. A changed `landed_batch_state` does so for the readings of the landing queue only. | Test |
| FR-095-AC-9 | `queue_time` adds the stays of a batch in the queue, over the batches that landed from it in the window. A batch still in the queue, landed outside the window, or found landed as it joined gives none. An exit in the window of a batch with an unrecorded joining makes it `not_recorded`; a landing outside the queue does not. | Test |
| FR-095-AC-10 | `ejected_landings` counts each eject in the window over the batches that landed from the queue in it, and not a batch that left with its ended group or one found landed as it joined. With no such batch, or with an exit of a batch with an unrecorded joining, it is `not_recorded`. | Test |
| FR-095-AC-11 | `repeated_landing_tests` counts a test as a repeat only when an earlier test of its group with a result had the same main head and pull request heads. A test that was killed gave no result. A missing commit, a landed group without a test, a gap in the build records, or an exit of a batch with an unrecorded joining makes it `not_recorded`; the group of a batch found landed as it joined needs no test. | Test |
| FR-095-AC-12 | `escaped_defects` counts each pull request of a planned ticket whose follow-up ended in the window once when a defect names it. A defect that names no single pull request, no defect at all, unread issues, or merge records that start too late make it `not_recorded`, never zero. | Test |

## Dependencies

- [FR-024](./FR-024-retro-snapshot.md), the attribution of a defect to a pull request.
- [FR-075](./FR-075-stored-plan.md) and [FR-076](./FR-076-landing-groups.md), the moves of a batch in the landing queue and the test of a landing group.
- [FR-086](./FR-086-flow-measures.md), the figures of a ticket and a batch.
- [FR-087](./FR-087-flow-round.md), the defaults of the sources and the hosts they are fetched from.
- [FR-088](./FR-088-factory-event-log.md), the pull request and review events.
