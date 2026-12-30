---
id: M46-FindingClockProjection
title: "M46 exact clock projection"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingUnansweredArmed
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingVerificationArmed
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingSettled
operating_contract:
  owner: ix://agent-ix/ix-board/M46
  subject: ix://agent-ix/ix-board/M46-FindingClockProjection
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Pending
  terminal_states: [Projected]
  actors:
    - id: clock_projection_writer
      authority: ix://agent-ix/ix-board/M46
  transitions:
    - id: M46-FindingClockProjection-T01
      operation: project_t01
      event: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingUnansweredArmed]
    - id: M46-FindingClockProjection-T02
      operation: project_t02
      event: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingVerificationArmed]
    - id: M46-FindingClockProjection-T03
      operation: project_t03
      event: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-FindingClockProjection-T04
      operation: project_t04
      event: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
  guards:
    - clause: ProjectT01
      evidence:
        - fact: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M46-FindingClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
    - clause: ProjectT02
      evidence:
        - fact: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M46-FindingClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
    - clause: ProjectT03
      evidence:
        - fact: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M46-FindingClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
    - clause: ProjectT04
      evidence:
        - fact: ix://agent-ix/ix-board/M46-FindingClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M46-FindingClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
  clocks: []
---
# [M46-FindingClockProjection] M46 exact clock projection

This machine-local binding projects eligible clock records after the original M46 core commit. It owns a projection decision per original issuer, clock domain, exact instance and action. The original source commit is an immutable qualification of that key. It has no timers or provider-write authority. The source M46 state is neither re-entered nor reset.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| qualifies_t01 | Boolean | 1..1 | |
| qualifies_t02 | Boolean | 1..1 | |
| qualifies_t03 | Boolean | 1..1 | |
| qualifies_t04 | Boolean | 1..1 | |

## Invariants

### ProjectT01

```filament
self.qualifies_t01 = true
```

### ProjectT02

```filament
self.qualifies_t02 = true
```

### ProjectT03

```filament
self.qualifies_t03 = true
```

### ProjectT04

```filament
self.qualifies_t04 = true
```

## Operations

### project_t01

Pre: ProjectT01

Require the verified exact M14 owner readback for `clock_kind=unanswered`, `action=arm`, `source_commit_kind=finding_opened`: exact current configured M14 unanswered instance, the original committed Open admission, and current independent same-instance arm readback. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M46-FindingUnansweredArmed with the original clock instance and cause.

### project_t02

Pre: ProjectT02

Require the verified exact M14 owner readback for `clock_kind=verification`, `action=arm`, `source_commit_kind=verification_committed`: exact current configured M14 verification instance and original committed current AwaitingVerification proposal; do not replace a previously active instance. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M46-FindingVerificationArmed with the original clock instance and cause.

### project_t03

Pre: ProjectT03

Require the verified exact M14 owner readback for `clock_kind=unanswered`, `action=settle`, `source_commit_kind=finding_terminal`: exact originally armed M14 unanswered instance and authoritative durable terminal disposition or qualified carry/discharge of the same finding and review. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M46-FindingSettled with the original clock instance and cause.

### project_t04

Pre: ProjectT04

Require the verified exact M14 owner readback for `clock_kind=verification`, `action=settle`, `source_commit_kind=finding_terminal`: exact originally armed M14 verification instance and authoritative durable terminal disposition or qualified carry/discharge of the same finding, review and applicable original proposal. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M46-FindingSettled with the original clock instance and cause.

## States

| State | Description |
|---|---|
| Pending | Exact candidate clock action identified, publication absent and original owner proof still required |
| Projected | Matching original qualified clock action and outbox occurrence committed once |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Pending | Projected | project_t01 | ProjectT01 |  |
| Pending | Projected | project_t02 | ProjectT02 |  |
| Pending | Projected | project_t03 | ProjectT03 |  |
| Pending | Projected | project_t04 | ProjectT04 |  |

## Operating Rules

A core commit is recorded before the clock projection reads it. Enumerate only independently verified applicable instances from each named owner. For an arm, the owner must verify the exact configured timer origin and the binding still eligible to arm. For settlement, the owner must verify the exact originally armed instance with the matching committed scope and disposition. Zero instances create no projection candidates or events. For multiple instances, compare and publish one independently per original issuer/domain/instance/action, retaining a causal link to the exact core commit and its owner evidence. An absent, unset, unreadable or stale policy observation cannot cancel, rearm, or reset an existing timer. A separately verified original configured arm remains eligible for exact settlement even if a later independent policy revision sets a different value. Missing readback is unknown, without projection. Compare against the current owner revision when writing the outbox so a late arm cannot revive an interval already settled independently.

A full discriminator is required before guard evaluation. Its source kind and scope select one branch. Other branches are false for that verified discriminator. A replay of the same projection key and original commit returns the original receipt without a further publication; the same key under another commit is a conflict. Compare that the specific arm or settlement is still absent before writing; no new occurrence for an already closed instance. A stale or foreign candidate, unknown applicability, wrong owner, missing original core commit, or duplicate does not move the source core state or change its clock. M14 supplies its own original arm/duty evidence and retains its timer authority. Clock-policy absence does not change the original M46 acceptance or custody outcome.

The only arming origins are the committed exact Open finding admission and committed exact verification request. A stage/acknowledgment, raw E192 or E194, another proposal, a repeated accept, or StillOpen cannot arm or reset the original timer. A matched verification request may produce zero applicable timers when policy is unset. Only exact committed terminal disposition, verified carry-forward, or authorized discharge may settle the applicable original timer. The same terminal commit may settle both the unanswered and verification instances; each publication is separately compared and joined to the original M14 duty.
