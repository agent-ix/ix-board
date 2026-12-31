---
id: FR-081
title: Record a change's blast radius and risk level, order work by it, and size its review to the declared level
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-075"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-067"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-071"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-072"
    type: depends_on
provenance:
  source: SWM-1077
---
# FR-081: Record a change's blast radius and risk level, order work by it, and size its review to the declared level

## Description

`ix-board plan` SHALL store, for each change of a program's plan ([FR-075](./FR-075-stored-plan.md)), its blast radius: the tickets it depends on, the repositories and files it changes, its risk level with the reason, and the builds it is expected to take. `plan next` SHALL withhold work whose dependency is open or whose files an item in progress changes. `review merge-ready` ([FR-067](./FR-067-review-merge-ready.md)) and `review gate` ([FR-072](./FR-072-merge-gate.md)) SHALL require the review methods of the change's recorded level on top of those every change needs.

The levels are records of the change rule pack ([FR-071](./FR-071-flow-check.md)). ix-board names no level and no condition: editing the record changes what the commands require, with no change of code.

## Behavior

### The risk record

The pack's `pack.json` may name a `risk_file`. That file holds `levels`, lowest first; `source` and `about` are prose and are not read. A level's place in the list is its rank.

| Field | Holds |
|-------|-------|
| `name` | The level, as a radius records it; one word, unique |
| `any_of` | The conditions that put a change at the level, any one of them; prose for the planner |
| `design_check` | Whether a change at the level needs a design check before coding |
| `review_methods` | The review method ids a change at the level must have a record of; no blank, no repeat |
| `coder`, `reviewer` | Who works and reviews a change at the level; words for the lead, not checked |

The record may also hold `size_inputs` and `complexity_factors`: the names a change's size is recorded by (such as files, diff_lines) and the names of its yes-or-no complexity factors. A blank, spaced or repeated name fails the pack.

A level that leaves out a method of the pack's `required_reviews` makes the pack fail to load, as does an empty list, a blank or repeated name and an unknown field. A level adds methods; it never removes one every change needs.

### The blast radius

The radius may also hold the change's size, complexity factors, consequence, estimate and actuals, each left out until it is given.

`plan radius set <ticket>` records the parts it names and keeps the others:

| Flag | Part |
|------|------|
| `--depends-on <ticket>`, repeated | Producing ticket selectors. Each must resolve to a uniquely matching FR-097 typed dependency edge supplied in the same edit or already recorded for the exact waiting and producing tickets. |
| `--repo <owner/name>`, repeated | Repositories the change touches |
| `--file <path>`, repeated | Files the change touches, by their path in the repository |
| `--risk <level> --reason <text>`, together | The risk level, one the change pack's risk record declares, and why |
| `--builds <n>` | Builds the change is expected to take |
| `--clear-depends-on`, `--clear-repo`, `--clear-files` | Empties that list; not together with the flag that gives it |
| `--size <name>=<n>`, repeated | One size input; the others recorded stay |
| `--complexity <name>=true\|false`, repeated | One complexity factor; the others recorded stay |
| `--consequence <text>` | What breaks, and for whom |
| `--estimate-time <likely>,<high>`, `--estimate-tokens <likely>,<high>` | The estimated seconds and tokens; likely is not above high |
| `--clear-estimate` | Removes the estimate; not together with the estimate flags |
| `--actual-time <s>`, `--actual-tokens <n>` | The seconds and tokens the change took, recorded when its ticket closes |
| `--actual-file <path>`, repeated | The files the change changed, recorded when its ticket closes; replaces the recorded list ([FR-086](./FR-086-flow-measures.md)) |

A size input or complexity factor must be a name the change pack's risk record declares; the refusal lists the declared ones, and with no risk record none can be named. ix-board computes no estimate and gives none by default: a radius without one shows `no basis` in `plan radius show` (`estimate_note` in JSON) and `plan show`.

A list that is given replaces the recorded one. A set that leaves every part empty removes the radius, so the change is not recorded again. A `--size` or `--complexity` name given twice is refused. A ticket that is not a change of the plan, a malformed part, a repeated entry, a dependency that leads back to the ticket (itself, or a chain of recorded dependencies, named in the refusal), a level the change pack does not declare (or a change pack with no risk record) and a set that names nothing or nothing new are refused, and nothing is written. Every set appends one event to the history with the radius before in `from` (none for the first) and the radius after in `to`, as JSON text, so what was planned can be compared with what was done.

`plan radius show <ticket>` prints the radius and every radius the history recorded for it. `plan show` prints each change's radius. A change that is not finished and has none is printed as `not recorded; needs blast radius before coding`, and listed in `radius_not_recorded` of the JSON output with the same text.

A field that was never given is left out of the document, and a batch with no member in another repository has no `other_repositories`, so a plan no radius was recorded in is written exactly as before. An ix-board that does not know these fields refuses a document that has them, so every host is upgraded before the first radius is recorded.

### Batches across repositories

