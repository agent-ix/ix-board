---
id: M47-MergeClockProjection
title: "M47 exact clock projection"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
  - type: raises
    target: ix://agent-ix/ix-board/M47-AuthorizationClockArmed
  - type: raises
    target: ix://agent-ix/ix-board/M47-MergeDutyArmed
  - type: raises
    target: ix://agent-ix/ix-board/M47-ReconciliationArmed
  - type: raises
    target: ix://agent-ix/ix-board/M47-MergeClockSettled
operating_contract:
  owner: ix://agent-ix/ix-board/M47
  subject: ix://agent-ix/ix-board/M47-MergeClockProjection
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Pending
  terminal_states: [Projected]
  actors:
    - id: clock_projection_writer
      authority: ix://agent-ix/ix-board/M47
  transitions:
    - id: M47-MergeClockProjection-T01
      operation: project_t01
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-AuthorizationClockArmed]
    - id: M47-MergeClockProjection-T02
      operation: project_t02
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeDutyArmed]
    - id: M47-MergeClockProjection-T03
      operation: project_t03
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-MergeClockProjection-T04
      operation: project_t04
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-MergeClockProjection-T05
      operation: project_t05
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-MergeClockProjection-T06
      operation: project_t06
      event: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
      actor: clock_projection_writer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
  guards:
    - clause: ProjectT01
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: ProjectT02
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
    - clause: ProjectT03
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: ProjectT04
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: ProjectT05
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      on_unknown: wait-for-evidence
    - clause: ProjectT06
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeClockProjectionReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeClockPolicy
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
  clocks: []
---
# [M47-MergeClockProjection] M47 exact clock projection

This machine-local binding projects eligible clock records after the original M47 core commit. It owns a projection decision per original issuer, clock domain, exact instance and action. The original source commit is an immutable qualification of that key. It has no timers or provider-write authority. The source M47 state is neither re-entered nor reset.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| qualifies_t01 | Boolean | 1..1 | |
| qualifies_t02 | Boolean | 1..1 | |
| qualifies_t03 | Boolean | 1..1 | |
| qualifies_t04 | Boolean | 1..1 | |
| qualifies_t05 | Boolean | 1..1 | |
| qualifies_t06 | Boolean | 1..1 | |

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

### ProjectT05

```filament
self.qualifies_t05 = true
```

### ProjectT06

```filament
self.qualifies_t06 = true
```

## Operations

### project_t01

Pre: ProjectT01

Require the verified exact M47 owner readback for `clock_kind=authorization_expiry`, `action=arm`, `source_commit_kind=authorization_committed`: exact current original committed E198 authorization and configured authenticated issuer expiry, M31 intent still eligible and no existing arm. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-AuthorizationClockArmed with the original clock instance and cause.

### project_t02

Pre: ProjectT02

Require the verified exact M14 owner readback for `clock_kind=merge_duty`, `action=arm`, `source_commit_kind=authorization_committed`: current configured M14 duty readback for exact original authorization, immutable case/duty and original clock slot; a configured policy must exist. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-MergeDutyArmed with the original clock instance and cause.

### project_t03

Pre: ProjectT03

Require the verified exact M31 owner readback for `clock_kind=reconciliation`, `action=arm`, `source_commit_kind=original_custody_unknown`: original active unsettled M31 custody committed with exact optional configured uncertainty clock and matching M14 reconciliation duty; settled custody cannot arm. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-ReconciliationArmed with the original clock instance and cause.

### project_t04

Pre: ProjectT04

Require the verified exact M47 owner readback for `clock_kind=authorization_expiry`, `action=settle`, `source_commit_kind=authorization_interval_closed`: exact original authorization arm and verified M31 durable dispatch, unused close-and-fence or final qualified original provider result; absence of an arm or earlier exact settlement yields no new event. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-MergeClockSettled with the original clock instance and cause.

### project_t05

Pre: ProjectT05

Require the verified exact M14 owner readback for `clock_kind=merge_duty`, `action=settle`, `source_commit_kind=merge_duty_closed`: exact original armed M14 duty and current independently committed M14 disposition; original authorized provider observations alone are insufficient. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-MergeClockSettled with the original clock instance and cause.

### project_t06

Pre: ProjectT06

Require the verified exact M31 owner readback for `clock_kind=reconciliation`, `action=settle`, `source_commit_kind=original_custody_settled`: exact original armed M31 reconciliation duty and finally committed merged or independently verified final no-effect custody for that attempt. Match the original commit, scope and clock key under the current owner version and compare the projection key before append. Commit one M47-MergeClockSettled with the original clock instance and cause.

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
| Pending | Projected | project_t05 | ProjectT05 |  |
| Pending | Projected | project_t06 | ProjectT06 |  |

## Operating Rules

A core commit is recorded before the clock projection reads it. Enumerate only independently verified applicable instances from each named owner. For an arm, the owner must verify the exact configured timer origin and the binding still eligible to arm. For settlement, the owner must verify the exact originally armed instance with the matching committed scope and disposition. Zero instances create no projection candidates or events. For multiple instances, compare and publish one independently per original issuer/domain/instance/action, retaining a causal link to the exact core commit and its owner evidence. An absent, unset, unreadable or stale policy observation cannot cancel, rearm, or reset an existing timer. A separately verified original configured arm remains eligible for exact settlement even if a later independent policy revision sets a different value. Missing readback is unknown, without projection. Compare against the current owner revision when writing the outbox so a late arm cannot revive an interval already settled independently.

A full discriminator is required before guard evaluation. Its source kind and scope select one branch. Other branches are false for that verified discriminator. A replay of the same projection key and original commit returns the original receipt without a further publication; the same key under another commit is a conflict. Compare that the specific arm or settlement is still absent before writing; no new occurrence for an already closed instance. A stale or foreign candidate, unknown applicability, wrong owner, missing original core commit, or duplicate does not move the source core state or change its clock. M14 supplies its own original arm/duty evidence and retains its timer authority. Clock-policy absence does not change the original M47 acceptance or custody outcome.

Authorization commit, the original unknown-custody commit and qualified original terminal outcomes advance the core M47 lifecycle independently of clock policy. In particular, T022/T154 and any other original-custody uncertainty row retain the same M31 attempt even if no reconciliation timer is configured. An exact terminal provider decision may have no active clock or one or more distinct clocks remaining. An E005 projection that already settled the authorization interval prevents a later terminal decision from issuing its cancellation again. E423 is still emitted by the appropriate protected, verified business lapse row. Neither raw elapsed time nor that E423 alone is a clock settlement. Existing provider pin, one-use intent and protected effect rules continue to govern independently.
