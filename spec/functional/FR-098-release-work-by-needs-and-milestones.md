---
id: FR-098
title: Hold and release work by its needs and by the milestones that open it
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-097"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-090"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-091"
    type: depends_on
provenance:
  source: SWM-1486
---
# FR-098: Hold and release work by its needs and by the milestones that open it

## Description

While a need of a ticket is not met, ix-board SHALL withhold the ticket and name the need, its
reason and the open tickets that deliver it. While a milestone that opens a ticket is not reached,
ix-board SHALL withhold the ticket and name the milestone and what is left in it, unless the ticket
names needs of its own.

The holds come from the one eligibility function that `plan next`, the read models
([FR-090](./FR-090-factory-read-models.md)) and the forecast
([FR-091](./FR-091-forecasts-and-resource-scheduling.md)) already share. No second dependency graph
exists.

## Behavior

### Needs

Read the exact governing plan revision and one evidence cut for the ticket's declared needs, typed waits and milestone links. The evaluator returns met, open with attributed evidence, or unresolved with the missing or conflicting source. Board projections including the Gantt, forecast, readiness and assignment derive from the same evaluation. A new protected action must recheck the evaluation when its plan or evidence fence changes.

A need is met when the deliverable or part it names has reached the level it names
([FR-097](./FR-097-deliverables-needs-milestones-targets.md)). It is released at that moment,
whatever else is open in the same deliverable, batch or wave.

### Milestone links

A milestone is reached when each of its contents has reached its level: the level the entry names,
or the one the deliverable declares.

An entry of `opens` names a ticket, a batch, or a delivery wave of the plan. It opens the ticket,
every member of the batch, or every member of the wave, as they are when the hold is read. The
opened work may belong to any project of the program.

A ticket follows its own needs in place of the milestone link when it has a `needs` entry or a named
input ([FR-075](./FR-075-stored-plan.md)). Being placed in a later wave, or after a milestone, holds
nothing by itself: only a recorded need, a recorded milestone link or another recorded wait does.

A target holds nothing.

### Holds

| Hold | Evidence |
|------|----------|
| `deliverable_open` | the deliverable and part, the level needed, the typed why and evidence cut, the open tickets that deliver it, and what no open ticket will bring |
| `milestone_open` | the milestone, the typed edge for each unmet content, the open tickets that deliver them, and what no open ticket will bring |

A ticket that needs the agreement on something it makes itself waits for the agreement, not for its
own work.

What no open ticket will bring is one of: no ticket delivers it, the ticket that delivered it was
cancelled, a named output has no current observation, or a mark is awaited.

A batch is withheld while a member has such a hold. Its members that have none are offered on their
own, as for a recorded dependency. A hold that only members of
the same batch will release does not hold the batch.

### Waves and forecasts

A batch waits, in the derived waves, on the batches that hold the open tickets of these holds. A
forecast places the held ticket after those tickets. A hold with something that no open ticket
will bring has no finish that can be placed, so the ticket has no estimate and names what is missing.

A view in the `factory-view/1` contract gives each open ticket of these holds as a
`dependency_open` hold, and what no open ticket will bring as a `manual_hold`. Its display reason is rendered from the typed edge; a display string cannot create or release a hold. Unknown or invalid dependency input produces an unresolved hold without a finish estimate. Evidence withdrawal, expiry or an updated plan invalidates the applicable current evaluation and triggers reassessment of the exact affected cases.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-098-AC-1 | A ticket that needs one part is offered as soon as the part reaches its level, while another part of the same deliverable and other tickets of the same earlier wave are open. | Test |
| FR-098-AC-2 | `plan next` and `why_not_moving` name the same unmet need with its level, reason and open tickets, judged at the same moment when an observation can expire. | Test |
| FR-098-AC-3 | A milestone that opens a batch holds its members until every one of the milestone's contents is reached, and the hold names what is left. It keeps holding them after the batch is split or merged. | Test |
| FR-098-AC-4 | A ticket of an opened batch or wave that has a need or a named input is held by that alone, and is offered before the milestone is reached. | Test |
| FR-098-AC-5 | A delivery wave that no milestone opens is not held by the wave before it, and a target holds nothing. | Test |
| FR-098-AC-6 | A milestone opens a ticket of another project of the program by the same rules. | Test |
| FR-098-AC-7 | The derived waves place a batch after the batches that hold the open tickets of its needs and milestones. | Test |
| FR-098-AC-8 | A forecast places a held ticket after the tickets that release it, and gives no estimate for a ticket whose hold names something no open ticket will bring, naming it. | Test |
| FR-098-AC-9 | A hold that only members of the same batch will release does not withhold the batch. | Test |
| FR-098-AC-10 | A `factory-view/1` result carries no hold kind that its earlier readers do not know. | Test |

## Dependencies

- [FR-097](./FR-097-deliverables-needs-milestones-targets.md), the records and levels.
- [FR-075](./FR-075-stored-plan.md) and [FR-081](./FR-081-blast-radius-and-risk.md), `plan next` and the recorded waits it keeps.
- [FR-090](./FR-090-factory-read-models.md), the eligibility function and the holds.
- [FR-091](./FR-091-forecasts-and-resource-scheduling.md), the schedule.
