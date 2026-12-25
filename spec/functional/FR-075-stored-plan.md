---
id: FR-075
title: Store a program's plan and change it only by declared moves
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-011"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-019"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
provenance:
  source: SWM-1022
---
# FR-075: Store a program's plan and change it only by declared moves

## Description

`ix-board plan` SHALL keep a program's plan in its program document and change it only by commands. The plan holds changes, batches and landing groups, each with its lifecycle, its current state, its place in the order and its lane, and a history of every command.

States, the operations that move an item between them and every limit SHALL come from the lifecycle and rule pack of the item's kind. ix-board defines no state, transition, guard or limit. An operation the lifecycle does not declare from the item's state is refused.

`plan` reads no tracker and no code host. It writes only the program document.

## The plan document

The plan is the field `plan` of the program document ([FR-019](./FR-019-program-scope-check.md)), written with its revision check ([FR-055](./FR-055-one-scope.md)). It is not written while it is empty. An ix-board that does not know the field refuses the document, so every host is upgraded before a program gets its first plan item.

| Part | Holds |
|------|-------|
| `changes` | The ticket, which is the id, one repository, and its blast radius once one is recorded ([FR-081](./FR-081-blast-radius-and-risk.md)) |
| `batches` | A name, the repository of its first member and the other repositories of its members ([FR-081](./FR-081-blast-radius-and-risk.md)), and its member tickets in order |
| `landing_groups` | A name, one repository and its member batches in merge order, each with the time it joined |
| `history` | One event per item a command changed: when, who, the command, the item, the operation, `from` and `to` (the state before and after; for a `radius set`, the earlier and the new blast radius as JSON text, [FR-081](./FR-081-blast-radius-and-risk.md)), the other items, the reason, and a guard that was not checked |

Every item also has a `status`: the id of its lifecycle, its state, when it entered it, its lane, and while it waits the reason, what it waits on, since when, who recorded it and the state it returns to.

The order of each list is the plan order. A name is unique in the plan and its history, and is never a ticket identifier. The order of the landing groups is the landing order across repositories.

The relay bounds a program document. A plan write that would leave less than 32 KiB of that bound for the rest of the program is refused, so a long history cannot stop the other program commands.

## Lifecycles

Each kind has its own rule pack ([FR-071](./FR-071-flow-check.md)), named by flag or environment, without a default:

| Kind | Flag | Environment |
|------|------|-------------|
| change | `--change-pack` | `IX_BOARD_PLAN_CHANGE_PACK` |
| batch | `--batch-pack` | `IX_BOARD_PLAN_BATCH_PACK` |
| landing group | `--landing-pack` | `IX_BOARD_PLAN_LANDING_PACK` |

The pack's `lifecycle_file` has format `lifecycle/1`: `id`, `title`, `states`, and `moves` of `from`, `to`, `operation` and `guard`. A command needs the packs of the kinds it touches. An item whose lifecycle is not the one its pack names is refused.

Three properties are read from the shape of the lifecycle, never from a state's name:

- The start state is the one state no other state leads to. A lifecycle with none or several is an error.
- A state no move leaves is final. An item in a final state takes no further command, and a container in a final state no longer holds its members.
- A state that one operation leaves to several states is a wait. Such an operation returns the item to the state it waited from, and to no other.

## Behavior

### Moves

Every change of state goes through one function. It finds the operation among the lifecycle's moves from the item's state, and refuses otherwise, naming the lifecycle, the state, and either the states the operation is declared from or the operations the state has.

A move that names a guard is made without checking it, and the event and the output say so. A guard is a rule of the pack on the facts as they are after the move, and `lifecycle/1` does not say which facts an operation sets. A guard is never reported as holding.

### Commands that make an operation

A command that changes the plan's own data makes the operation of the same purpose, so data and state change together. `plan move` refuses these operations and names the command.

