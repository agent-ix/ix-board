---
id: FR-080
title: Write the nightly trace extract of a program's coordinator from its check-in log
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-073"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-079"
    type: depends_on
provenance:
  source: SWM-1029
---
# FR-080: Write the nightly trace extract of a program's coordinator from its check-in log

## Description

`ix-board flow extract-traces` SHALL write the `flow-traces/1` extract that `ix-board flow snapshot` ([FR-073](./FR-073-flow-snapshot-check.md)) evaluates. It reads a program's check-in log and the declared obligations, takes the two facts the declared trace rule pack names, and writes one trace for a window. It defines no rule, limit or duty: the pack and the declared obligations note decide what holds, and the command names no obligation and no limit.

## Behavior

The log is `--checkins`, else `~/.local/state/dev-team/<program>/checkins.md`. A line that starts with an RFC 3339 time is a wake at that time; any other line is not.

The window is `[--from, --to)`. `--to` defaults to the start of today (UTC) and `--from` to one day before `--to`, so without either it is the UTC day before today. The trace is named `--trace`, else `<program>/<date>` for a whole UTC day, else `<program>/<from>..<to>`.

| Fact | Taken as |
|------|----------|
| `longest_wake_gap_seconds` | The longest stretch of the window with no wake, in whole seconds: the largest difference between consecutive points of the window start, the wakes inside it and the window end. A window with no wake gives its whole length |
| `obligations_done` | True when the obligations of `--role` in `--declared` are all done at the end of the window, by the code of `ix-board schedule obligations` ([FR-079](./FR-079-review-schedule.md)) over `--actions`, else the program's own actions file |

The file is written whole to `--out`, replacing an earlier one. A log or declared note that cannot be read is an error with exit 4 and no file is written.

The nightly job (`deploy/systemd-user/ix-board-trace-extract@.service` and `.timer`, `make install-trace-extract PROGRAM=<name>`) writes the extract and then runs `flow snapshot` on it, so a broken rule fails the unit.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-080-AC-1 | The window is the one named; without one it is the UTC day before today, and a window that does not end after it starts is an error. A whole UTC day is named `<program>/<date>`. | Test |
| FR-080-AC-2 | `longest_wake_gap_seconds` is the largest difference between consecutive points of the window start, the wake times inside the window and the window end; lines without a leading time and lines outside the window do not count; a window with no wake gives its whole length. | Test |
| FR-080-AC-3 | `obligations_done` is the result of the declared obligations check of the role at the end of the window. The extract is a `flow-traces/1` document written whole; an unreadable log is an error. | Test |

## Dependencies

- [FR-073](./FR-073-flow-snapshot-check.md), the extract format and its evaluation.
- [FR-079](./FR-079-review-schedule.md), the declared obligations.
