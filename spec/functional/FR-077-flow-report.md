---
id: FR-077
title: Report measures, bottlenecks and owners from the factory log
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-009"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
provenance:
  source: SWM-1030
---
# FR-077: Report measures, bottlenecks and owners from the factory log

## Description

`ix-board flow report --program <P> --pack <DIR>` SHALL read the readings that a replay of the factory log gives (FR-071, FR-088) and print the pack's measures against their targets, the states where changes spent the most time, and the standing of each owner. It holds no measure, owner, source or target of its own: all come from the pack. Its output is printed and never stored by the command.

## Behavior

### Measures

A pack names a `measures_file` of format `flow-measures/1`. Each measure has an `id`, a `title`, a `kind`, and optionally an `owner`, a `source` and a `target`, the most the reading may be. A kind is one of:

| Kind | Reading | Names |
|------|---------|-------|
| `dwell_median` | the median seconds a change stayed in a state | `state` |
| `dwell_max` | the longest such stay in seconds | `state` |
| `violating_items` | how many changes broke a rule in the window | `rule` |

A state a measure names must be in the pack's state list and a rule in its rules, or the pack is refused. A measure id is listed once.

### Stays

A stay is the time from a reading of a change in a state to the next reading of it in another state, or in none. A stay that no later reading ends lasts to the time of the last reading of the log and counts as not ended.

A log holds a line only when something changed, so a change that rests in a state has no line in a later window. A stay keeps its real start and length: a window counts the stays that reach into it, and a stay under way at its end is measured from its real start to the end of the window. For `violating_items`, the last reading of each change before the window stands in as a reading at its start, with its findings, because a rule it breaks is still broken, unless that reading is in a state no move leaves: a finished change does not count in a later window.

### The report

1. Read the readings of the pack's lifecycle, oldest first. `--from` starts the window there. With `--baseline-until` the report covers the window from that time and compares it with the window from `--from` to that time. A reading before the start of a window is carried in as described under Stays.
2. Give each measure its reading, target, owner and source. A measure is `out_of_range` when its reading is above its target. Otherwise it is `incomplete` when it lacks an owner, a source, a target or a reading, and `in_range` when it lacks none. It lists what is missing: `owner`, `source`, `target` or `data`. A missing owner or source never hides a reading.
3. List the states, except those no move of the pack's lifecycle file leaves (such as Closed and Cancelled), with the number of stays, the number not ended, the total, the median and the longest stay, and the change of the longest. The state with the most total time comes first.
4. For each owner the pack names, and `(no owner)`, count the measures in range, out of range and incomplete.
5. With `--baseline-until`, compare each measure's reading since that time with its reading from the readings before it, ended at that time. A lower reading is better.
6. With `--brief`, print only the measures out of range or incomplete, the three states with the most time, and the owners with such a measure.

`--json` prints the report as one object of format `flow-report/1`.

### Exit status

| Exit | Meaning |
|------|---------|
| 0 | every measure is in range and complete |
| 1 | a measure is out of range or incomplete |
| 3 | the pack is missing or invalid |
| 4 | the log could not be read, or has no reading of the pack's lifecycle in the window |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-077-AC-1 | The report reads the readings of the pack's lifecycle by time and leaves out an unfinished last line. A program whose log has no reading in the window is an error. | Test |
| FR-077-AC-2 | Each measure shows its reading, target, owner and source, and is in range, out of range or incomplete. | Test |
| FR-077-AC-3 | The states are ordered by total time, states no move leaves are left out, a stay no reading ended lasts to the last reading of the log, and a stay that began before the start of the window keeps its real start. | Test |
| FR-077-AC-4 | A missing owner, source, target or reading is named for that measure, makes it incomplete unless it is out of range, and does not stop the others. Owners are counted by the status of their measures. | Test |
| FR-077-AC-5 | With a baseline time each measure shows its reading before and since, and whether it fell. A change that does not move, and a rule it still breaks, make the later reading no lower; a rule a finished change broke before the window does not count in it. | Test |
| FR-077-AC-6 | The brief leaves out measures in range and all but three states. | Test |
| FR-077-AC-7 | A pack measure that names a state or rule the pack lacks, a missing state or rule, a repeated id or another format is refused. | Test |

## Dependencies

- [FR-071](./FR-071-flow-check.md), the log format and the pack.
- [FR-088](./FR-088-factory-event-log.md), the log the readings are replayed from.
