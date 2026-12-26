---
id: FR-092
title: Find live stalls and record each intervention with its baseline and outcome
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-012"
    type: satisfies
  - target: "ix://agent-ix/ix-board/FR-088"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-085"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-087"
    type: depends_on
provenance:
  source: SWM-1160
---
# FR-092: Find live stalls and record each intervention with its baseline and outcome

## Description

`ix-board flow round` SHALL, on each wake of the program's coordinator, list the live stalls of the plan's work with cause, owner and next action, and carry the intervention of [FR-087](./FR-087-flow-round.md) through its application and outcome, each as an event of the log ([FR-088](./FR-088-factory-event-log.md)). A weekly review of repeated causes and rule proposals stays separate ([FR-087](./FR-087-flow-round.md)).

## Behavior

### Live stalls

A stall is an open item of the plan, started in the fold's state (not only in the tracker), whose last progress event is older than the declared timer of its state. The timer, its unit and the state come from the pack ([kb](https://github.com/agent-ix/kb), `Timers`); ix-board names none. Progress is any event of the item, its pull requests, its builds or its lane's turns. An active long build is progress while its build is running. A wait whose cause has since resolved is not a stall.

The cause is the first match of the causes of [FR-085](./FR-085-logjam-flags.md), read from the fold and the plan instead of the tracker's started tickets; each cause names its evidence, its owner and its fixed action. A cause no source gives is `not recorded`. This includes work the plan has started while the tracker still shows Backlog.

Stalls are separate from accumulated waits. The round shows both, and a historical wait never appears as a live stall.

### Interventions

There is one intervention model, the one `flow round` has: [FR-087](./FR-087-flow-round.md) defines the record (`interventions[]` of the round, with `id`, `action`, `owner`, `target` and `expected_fall`), the flags (`--intervene`, `--owner`, `--measure`, `--level`, `--expect-fall`), the refusal of an incomplete one, and the judgement by a later round: `helped`, `did_not`, `not_yet_measurable` (printed as insufficient evidence, and judged again by the next round) and `no_baseline`; the first three append an `intervention_outcome` event, and `no_baseline` stays in the round and appends none. This requirement changes none of that. It adds the intervention's life in the log and in the knowledge base:

- `flow round --record` appends an `intervention_applied` event for the intervention it records, and one `intervention_outcome` event, carrying the `verdict`, each time a later round judges one. The lifecycle is `SM-CODE-FACTORY-INTERVENTION` of the knowledge base: `Applied`, then `Helped` or `DidNotHelp`; `not_yet_measurable` leaves it `Applied`.
- The round store is the record of the intervention and the log holds its events; the log copies no figure of the store.

Nothing of this adds a rule. A round makes at most one intervention, as FR-087 says; a program may have several that are not yet judged.

### Rounds

The round record, `flow-round/2`, is `flow-round/1` of [FR-087](./FR-087-flow-round.md) with one more field, `stalls[]`: the live stalls of the wake, each with `item`, `state`, `cause`, `evidence`, `owner`, `action` and `quiet_seconds`. Its other fields and the verdict words are unchanged. A stall and an accumulated wait are separate lists of the same round.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-092-AC-1 | An item in a started state with no progress event within the pack's timer is a stall with cause, evidence, owner and action; the timer is read from the pack. | Test |
| FR-092-AC-2 | A quiet item is a stall and an item with a running build is not; a wait whose cause resolved is not a stall. | Test |
| FR-092-AC-3 | A plan item started while the tracker shows Backlog is found; a historical wait is never listed as a live stall. | Test |
| FR-092-AC-4 | A cause that no source gives reads `not recorded`. | Test |
| FR-092-AC-5 | An intervention made by `flow round --record` appends one `intervention_applied` event; a later round that judges it appends one `intervention_outcome` event with the verdict, and the lifecycle moves `Applied` to `Helped` or `DidNotHelp`, or stays `Applied` for `not_yet_measurable`. | Test |
| FR-092-AC-6 | The intervention, its flags, its refusals and its verdicts are those of FR-087-AC-10; no second record or verdict word exists. | Test |
| FR-092-AC-7 | `flow-round/2` carries `stalls[]` and every field of `flow-round/1`, reads back as the same value and refuses an unknown field. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the log and the progress events.
- [FR-085](./FR-085-logjam-flags.md), the causes.
- [FR-087](./FR-087-flow-round.md), the round.
