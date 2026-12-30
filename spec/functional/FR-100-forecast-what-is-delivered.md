---
id: FR-100
title: Forecast each deliverable, milestone, target and release
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-091"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-097"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-099"
    type: depends_on
provenance:
  source: SWM-1490
---
# FR-100: Forecast each deliverable, milestone, target and release

## Description

For a plan that records what its tickets deliver, `ix-board factory forecast`
([FR-091](./FR-091-forecasts-and-resource-scheduling.md)) SHALL give a finish range for each deliverable, milestone
and release that is not there yet, and for each target the chance that its date is made. Both come
from the same replays as the ranges of the tickets.

## Behavior

### Goals

A goal is a deliverable that is not done, a milestone that is not reached, or a release that has not
shipped. What a goal still needs is what the delivery report
([FR-099](./FR-099-what-is-left.md)) names at the cut of the forecast:

| Goal | Ends in a replay with |
|------|------------------------|
| Deliverable | The last open ticket that brings it to the level at which it counts as done |
| Milestone | The last open ticket that brings what is left in it |
| Release | The last of those tickets and the release ticket |

A ticket brings its output when the ticket ends, also when the output may be observed earlier. The
state of a ticket is the one the log gives at the cut, also before it is in the plan: a landed ticket
has brought its output, and a cancelled one brings nothing.

The range of a goal is the 10th, 50th and 90th percentile of its ends over the replays. The last
ticket can differ from one replay to the next, so the range of a goal is not that of any one ticket.
Its chain of binding waits is that of the replay which gave the median. Its sample count is the
smallest of its tickets that have samples, and 0 when none has.

`waits` gives, for each kind of constraint, the share of the replays in which a wait of that kind is in
the binding chain of the ticket that ended the goal. A ticket that waits for its own earlier operation
waits for nothing. One replay can hold waits of several kinds, so the shares do not add up to
the whole.

### No estimate

If a ticket that a goal needs has no estimate, then the goal has none, and its reason names that
ticket. The same holds for a gap of the delivery report, for a release ticket that was cancelled and
for a release that names no ticket.

### Targets

The chance of a target is the share of the replays in which what it is on ends at or before its date.
If that has no estimate, then the target has no chance. A target changes no placement. Shares are in
basis points and are rounded down.

### The record

An issued forecast holds the goals and targets beside its items, under the same id, seed and run
count. They are left out when the plan records no deliverables. The `delivery` section of
`factory view` ([FR-090](./FR-090-factory-read-models.md)) carries those of the newest issued forecast,
when it was made for the plan revision of the cut. If it has none, then `no_forecast` says why.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-100-AC-1 | With two tickets that bring one deliverable, its end in every replay is the later of the two, and its median is not before the median of either. | Test |
| FR-100-AC-2 | A goal with a ticket that has no estimate has none either and names the ticket. So has one with a gap, with a cancelled release ticket or without a release ticket. | Test |
| FR-100-AC-3 | The chance of a target is the share of the replays that end by its date: none for a date before every end and all for a date at the last end. A target on a goal without an estimate has no chance. | Test |
| FR-100-AC-4 | A goal names the kinds of constraint in the binding chain of its end, each with its share of the replays, and no wait of a ticket for its own operations. | Test |
| FR-100-AC-5 | The same log, seed and run count give the same goals and targets, and a target changes no placement. | Test |
| FR-100-AC-6 | The `delivery` section carries the goals of the newest issued forecast of the plan revision, and none of a forecast for another revision, with the reason. | Test |
| FR-100-AC-7 | The forecast of a plan without delivery records has neither goals nor targets, and its record is that of FR-091. | Test |
| FR-100-AC-8 | A ticket that the log saw cancelled leaves its deliverable without an estimate, and one that it saw end has brought its output, before either is in the plan. | Test |

## Dependencies

- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the replays, samples and issued forecasts.
- [FR-097](./FR-097-deliverables-needs-milestones-targets.md), the records.
- [FR-099](./FR-099-what-is-left.md), what is left of each.
