---
id: FR-101
title: Compare the plan with others that have more capacity or another order
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-091"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-100"
    type: depends_on
provenance:
  source: SWM-1491
---
# FR-101: Compare the plan with others that have more capacity or another order

## Description

`ix-board factory forecast --program <P> --compare <file>` SHALL put the finish of one deliverable,
milestone, release, target or of all open work beside its finish in other plans. The answer also
says how many more workers, build machines and reviewers bring it sooner before the needs between
tickets hold it.

## Inputs

- The plan, the log and the lane roster of the program, as for a forecast
- A question as JSON:

| Field | Holds |
|-------|-------|
| `about` | One of `deliverable`, `milestone`, `release` (the milestone that has it) or `target`, with its name. Absent for all open work |
| `plans[].name` | What the other plan is called |
| `plans[].add` | `workers`, `build_machines` and `reviewers` beside those there are |
| `plans[].lane_slots`, `plans[].environment_slots` | Other slot counts, as in a scenario of FR-091 |
| `plans[].order` | Tickets and batches that go first |

## Outputs

- A text, or `forecast-comparison/1` with `--json`

## Behavior

### The other plans

Every plan SHALL be scheduled from the same evidence, cut, seed and number of replays. In each replay
a ticket has the same durations in every plan, so what differs between two plans is their capacity
and order. A comparison is never issued. An ordinary forecast draws its
durations in the order of placement, so its median can differ a little from that of the plan as it is
in a comparison.

An added worker takes any work that is assigned to no lane. An added build machine is as large as the
largest one observed, and free. An added reviewer serves each repository that has a reviewer. If no
worker, build machine or reviewer is known, then none can be added, and the answer says so. At most
100 of each can be added.

### What each plan gives

For the plan as it is and for each other plan the answer holds the finish range or the reason that
there is none, how much sooner its median is, the chance of the target, and the share of the replays
in which a wait of each kind led to the finish.

One more plan, `needs_only`, has no limit on workers, build machines and reviewers. What the tickets
need from each other, merge slots, environments and holds still hold it. No added capacity makes the
finish much sooner than this.

### Where adding stops helping

For workers, build machines and reviewers, each with the others as they are, the comparison SHALL
look for a number to add, up to 64, whose median is close to that of 64 more while the median of one
fewer is not. More capacity can also place the work in another order and end it a little later. Two medians
are close when they differ by at most a fiftieth of the time that is left in the plan as it is. 0 means that
more bring little.

The answer says what holds the finish from there on. That is the needs between tickets when the
median is close to that of `needs_only`, else the kind of wait other than those needs that led to the
finish in the most replays with 64 more. It can be the resource itself: the tickets are assigned to particular
workers, or 64 more are not enough.

If the plan as it is has no estimate, then this part is left out.

### Unknown capacity

The answer names each worker, build machine, environment and group of reviewers whose capacity was not
observed. Such a resource limits no plan, so
more of it changes nothing.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-101-AC-1 | A plan that changes nothing has the finish of the plan as it is. In another order each ticket keeps its durations in every replay. | Test |
| FR-101-AC-2 | An added build machine has the whole size of the largest observed one, and added reviewers raise the count of a repository that has one and of no other. | Test |
| FR-101-AC-3 | With one worker and four free tickets, two more bring the finish sooner. The answer gives the number after which the needs between tickets hold it: one fewer is not close to many more. It says that no build machine and no reviewer is known. | Test |
| FR-101-AC-4 | For a target the answer gives the chance of its date in each plan. A name that the plan does not have open, an unknown lane and capacity that cannot be added are refused with the name. | Test |
| FR-101-AC-5 | The same log, question, seed and run count give the same answer. | Test |
| FR-101-AC-6 | With many workers and one reviewer, more workers bring little and the answer names reviewers. With one of each, more of one names the other. With all tickets assigned to one worker it names workers. Without history it gives the reason and nothing about more capacity. | Test |

## Dependencies

- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the schedule, its samples and scenarios.
- [FR-100](./FR-100-forecast-what-is-delivered.md), the finish of what is delivered.
