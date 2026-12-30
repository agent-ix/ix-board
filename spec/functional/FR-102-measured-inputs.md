---
id: FR-102
title: Forecast from measured build times and the workers that are there
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-091"
    type: depends_on
provenance:
  source: SWM-1489
---
# FR-102: Forecast from measured build times and the workers that are there

## Description

A forecast of [FR-091](./FR-091-forecasts-and-resource-scheduling.md) SHALL take the run time of builds
from finished builds of the same targets, keep the time that work waited apart from the time it was
worked on, and place work on the workers that the log shows. It SHALL say of each input whether it is
measured, set or unknown.

## Inputs

- The events of the build source: when each request was queued, was given a machine and ended, and
  whether it ran
- The events of the lane source: assignments, ended turns and quiet lanes
- The stays of finished tickets, the plan, and the lane roster of the program

## Outputs

- In `forecast-issued/1` and `/2`: `basis` on each resource, `workers`, and `build_times`

## Behavior

### Waiting and working

A sample keeps three times for each stay: the time in which a build of the item ran, the time in which
its builds only waited for a machine, and the rest. A build has its machine from its admission, or its
start where no admission is recorded, until it ends. Builds that overlap count as one run.
A batch has the builds of its landing group too, when it was in the group as the build was requested. The machine time of a cancelled build is a run.

The schedule places the waits for a worker and for a build machine itself. So that these are not
counted twice, a sample SHALL leave out:

- the stay in a queue state (planned, ready, assigned, queued or pending), when a later stage of the
  same journey needs a worker whose capacity is known. For a ticket with named steps this holds for the
  step that takes the worker;
- the time in which the builds of a stay only waited, when the stage needs a build machine whose
  capacity is known, or is a queue state before such a stage.

Where that capacity is unknown the schedule places no such wait, and the sample keeps the time.

### Build times

In a stage that needs a build machine, the machine SHALL be reserved for the time in which builds run,
and not for the rest of the stage. The rest follows the builds. A worker, a merge slot and an
environment are reserved for the whole stage without a break. Where the sampled stay shows no build,
the machine is reserved for the whole stage. The exception is the work of a worker, which then takes
no machine.

A run in a sampled stay takes a run time drawn from the finished builds of the targets that the open
batch builds for the same purpose, or of the targets of its checks when it names no such purpose. This
holds for a run that is one whole build of a batch within the stay. Any other run keeps its time. It
needs as many of these builds as a stage needs journeys. A build counts when it ran, and it got its machine and ended at exact times with no gap of the build source
between them. A build that was cancelled, or that gave a stored result without running, does not count. With
too few of these builds the forecast keeps the run time of the sampled stay.

For each set of targets of the open batches the forecast names the number of builds found, the number
needed, and the median of the run time and of the wait before it.

### Workers

A general lane is there when its lane source gave an event of it within the 7 days before the cut. The
schedule SHALL leave out a general lane of the roster that is not there, when another general lane of the
same server is there, unless open work is assigned to it. A scenario that names the lane brings it back. If no
general lane of a server gave an event in that time, then the log says nothing about its lanes and all
of them count.

The forecast names how many general lanes the roster has, how many of them were seen, and those left
out.

### Measured, set or unknown

| Basis | Holds for |
|-------|-----------|
| `measured` | A build machine with a capacity sample, a lane that was seen, a confirmed booking of an environment, and the run time of a set of targets with enough builds |
| `set` | A lane or reviewer that only the roster names, the merge slot of a repository, and capacity from a scenario |
| `unknown` | What has no capacity, and the run time of a set of targets with too few builds |

A forecast that was issued without these fields is read as before.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-102-AC-1 | With a known worker, a queued ticket whose samples waited an hour in the queue starts at once on a free worker. Without a roster it keeps the hour. | Test |
| FR-102-AC-2 | With a known build machine, a sampled stay of 60 minutes with 20 minutes of waiting for a machine and 10 minutes of running takes 40 minutes, and a second build can use the machine after the first 10. With no capacity sample the stay takes 60. With one worker or one merge slot the second stay starts after the first ends. | Test |
| FR-102-AC-3 | With enough finished builds of the same targets their run times replace those of the sampled stays. A stay with two runs takes two draws. A run for another purpose keeps its time. A cancelled build, a stored result, an inexact time and a gap do not count. | Test |
| FR-102-AC-4 | With too few finished builds the entry says `unknown` with the number found and needed, and the run times of the stays are kept. | Test |
| FR-102-AC-5 | A lane without an event in 7 days is left out and named when another lane of its server had one. It is kept when open work is assigned to it, when a scenario names it, and when no lane of its server had an event. | Test |
| FR-102-AC-6 | Each resource of a forecast has its basis, and a record without the new fields is read. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the events of builds and lanes.
- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the samples and the schedule.