| Command | Item | Operation |
|---------|------|-----------|
| `plan assign <item> <lane>`, `--none` | the item | `assign`, `unassign` |
| `plan batch add`, `remove`, `merge` | the batch | `add`, `remove`, `merge` |
| `plan batch split`, `plan eject <ticket>` | the batch | `split` |
| `plan landing add` | the group; the batch | `add`; `join_landing` |
| `plan eject <batch>` | the group; the batch | `eject`; `eject` |

When the lifecycle of the item itself declares the operation anywhere, it must be declared from the item's state. When it declares it nowhere, only the plan's data changes.

When the members of a container change, the operation must be declared from the container's state, or the container must still be in its start state, where only the data changes.

`leave_landing` is refused by `plan move` while a landing group that is not final holds the batch.

### Commands

| Command | Effect |
|---------|--------|
| `show [item]` | The plan, or one item with its history. Needs no pack. |
| `next --lane <lane>` | What the lane takes next |
| `add <ticket>… --repository <owner/name>` | Puts tickets in the plan as changes in the start state |
| `batch create <name> <ticket>… [--lane]` | A batch of changes, of one repository or several, in the order given |
| `batch add`, `batch remove` | Changes the members; new ones go last |
| `batch split <name> --into <new> <ticket>…` | Moves members to a new batch directly after it, with the same lane |
| `batch merge <into> <from>` | Appends the members of one batch to another and removes the emptied one |
| `landing create <name> --repository <owner/name> [--lane]` | An empty landing group |
| `landing add <group> <batch>` | Adds a batch of the group's repository only, last |
| `landing order <group>`, `order <item>` with `--before <item>`, `--after <item>`, `--first` or `--last` | Moves the item within its queue |
| `assign <item> <lane>` or `--none` | Sets or clears the lane |
| `move <item> <operation> [--to <state>]` | Makes one declared move |
| `hold <item> --reason <text> [--on <what>] [--operation <name>]` | Makes the declared move into a wait. The operation is needed when the state has several. |
| `release <item>` | Makes the declared move back to the state the item waited from |
| `eject <item> --reason <text>` | Takes a member out of its batch or landing group; the others stay in order |
| `radius set <ticket>`, `radius show <ticket>` | Records or prints a change's blast radius ([FR-081](./FR-081-blast-radius-and-risk.md)) |

A ticket is in one batch that is not final, and a batch in one landing group that is not final. A batch keeps at least one member. The members of a batch in such a landing group do not change.

A wait entered from a wait keeps the state the first one is to return to.

### Queues

The queue of an item is its container's members when it is in one that is not final. Otherwise it is the items of its kind in the same state that are in no such container. For a landing group it is all landing groups.

`next` looks at every item that is not final and in no container that is not final. It leaves out an item that waits, listing it with the reason, an item another lane holds, and an item without a lane that could not be assigned from its state. It leaves out a change when the batch of the last command in the history that put it into a batch or took it out still holds it and has ended, because no command moves its members when the batch ends, and lists it apart with the batch and its final state. A change that went on to a later batch, or was taken out of one (remove, eject, split, merge), is not left out for an earlier batch, and an ended landing group leaves out nothing: its batches may still land. It gives the lane's own items before those without a lane; then landing groups, batches and changes in that order; then the state furthest along in the lifecycle's list; then the plan order. The first is the next one, with the operations declared from its state.

### Limits

`batch create`, `batch add`, `batch merge` and `landing add` run every rule of the pack that has a limit on the container as it would be, with the evaluator of FR-071. A broken rule refuses the command, naming the limit, its amount and the record that declares it. A rule that cannot be told is listed in the output with the facts that are missing.

The plan supplies these facts, by name:

| Fact | Value |
|------|-------|
| `members` | How many members the container has |
| `observed_at` | The time of the command |
| `first_member_at` | When the first member still in the group joined; null for an empty group |
| `taking_members` | Whether the lifecycle declares `add` from the group's state |

### Facts for the flow check

For a change of the flow check the plan gives `assigned` and `ticket_ready` when its source gave none. `plan::facts::supply` does this, and `flow check` calls it before the evaluation, so FR-071 reads the plan for these two facts.

- `ticket_ready` is true when every ticket of the change has been in a state that the pack's `states` names by `ticket_ready` true, and false when one ticket has not.
- `assigned` is true when a ticket has a lane, its own or its batch's, and false when none has.

