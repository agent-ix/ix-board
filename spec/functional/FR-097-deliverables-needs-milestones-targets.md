---
id: FR-097
title: Record deliverables, needs, milestones and targets in the stored plan
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-013"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-081"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
provenance:
  source: SWM-1485
---
# FR-097: Record deliverables, needs, milestones and targets in the stored plan

## Description

`ix-board plan delivery` SHALL keep, in a program's stored plan
([FR-075](./FR-075-stored-plan.md)), the deliverables of the program, the tickets that deliver
them, what each ticket needs and why, the milestones and the targets. A deliverable is a named
thing that others can use or check. It may be a whole component, a part of one, or something that
is not software. The plan is not tied to components.

## The records

The plan holds them in its field `delivery`, which is left out while it is empty.

| Record | Fields |
|--------|--------|
| `deliverables` | `name`, unique; `title`; `done_when`, the test that it is done; `level`, the level at which it counts as done, `in_place` by default; optional `owner`; optional `component`, the architecture component it belongs to |
| `delivers` | `ticket`; `deliverable`; optional `part`, a name within the deliverable; `level`, the level the ticket brings it to, `in_place` by default; optional `output`, a named output of the ticket ([FR-075](./FR-075-stored-plan.md)) |
| `needs` | `ticket`; `deliverable`; optional `part`; `level`, `in_place` by default; `reason`, why the ticket needs it |
| `milestones` | `name`, unique; `title`; `contents`, the deliverables or parts it is made of, each with an optional level; optional `project`; `opens`, the tickets, batches and delivery waves that wait for it; optional `release`, with its `version` and the `ticket` that carries it out |
| `targets` | `name`, unique; `title`; `on`, one deliverable or one milestone; `by`, a date and time |
| `marks` | `deliverable`; optional `part`; `level`, `agreed` or `proven`; `evidence`; who recorded it and when |

A name is one word of letters, digits, `-`, `_` and `.`, so `deliverable/part` names a part.

## Levels

A deliverable, or a part of one, reaches three levels, lowest first. A higher level includes the
lower ones.

| Level | Reached when |
|-------|--------------|
| `agreed` | It is `in_place`; or tickets deliver it at `agreed` and all of them are done; or a mark says it is agreed |
| `in_place` | At least one ticket delivers it at `in_place`, and every ticket that does is done |
| `proven` | It is `in_place`, and either tickets deliver it at `proven` and all of them are done, or a current mark says it is proven |

A ticket that names no part contributes to every part and to the whole. A part is reached by the
tickets that name it and those that name none.

The whole is `in_place` when all the tickets that deliver it or a part of it at that level are done.
A ticket or a mark that brings one part to `agreed` or `proven` says nothing of the whole. The whole
reaches those levels by a ticket or a mark for the whole, or, while every ticket that puts it in
place names a part, when each of those parts has. Before any ticket puts it in place, its parts are
those that tickets agree.

A ticket is done when its change is in a final state that no cancelling operation led to. Where
its record names an `output`, the ticket is done only while a current observation meets that
output, and the state of its change does not count.

A `proven` mark is current only while no ticket it covers was finished after the mark was made. A
mark of `agreed` stands until it is withdrawn.

## Commands

| Command | Effect |
|---------|--------|
| `plan delivery apply <file>` | Applies a JSON document of records to add, replace or remove, all of them or none |
| `plan delivery deliver <ticket> <deliverable>[/<part>] [--level <level>] [--output <provider>/<output>]`, or `--remove` | Records or removes what a ticket delivers |
| `plan delivery need <ticket> <deliverable>[/<part>] [--level <level>] --because <reason>`, or `--remove` | Records or removes what a ticket needs |
| `plan delivery mark <deliverable>[/<part>] --level agreed\|proven --evidence <text>`, or `--withdraw` | Records or withdraws a level that no ticket brings |

The document of `apply` has the lists of the records table except `marks`, each entry replacing the
one with the same key, and a `remove` object with the keys to remove. The key of a deliverable, a
milestone and a target is its `name`; the key of a `delivers` or `needs` entry is its ticket,
deliverable, part and level.

Each command writes the plan once, with its revision check, and appends one plan event for each
changed deliverable, milestone and target, for each ticket whose `delivers` or `needs` changed, and
for each deliverable whose `marks` changed. An event holds what it replaced and what it left, as the
named handoffs do ([FR-088](./FR-088-factory-event-log.md)). Replaying the events to an earlier cut gives the records as
they were.

