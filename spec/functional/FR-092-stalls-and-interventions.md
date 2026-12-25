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

`ix-board flow round` SHALL, on each wake of the program's coordinator, list the live stalls of the plan's work with cause, owner and next action, and carry one intervention at a time through proposal, application and outcome, each as an event of the log ([FR-088](./FR-088-factory-event-log.md)). A weekly review of repeated causes and rule proposals stays separate ([FR-087](./FR-087-flow-round.md)).

## Behavior

### Live stalls

A stall is an open item of the plan, started in the fold's state (not only in the tracker), whose last progress event is older than the declared timer of its state. The timer, its unit and the state come from the pack ([kb](https://github.com/agent-ix/kb), `Timers`); ix-board names none. Progress is any event of the item, its pull requests, its builds or its lane's turns. An active long build is progress while its build is running. A wait whose cause has since resolved is not a stall.

The cause is the first match of the causes of [FR-085](./FR-085-logjam-flags.md), read from the fold and the plan instead of the tracker's started tickets; each cause names its evidence, its owner and its fixed action. A cause no source gives is `not recorded`. This includes work the plan has started while the tracker still shows Backlog.

Stalls are separate from accumulated waits. The round shows both, and a historical wait never appears as a live stall.

### Interventions

An intervention is a record with `SM-CODE-FACTORY-INTERVENTION`: `Proposed`, `Applied`, `Measuring`, then `Helped`, `DidNotHelp` or `InsufficientEvidence`. Its record, `intervention/1`, holds: id, the stall or measure it addresses, the action, the owner, the measure and window of its baseline with the sample count, the expected change (direction and size), and the wake that applied it. At most one intervention is applied for a program at a time.

On the next wake the round reads the same measure over the new window. The outcome is `Helped` or `DidNotHelp` when the window holds at least `MIN_SAMPLES` finished items with the measure recorded and the figure is compared with the baseline, and `InsufficientEvidence` otherwise. An outcome is never judged again. An intervention without a baseline is refused. An intervention does not need a forecast.

### Rounds

The round record, `flow-round/2`, adds to [FR-087](./FR-087-flow-round.md) the live stalls, the intervention of the wake and the outcome of the earlier one. The wake that applies an intervention and the wake that judges it are two rounds; the check across the two is part of the coordinator's duty in the pack.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-092-AC-1 | An item in a started state with no progress event within the pack's timer is a stall with cause, evidence, owner and action; the timer is read from the pack. | Test |
| FR-092-AC-2 | A quiet item is a stall and an item with a running build is not; a wait whose cause resolved is not a stall. | Test |
| FR-092-AC-3 | A plan item started while the tracker shows Backlog is found; a historical wait is never listed as a live stall. | Test |
| FR-092-AC-4 | A cause that no source gives reads `not recorded`. | Test |
| FR-092-AC-5 | An intervention records action, owner, baseline with window and sample count, and expected change, and one is applied at a time. | Test |
| FR-092-AC-6 | An intervention without a baseline is refused with its code. | Test |
| FR-092-AC-7 | The next wake judges the intervention `Helped`, `DidNotHelp` or `InsufficientEvidence`, never twice, and `InsufficientEvidence` when the window has fewer than `MIN_SAMPLES` samples. | Test |
| FR-092-AC-8 | Two consecutive wakes in a test apply an intervention and judge it, and the second round shows its outcome. | Test |
| FR-092-AC-9 | `flow-round/2` reads back as the same value and refuses an unknown field. | Test |

## Dependencies

- [FR-088](./FR-088-factory-event-log.md), the log and the progress events.
- [FR-085](./FR-085-logjam-flags.md), the causes.
- [FR-087](./FR-087-flow-round.md), the round.