A ticket that is not in the plan, or a plan of another lifecycle, leaves the fact missing with the reason, unless another ticket settles it.

### Writes

A write names who made it: the caller's verified lane address, else the local user. Without `--revision` a command that meets a concurrent write reads the program again and repeats its checks. With `--revision <n>` it is refused unless the program is at that revision. A refused command writes nothing.

| Exit | Meaning |
|------|---------|
| 0 | done |
| 2 | refused: the move, the limit, the revision or the plan does not allow it |
| 1 | `landing test`: the group's test ran and failed; the failure is recorded |
| 3 | an unknown item or program, a missing or malformed pack, or no evaluator |
| 4 | the program store or a rule run failed |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-075-AC-1 | The plan is stored in the program document and read back unchanged; an empty plan leaves the document without the field; other program edits keep the plan. | Test |
| FR-075-AC-2 | A declared move changes the state and its time and records one event with who, when, the command, the operation and both states. | Test |
| FR-075-AC-3 | An operation the lifecycle does not declare is refused naming the lifecycle, and one declared from other states only is refused naming the item's state and those states. Nothing is written. | Test |
| FR-075-AC-4 | A lifecycle with another format, an unknown field, an id other than the pack's, a move to an undeclared state or no single start state is an error with exit 3, as is an item of another lifecycle and a pack that is needed and not named. | Test |
| FR-075-AC-5 | A move with a guard is recorded and printed as not checked, naming the guard. | Test |
| FR-075-AC-6 | `hold` records the reason, what is waited on and the state left; `release` returns to that state only; a wait entered from a wait keeps it. `move` into a wait is refused. | Test |
| FR-075-AC-7 | Batch create, add, remove, split, merge and eject keep the order of the members and record an event naming those moved. A member of another live batch and removing the last member are refused. | Test |
| FR-075-AC-8 | Members of a container past its start state change only by a declared operation, which is made with the change; `plan move` refuses that operation and names the command. | Test |
| FR-075-AC-9 | `landing add` moves the group and the batch by their declared operations in one write, and `eject` takes the batch out by its own while the others stay in order. A batch of another repository, or with members in another repository, is refused. | Test |
| FR-075-AC-10 | `order` moves an item within its queue only; the other items keep their order. | Test |
| FR-075-AC-11 | `next` gives the lane's own items before unassigned ones, follows the state and plan order, lists waiting items with their reason, and offers no item that is final, in a live container, held by another lane or not assignable from its state. A change that its last batch command left in a batch that ended is left out and listed apart with that batch and its final state; a change that went on to a later batch or was taken out of one, and a batch of an ended landing group, are not. | Test |
| FR-075-AC-12 | A command that would break a limit rule of the pack is refused naming the limit, its amount and its source, and nothing is written. A limit rule that cannot be told is listed with its missing facts. | Test |
| FR-075-AC-13 | With `--revision` a command is refused when the program is at another revision, also when it changes while the command runs. Without it the command is applied to the program as it then is. | Test |
| FR-075-AC-14 | `assign` makes the lifecycle's operation when it declares one and only sets the lane when it does not; an item in a final state is refused. | Test |
| FR-075-AC-15 | The plan gives `ticket_ready` and `assigned` as stated, never replaces a fact that was read, and leaves a fact missing with the reason when a ticket is not in the plan. | Test |
| FR-075-AC-16 | `show` prints the plan or one item with its events as text and as JSON, without a pack. | Test |
| FR-075-AC-17 | A write that would leave less than the reserve of the document bound is refused. | Test |
| FR-075-AC-18 | A change whose state no move leaves is stored as `ended` and printed so by `show --json`, so a reader of the plan needs no lifecycle to tell finished work from planned work. | Test |

## Dependencies

- [FR-019](./FR-019-program-scope-check.md), the program document.
- [FR-055](./FR-055-one-scope.md), the program store and its revision check.
- [FR-071](./FR-071-flow-check.md), the rule pack and the evaluator.