A batch takes changes of any repository. Whenever its members change (create, add, remove, split, merge, eject), its `repository` becomes that of its first member, and `other_repositories` lists the other repositories of the rest, in member order, each once. A landing group lands in one repository: a batch with members in another repository does not join one.

### Order

`plan next` ([FR-075](./FR-075-stored-plan.md)) then leaves out, listing each in `withheld` with the reason:

- An item whose changes have an open or unresolved FR-097 dependency. The declared evaluator determines release from the exact evidence. A required producing ticket missing from the plan is unresolved.
- An item the lane does not hold yet that changes a file, in a repository both change, that an item in progress changes, or that an item offered before it in the queue changes. An item is in progress when it is not final and has a lane, or is a batch in a landing group that is not final. Items that share a change are one piece of work and do not withhold each other.

Evaluate the file rule as a derived `same_files` edge with exact waiting and producing tasks, repository, intersecting file set, reason-kind revision and original plan evidence cut. Keep its release condition and comparison with the existing queue order. The file projection, dependency waits, forecast and assignment all read the common evaluation. Items that share no file can be offered side by side when their other prerequisites hold. The order is otherwise the one of FR-075; no state is added.

### Review sized to the level

When the merge-ready or gate pack names a risk record, the commands read every program document. The change's level is the highest-ranked one any plan records for the ticket: for `merge-ready` the `--ticket`, for the gate each ticket the pull request's title or branch names. The required methods are the pack's `required_reviews`, then the assurance profiles' operations, then the level's `review_methods`, then the flags. A method the review lacks is named by `method_not_reviewed`, and the output names the level, ticket and program in `risk_level`.

| Case | Required |
|------|----------|
| The ticket is in no plan, or its change has no risk recorded | `required_reviews` and the profiles only |
| A plan records a level | Those and the level's methods |
| A program document cannot be read or decoded, or a recorded level is not declared | `merge-ready` fails (exit 4 for an unreadable plan, 3 for an undeclared level); the gate refuses |

A pack without a risk record reads no program, as before.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-081-AC-1 | The pack reads its levels from `risk_file`, lowest first. A level that leaves out a `required_reviews` method, an empty list, a repeated or blank name or method, a repeated or blank size input or complexity factor, and an unknown field make the pack fail to load. Editing the record changes the methods `merge-ready` requires with no change of code. | Test |
| FR-081-AC-2 | `plan radius set` records the parts named, empties a list a clear flag names, and keeps the rest; each set appends one event with the radius before in `from` and after in `to`. A level the change pack does not declare, a pack with no risk record, a dependency that leads back to the ticket, a malformed part and a set that changes nothing are refused and nothing is written. A plan document without a radius or other repositories reads and writes back unchanged. | Test |
| FR-081-AC-3 | `plan show` prints a change's files, dependencies, risk with reason and expected builds; a change that is not finished and has none shows `not recorded; needs blast radius before coding` in text and JSON. `plan radius show` prints the radius and its earlier values. | Test |
| FR-081-AC-4 | `plan next` withholds an item whose dependency the plan holds and is not final, and offers two batches that share a file of a repository one at a time and two that share none together. | Test |
| FR-081-AC-5 | A batch takes changes of several repositories; as its members change its `repository` is that of its first member and `other_repositories` lists the others. A batch with members in another repository does not join a landing group. | Test |
| FR-081-AC-6 | `merge-ready` and the gate require the methods of the highest level a plan records for the change, on top of those every change needs, and name each one missing; a change in no plan or with no level needs only those; a program that cannot be read is an error for `merge-ready` and a refusal for the gate. | Test |
| FR-081-AC-7 | `plan radius set` records size inputs, complexity factors, consequence, estimate and actuals by the parts named, keeping the rest, and `--clear-estimate` removes the estimate. A size input or complexity factor the risk record does not declare is refused naming the declared ones, and none is taken without a risk record. A radius without an estimate shows `no basis`; a radius without these parts writes none of them. | Test |
| FR-081-AC-8 | `plan batch create … --risk <level> --reason <text>` records that level and reason as the risk level of each member that has none, one `radius set` event for each, and leaves a member that has a level as it was. A level the change pack does not declare, or a `--risk` without a `--reason`, is refused. | Test |
| FR-081-AC-9 | A named handoff gates its bound operation and its dependants. Forward moves through alternate lifecycle paths must satisfy the bound prerequisites or be refused. Declared cancellations and recovery moves remain available under the lifecycle. Legacy ticket and batch waits, independent holds, tracker evidence, guards and resource checks retain their authority. An explicit legacy replacement and its new uses take effect together. Batch edits preserve named uses, and an edit that creates a cycle is refused with its path. | Test |

## Dependencies

- [FR-075](./FR-075-stored-plan.md), the stored plan and `plan next`.
- [FR-067](./FR-067-review-merge-ready.md) and [FR-072](./FR-072-merge-gate.md), the required methods.
- [FR-071](./FR-071-flow-check.md), the rule pack.