## Refusals

A command is refused, and nothing is written, when it would leave the plan with:

- a `delivers`, `needs`, `contents`, `opens`, `on` or `marks` entry that names something the plan does not hold;
- a part that no ticket delivers, in a `needs`, `contents` or `marks` entry;
- a blank title, `done_when`, reason or evidence, a malformed or repeated name, or a repeated entry;
- a milestone without contents;
- a mark of `proven` on something that is not in place, or made by the lane of a ticket that delivers it at `in_place`;
- a chain of unmet needs, milestone links, batch waits and recorded dependencies that leads back to its start, naming the chain. A ticket that needs what only it can bring is such a chain.

The first check and the last apply to every plan command: an edit of a batch or a radius cannot create
such a chain, and an edit of the named handoffs cannot take away a wave or an output that a record
names. Work that is over is no part of a chain. A need that a named output will meet waits for that
output and not for the end of its ticket. A need that a mark of `agreed` could meet before the work
is done makes no chain. A command that changes no wait, such as one that withdraws a mark or an
observation, is not refused for a chain, and neither is a command on a plan that already held one.

A cancelling operation on a ticket marks its `delivers` entries as dropped, and so does recording an
entry for a ticket that was cancelled. A dropped entry stays in the plan, is not done, and is listed
as dropped until it is removed or its ticket is taken up again.

Recording what a ticket delivers needs the change pack, because only its operations marked `cancels`
say whether a ticket that is over was done or cancelled. The record is refused when the lifecycle has
several final states and the pack marks no such operation, and for a ticket that is over in a state
that does not say which it was. A command with such a pack is also refused when it ends a ticket that
delivers something, and leaves what was known of earlier tickets as it was.

Removing a deliverable, or the last ticket that delivers a part, removes the marks on it.

When a batch that a milestone opens is split, the milestone opens both parts. When it is merged
into another, the milestone opens that one.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-097-CON-1 | A plan without delivery records is written byte for byte as before. An ix-board that does not know the field refuses a document that has it, so every host is upgraded before a program records its first deliverable. | Compatibility | Test |
| FR-097-CON-2 | The command names no lifecycle state, repository, branch or build. | Generality | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-097-AC-1 | `apply` adds, replaces and removes records of every list in one write, and appends the events of this requirement, each with what it replaced and what it left. A document with one bad entry writes nothing. | Test |
| FR-097-AC-2 | Two tickets that each deliver a part of one deliverable bring each part to `in_place` as each finishes, and the whole only when both have. | Test |
| FR-097-AC-3 | `agreed` is reached by a finished ticket that delivers it at `agreed`, by a mark, or by being in place. `proven` needs both `in_place` and a finished proving ticket or a current mark. Either level of one part leaves the whole as it was until every part has it. | Test |
| FR-097-AC-4 | A `proven` mark stops counting when a ticket it covers finishes after the mark, and when it is withdrawn. | Test |
| FR-097-AC-5 | A `delivers` entry that names an output counts only while a current observation meets the output, whatever the state of the ticket. | Test |
| FR-097-AC-6 | Each refusal of this requirement leaves the plan and the log unchanged and names the entry at fault. | Test |
| FR-097-AC-7 | A chain through a need, a milestone link, a batch wait and a recorded dependency that leads back to its start is refused by `plan delivery`, `plan radius set` and `plan batch` commands, naming the chain. Finished tickets make no chain, a named output counts from the step that brings it, and withdrawing evidence is never refused for one. | Test |
| FR-097-AC-8 | Cancelling a ticket marks its `delivers` entries as dropped, and a deliverable with a dropped entry is not reached until the entry is removed and other tickets have brought it there. Giving the same entry again, or first recording one for a cancelled ticket, does not count it as done. A pack that cannot tell a cancelled ticket from a done one refuses the record. | Test |
| FR-097-AC-9 | A plan without delivery records reads and writes back unchanged, and replaying the events of a plan with them to an earlier cut gives the records of that cut. | Test |
| FR-097-AC-10 | A plan whose changes name no software idea beyond the repository field that FR-075 requires, with a lifecycle of its own, records and reaches deliverables by the same rules. | Test |

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the stored plan, its named outputs and its delivery waves.
- [FR-081](./FR-081-blast-radius-and-risk.md), the recorded dependencies between tickets.
- [FR-088](./FR-088-factory-event-log.md), the plan events.
