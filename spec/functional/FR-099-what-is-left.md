---
id: FR-099
title: Show what is delivered, what is left and what it waits on
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-097"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-098"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-090"
    type: depends_on
provenance:
  source: SWM-1487
---
# FR-099: Show what is delivered, what is left and what it waits on

## Description

`ix-board plan delivery show [<name>] [--json]` SHALL print, for the program or for one release,
milestone, deliverable, target or ticket, what is delivered, what is left, and what each remaining
piece waits on and why. The section `delivery` of `factory view`
([FR-090](./FR-090-factory-read-models.md)) SHALL give the same report at any cut. It is given only when
it is asked for by name, so the default result keeps its shape.

## Behavior

### The report

The report has the format `plan-delivery/1`.

| Part | Content |
|------|---------|
| `deliverables` | Each with its title, `done_when`, component, the level it counts as done at, the highest level reached, whether it is done, its parts with the same, the tickets that deliver it with their level, state and progress, and the open tickets and gaps between it and the level it counts as done at |
| `tickets` | Each ticket with a `delivers` or `needs` entry, a recorded dependency or a milestone that opens it: what it delivers, and every need, met or not, with its level, reason and open tickets |
| `milestones` | Each with its contents, how many are done of how many, what is left, whether it is reached, its project, the work it opens with the tickets that each link still holds, and its targets |
| `releases` | The milestones that carry a `release`: the version, the release ticket with its state and progress, what goes in, what is left, and for each piece that is left its open tickets and their unmet needs |
| `targets` | Each with its date, what it is on, whether that is done, and whether the date has passed |

### Progress

A ticket's progress is one of these, so that queued work is never shown as blocked:

| Progress | When |
|----------|------|
| `done` | It is done |
| `dropped` | It was cancelled. A release whose ticket was cancelled has not shipped |
| `blocked` | Work on it has started, and it has an unmet hold or a recorded wait |
| `running` | Work on it has started, and it has neither |
| `queued` | Work on it has not started; its unmet holds are listed as what it waits on |

Work on a ticket has started when its change is past the start state of its lifecycle and past the
states from which it is assigned to a lane. A ticket that was put on hold before that is still
`queued`. Where the command has no change pack, work has started when the ticket or its open batch
has a lane. A recorded wait is the ticket's own or that of its open batch.

### Waits without a reason

A recorded dependency ([FR-081](./FR-081-blast-radius-and-risk.md)) appears among the needs of its
ticket as a need of the whole ticket it names, with `reason` absent. The report counts the needs
without a reason. A need that the milestone lines do not show, because it is the ticket's own, is
marked `direct`.

### Nothing to deliver

A deliverable that no ticket delivers, a milestone whose contents include one, and a dropped entry
are listed under `gaps`, each with its name and cause.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-099-AC-1 | For a release of several deliverables the report names those that are done, those that are left, the tickets that deliver each remaining one, their progress, and their unmet needs with reasons. | Test |
| FR-099-AC-2 | A ticket in the start state with unmet needs is `queued`, and one that has started with an unmet need or a recorded wait is `blocked`. A ticket that waits to be assigned is `queued`. | Test |
| FR-099-AC-3 | A ticket lists every need it has, met and unmet; a recorded dependency is listed without a reason and counted. | Test |
| FR-099-AC-4 | A milestone names its contents, what is left, the work it opens in each project, the tickets that each link holds, and the targets on it. | Test |
| FR-099-AC-5 | A deliverable that no ticket delivers and a dropped entry are listed as gaps, and a milestone with either is not reached. | Test |
| FR-099-AC-6 | `show <name>` prints one release, milestone, deliverable, target or ticket, and refuses a name the plan does not hold. | Test |
| FR-099-AC-7 | The `delivery` section of `factory view` at an earlier cut gives the records and levels of that cut, is given only when it is asked for by name, and writes nothing. | Test |
| FR-099-AC-8 | A deliverable names only the open tickets that bring it to the level it counts as done at. When the work is in place, no ticket brings the proof that it needs and nobody has recorded it, the deliverable says so. | Test |

## Dependencies

- [FR-097](./FR-097-deliverables-needs-milestones-targets.md), the records and levels.
- [FR-098](./FR-098-release-work-by-needs-and-milestones.md), the holds.
- [FR-090](./FR-090-factory-read-models.md), the sections and cuts of `factory view`.
