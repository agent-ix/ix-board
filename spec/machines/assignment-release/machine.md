---
id: M49
title: "M49 Assignment release and lane availability"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/ix-board/M49-EvaluateRelease
  - type: consumes
    target: ix://agent-ix/ix-board/E077
  - type: consumes
    target: ix://agent-ix/ix-board/E078
  - type: consumes
    target: ix://agent-ix/ix-board/E076
  - type: consumes
    target: ix://agent-ix/ix-runtime/E157
  - type: consumes
    target: ix://agent-ix/ix-runtime/E130
  - type: consumes
    target: ix://agent-ix/ix-runtime/E149
  - type: consumes
    target: ix://agent-ix/ix-runtime/E150
  - type: consumes
    target: ix://agent-ix/dev-team/E207
  - type: consumes
    target: ix://agent-ix/ix-build/E183
  - type: consumes
    target: ix://agent-ix/ix-build/E251
  - type: consumes
    target: ix://agent-ix/ix-build/E181
  - type: consumes
    target: ix://agent-ix/ix-build/E182
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/ix-runtime/E127
  - type: consumes
    target: ix://agent-ix/ix-runtime/E126
  - type: consumes
    target: ix://agent-ix/ix-relay/E125
  - type: consumes
    target: ix://agent-ix/ix-board/E426
  - type: consumes
    target: ix://agent-ix/ix-board/M49-SettlementDeadline
  - type: raises
    target: ix://agent-ix/ix-board/E428
  - type: raises
    target: ix://agent-ix/dev-team/E206
  - type: raises
    target: ix://agent-ix/ix-board/E427
  - type: raises
    target: ix://agent-ix/ix-board/E208
operating_contract:
  owner: ix://agent-ix/ix-board/M49
  subject: ix://agent-ix/ix-board/M49-AssignmentReleaseEpoch
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Active
  terminal_states: [CapacityAvailable, CapacityHeld]
  actors:
    - id: board
      authority: ix://agent-ix/ix-board/M49
    - id: assignment
      authority: ix://agent-ix/ix-board/FR-1572
    - id: linear
      authority: ix://agent-ix/ix-board/E205
    - id: runtime
      authority: ix://agent-ix/ix-runtime/E149
    - id: effects
      authority: ix://agent-ix/ix-board/M31
    - id: resource
      authority: ix://agent-ix/dev-team/E207
    - id: clock
      authority: ix://agent-ix/ix-board/M49
  transitions:
    - id: M49-T02
      operation: m49_t02
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T02-Readback
      operation: m49_t02_readback
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T04
      operation: m49_t04
      event: ix://agent-ix/ix-board/E077
      actor: assignment
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T05
      operation: m49_t05
      event: ix://agent-ix/ix-board/E078
      actor: assignment
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T06
      operation: m49_t06
      event: ix://agent-ix/ix-board/E076
      actor: assignment
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T07
      operation: m49_t07
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T08-Evaluate
      operation: m49_t08_evaluate
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T08-Child
      operation: m49_t08_child
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T08-Inventory
      operation: m49_t08_inventory
      event: ix://agent-ix/ix-runtime/E130
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T09
      operation: m49_t09
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T10-Fence
      operation: m49_t10_fence
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T10-Close
      operation: m49_t10_close
      event: ix://agent-ix/ix-runtime/E150
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T10-Cleanup
      operation: m49_t10_cleanup
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/dev-team/E206]
    - id: M49-T11-Evaluate
      operation: m49_t11_evaluate
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T11-Cleanup
      operation: m49_t11_cleanup
      event: ix://agent-ix/dev-team/E207
      actor: resource
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T11-Artifact
      operation: m49_t11_artifact
      event: ix://agent-ix/ix-build/E183
      actor: resource
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T11-Resource
      operation: m49_t11_resource
      event: ix://agent-ix/ix-build/E251
      actor: resource
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T12
      operation: m49_t12
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T13-Request
      operation: m49_t13_request
      event: ix://agent-ix/ix-build/E181
      actor: resource
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T13-Publication
      operation: m49_t13_publication
      event: ix://agent-ix/ix-build/E182
      actor: resource
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T14-Evaluate
      operation: m49_t14_evaluate
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T14-Effect
      operation: m49_t14_effect
      event: ix://agent-ix/dev-team/E009
      actor: effects
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T14-Wait
      operation: m49_t14_wait
      event: ix://agent-ix/ix-runtime/E127
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T14-Resume
      operation: m49_t14_resume
      event: ix://agent-ix/ix-runtime/E126
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E428]
    - id: M49-T15-Evaluation
      operation: m49_t15_evaluation
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T15-Claim
      operation: m49_t15_claim
      event: ix://agent-ix/ix-relay/E125
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T16-Ticket
      operation: m49_t16_ticket
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: assignment
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E427]
    - id: M49-T16-Case
      operation: m49_t16_case
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: assignment
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T17
      operation: m49_t17
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E208]
    - id: M49-T18
      operation: m49_t18
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E208]
    - id: M49-T19
      operation: m49_t19
      event: ix://agent-ix/ix-board/M49-EvaluateRelease
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T20-1
      operation: m49_t20_1
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T20-2
      operation: m49_t20_2
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T20-3
      operation: m49_t20_3
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T20-4
      operation: m49_t20_4
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T20-5
      operation: m49_t20_5
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T25-Clock-1
      operation: m49_t25_clock_1
      event: ix://agent-ix/ix-board/M49-SettlementDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T25-Clock-2
      operation: m49_t25_clock_2
      event: ix://agent-ix/ix-board/M49-SettlementDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T25-Clock-3
      operation: m49_t25_clock_3
      event: ix://agent-ix/ix-board/M49-SettlementDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M49-T25-Clock-4
      operation: m49_t25_clock_4
      event: ix://agent-ix/ix-board/M49-SettlementDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: OutcomeClosed
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: CaseOutcome
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M49
      on_unknown: wait-for-evidence
    - clause: TransferFenced
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: WithdrawnExact
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferProposed
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: StartChildren
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M49
      on_unknown: wait-for-evidence
    - clause: ChildrenSettled
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-runtime/E157
      on_unknown: wait-for-evidence
    - clause: ChildOutstanding
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-runtime/E157
      on_unknown: wait-for-evidence
    - clause: RequestCleanup
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M49
      on_unknown: wait-for-evidence
    - clause: ResourcesSettled
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/dev-team/E207
      on_unknown: wait-for-evidence
    - clause: ResourceChanged
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/dev-team/E207
      on_unknown: wait-for-evidence
    - clause: EffectsSettled
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: EffectOutstanding
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: TicketRelease
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: GenericRelease
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AvailableMeasured
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M13
      on_unknown: wait-for-evidence
    - clause: HeldMeasured
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M13
      on_unknown: wait-for-evidence
    - clause: CapacityUnknown
      evidence:
        - fact: ix://agent-ix/ix-board/M49-EvaluateRelease
          authority: ix://agent-ix/ix-board/M13
      on_unknown: wait-for-evidence
    - clause: ReopenedBeforeRelease
      evidence:
        - fact: ix://agent-ix/ix-board/E426
          authority: ix://agent-ix/ix-board/E426
      on_unknown: wait-for-evidence
    - clause: GenerationEnded
      evidence:
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/E149
      on_unknown: wait-for-evidence
    - clause: GenerationClosed
      evidence:
        - fact: ix://agent-ix/ix-runtime/E150
          authority: ix://agent-ix/ix-runtime/E150
      on_unknown: wait-for-evidence
    - clause: DeadlineObserved
      evidence:
        - fact: ix://agent-ix/ix-board/M49-SettlementDeadline
          authority: ix://agent-ix/ix-board/M49
      on_unknown: wait-for-evidence
  clocks:
    - id: settlement_age
      authority: ix://agent-ix/ix-board/M49
      starts_on: ix://agent-ix/ix-board/E428
      expires_as: ix://agent-ix/ix-board/M49-SettlementDeadline
      duration_rule: ix://agent-ix/ix-board/M49
      cancel_on: [ix://agent-ix/ix-board/E427, ix://agent-ix/ix-board/E426, ix://agent-ix/ix-board/E208]
    - id: released_capacity_age
      authority: ix://agent-ix/ix-board/M49
      starts_on: ix://agent-ix/ix-board/M49-EvaluateRelease
      expires_as: ix://agent-ix/ix-board/M49-SettlementDeadline
      duration_rule: ix://agent-ix/ix-board/M49
      cancel_on: [ix://agent-ix/ix-board/E208]
---
# [M49] Assignment release and lane availability

Board owns settlement for one exact assignment member, its versioned role and task-kind binding, its case and original epoch, and one lane. The verified tracker-backed ticket route is a declared profile. Other declared cases use their owning case outcome and the same protected settlement. D-013 preserves separate settlement states, owners and E428 records. D-014 preserves surviving duties with their owners and holds lane capacity only when a duty needs that lane's session.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Active
    Active --> DeliveryComplete
    DeliveryComplete --> SettlingChildren
    SettlingChildren --> SettlingResources
    SettlingResources --> SettlingEffects
    SettlingEffects --> ReleaseAuthorized
    ReleaseAuthorized --> Released
    Released --> CapacityAvailable
    Released --> CapacityHeld
    DeliveryComplete --> Active
    SettlingChildren --> Active
    SettlingResources --> Active
    SettlingEffects --> Active
    ReleaseAuthorized --> Active
    CapacityAvailable --> [*]
    CapacityHeld --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| outcomeclosed_established | Boolean | 1..1 | |
| caseoutcome_established | Boolean | 1..1 | |
| transferfenced_established | Boolean | 1..1 | |
| withdrawnexact_established | Boolean | 1..1 | |
| transferproposed_established | Boolean | 1..1 | |
| startchildren_established | Boolean | 1..1 | |
| childrensettled_established | Boolean | 1..1 | |
| childoutstanding_established | Boolean | 1..1 | |
| requestcleanup_established | Boolean | 1..1 | |
| resourcessettled_established | Boolean | 1..1 | |
| resourcechanged_established | Boolean | 1..1 | |
| effectssettled_established | Boolean | 1..1 | |
| effectoutstanding_established | Boolean | 1..1 | |
| ticketrelease_established | Boolean | 1..1 | |
| genericrelease_established | Boolean | 1..1 | |
| availablemeasured_established | Boolean | 1..1 | |
| heldmeasured_established | Boolean | 1..1 | |
| capacityunknown_established | Boolean | 1..1 | |
| reopenedbeforerelease_established | Boolean | 1..1 | |
| generationended_established | Boolean | 1..1 | |
| generationclosed_established | Boolean | 1..1 | |
| deadlineobserved_established | Boolean | 1..1 | |

## Invariants

A guard property is true only after the listed source authority and exact current scope establish its clause. The owning selector preserves false and unknown separately and records the missing authority for an unknown clause. Replayed events preserve the original identity and resulting revision. A stale revision, conflicting concurrent claim, unrelated event or unauthorized actor permits no new effect.

### OutcomeClosed

An original exact tracker receipt and current protected M48 Closed establish declared delivery and the same ticket, case and assignment epoch. E205 alone leaves the assignment Active.

```filament
self.outcomeclosed_established = true
```

### CaseOutcome

The owner's current disposition for the exact declared case or the current M48 decision qualifies this outcome. For a tracker-backed case use the original E205 or current attributable readback and M48, including late qualified D-012 settlement.

```filament
self.caseoutcome_established = true
```

### TransferFenced

The exact transferred prior epoch and Runtime fence are verified independently. Settlement reaches only the old holder's original custody while the case continues under the successor.

```filament
self.transferfenced_established = true
```

### WithdrawnExact

The original withdrawal or cancellation and exact epoch were verified, and the applicable case outcome, remaining obligations and custody scope are recorded.

```filament
self.withdrawnexact_established = true
```

### TransferProposed

The current request identifies this original epoch. It has no committed transfer or completion.

```filament
self.transferproposed_established = true
```

### StartChildren

Verify the exact recorded outcome and open the children settlement for the same current scoped epoch. No missing child evidence is treated as no children.

```filament
self.startchildren_established = true
```

### ChildrenSettled

Runtime's complete current child inventory for this case and original epoch establishes each child Closed or individually Fenced with an accepted Runtime custody disposition. Parent termination alone is insufficient.

```filament
self.childrensettled_established = true
```

### ChildOutstanding

The current inventory identifies a live or unresolved exact child and its owner. Keep custody and the scoped obligation.

```filament
self.childoutstanding_established = true
```

### RequestCleanup

A protected, current Release controller decision binds exact case revision, live cleanup scope, one worktree and ordered resources and exclusions. Children settlement is already committed. No cleanup request exists for this scope and ordinal.

```filament
self.requestcleanup_established = true
```

### ResourcesSettled

Independent owning readbacks cover every worktree, build, artifact and resource for the exact case and epoch. Each is released or explicitly preserved under a qualified owner. The owning inventory is current and complete.

```filament
self.resourcessettled_established = true
```

### ResourceChanged

One exact attributable resource receipt or open obligation changed. It identifies the original resource, its owner, applicable case/epoch and current disposition without settling unrelated resources.

```filament
self.resourcechanged_established = true
```

### EffectsSettled

The current exact M31 effect inventory and M24 wait/wake custody inventories show no unresolved effect, live registration, or unaccounted wake claim under this case and epoch. A durable accepted transfer of custody is required for a scope that remains live elsewhere.

```filament
self.effectssettled_established = true
```

### EffectOutstanding

One current exact effect, wait or claim remains unresolved. Retain the original record, current custodian and named follow-up owner.

```filament
self.effectoutstanding_established = true
```

### TicketRelease

All original current settlement checks still hold, the exact epoch is live and eligible for one release commit, retained duty ownership and session requirements are recorded, and the case has its exact verified tracker ticket.

```filament
self.ticketrelease_established = true
```

### GenericRelease

All original current settlement checks still hold, the exact epoch is live and eligible for one release commit, and the complete declared profile is verified to have no applicable tracker projection. Retained duty ownership is recorded.

```filament
self.genericrelease_established = true
```

### AvailableMeasured

Fresh complete capacity accounting includes the original release and every other active case, capacity claim and applicable lane control. The lane is eligible and positive capacity remains, with no retained duty requiring the exact lane session.

```filament
self.availablemeasured_established = true
```

### HeldMeasured

Fresh complete capacity accounting for the same original release positively establishes a retained duty requiring the exact lane session, ineligible lane control or insufficient capacity. The accounting and reason are recorded.

```filament
self.heldmeasured_established = true
```

### CapacityUnknown

The exact original release is committed but independent current capacity evidence is missing, conflicting or incomplete. Retain Released and name the M13 evidence gap.

```filament
self.capacityunknown_established = true
```

### ReopenedBeforeRelease

Original tracker reopen applies to the same tracker-backed case before its release and is current at the compare-and-commit boundary. Abandon the incomplete evaluation while preserving any already committed resource dispositions.

```filament
self.reopenedbeforerelease_established = true
```

### GenerationEnded

Runtime independently fences the exact old generation for this case. Preserve custody and request applicable child readbacks. Losing the session alone settles neither child nor resource custody.

```filament
self.generationended_established = true
```

### GenerationClosed

Runtime independently closes the exact old generation. Preserve separately attributed original custody while required child, resource and effect records are read.

```filament
self.generationclosed_established = true
```

### DeadlineObserved

Verify the exact assignment, epoch, current step and clock revision. Elapsed time records the missing facts and their responsible owners, with no settlement authority.

```filament
self.deadlineobserved_established = true
```

## Operations

### m49_t02

M49-T02 applies E205 from Active. Record the qualified exact M48 outcome and create the first step receipt.

Pre: OutcomeClosed

### m49_t02_readback

M49-T02-Readback applies M49-EvaluateRelease from Active. Use original case authority evidence for the exact binding, including D-012 late qualification. Record the result once.

Pre: CaseOutcome

### m49_t04

M49-T04 applies E077 from Active. Start only the old epoch's settlement.

Pre: TransferFenced

### m49_t05

M49-T05 applies E078 from Active. Start settlement while preserving original case progress and any existing E049 observation.

Pre: WithdrawnExact

### m49_t06

M49-T06 applies E076 from Active. Record the pending scoped transfer without custody movement.

Pre: TransferProposed

### m49_t07

M49-T07 applies M49-EvaluateRelease from DeliveryComplete. Record the evaluation's current owner and open readback of exact child custody.

Pre: StartChildren

### m49_t08_evaluate

M49-T08-Evaluate applies M49-EvaluateRelease from SettlingChildren. Commit the child step and its independently attributable disposition snapshot.

Pre: ChildrenSettled

### m49_t08_child

M49-T08-Child applies E157 from SettlingChildren. Commit the child step and its independently attributable disposition snapshot.

Pre: ChildrenSettled

### m49_t08_inventory

M49-T08-Inventory applies E130 from SettlingChildren. Commit the child step and its independently attributable disposition snapshot.

Pre: ChildrenSettled

### m49_t09

M49-T09 applies M49-EvaluateRelease from SettlingChildren. Retain exact outstanding child custody and its owner.

Pre: ChildOutstanding

### m49_t10_fence

M49-T10-Fence applies E149 from SettlingChildren. Record the original fence, retaining children until their distinct inventory qualifies.

Pre: GenerationEnded

### m49_t10_close

M49-T10-Close applies E150 from SettlingChildren. Record the session closure and retain the independent child readback.

Pre: GenerationClosed

### m49_t10_cleanup

M49-T10-Cleanup applies M49-EvaluateRelease from SettlingResources. Record the first protected scoped worktree cleanup instruction only when applicable.

Pre: RequestCleanup

### m49_t11_evaluate

M49-T11-Evaluate applies M49-EvaluateRelease from SettlingResources. Commit the resources step with original independent owner receipts.

Pre: ResourcesSettled

### m49_t11_cleanup

M49-T11-Cleanup applies E207 from SettlingResources. Commit the resources step with original independent owner receipts.

Pre: ResourcesSettled

### m49_t11_artifact

M49-T11-Artifact applies E183 from SettlingResources. Commit the resources step with original independent owner receipts.

Pre: ResourcesSettled

### m49_t11_resource

M49-T11-Resource applies E251 from SettlingResources. Commit the resources step with original independent owner receipts.

Pre: ResourcesSettled

### m49_t12

M49-T12 applies M49-EvaluateRelease from SettlingResources. Record the original incomplete disposition or remaining named resource duty.

Pre: ResourceChanged

### m49_t13_request

M49-T13-Request applies E181 from SettlingResources. Refresh scoped inventory using the original artifact request identity.

Pre: ResourceChanged

### m49_t13_publication

M49-T13-Publication applies E182 from SettlingResources. Record the publication receipt and account for ongoing custody.

Pre: ResourceChanged

### m49_t14_evaluate

M49-T14-Evaluate applies M49-EvaluateRelease from SettlingEffects. Commit the protected effects-and-waits settlement step on exact current evidence.

Pre: EffectsSettled

### m49_t14_effect

M49-T14-Effect applies E009 from SettlingEffects. Commit the protected effects-and-waits settlement step on exact current evidence.

Pre: EffectsSettled

### m49_t14_wait

M49-T14-Wait applies E127 from SettlingEffects. Commit the protected effects-and-waits settlement step on exact current evidence.

Pre: EffectsSettled

### m49_t14_resume

M49-T14-Resume applies E126 from SettlingEffects. Commit the protected effects-and-waits settlement step on exact current evidence.

Pre: EffectsSettled

### m49_t15_evaluation

M49-T15-Evaluation applies M49-EvaluateRelease from SettlingEffects. Record the original effect or wait and its responsible custodian.

Pre: EffectOutstanding

### m49_t15_claim

M49-T15-Claim applies E125 from SettlingEffects. Verify the original Relay claim and Runtime wait custody before updating the outstanding duty.

Pre: EffectOutstanding

### m49_t16_ticket

M49-T16-Ticket applies M49-EvaluateRelease from ReleaseAuthorized. Compare and release one exact member epoch, preserve other epochs and original duties and project E427 once.

Pre: TicketRelease

### m49_t16_case

M49-T16-Case applies M49-EvaluateRelease from ReleaseAuthorized. Compare and release one exact member epoch and record the durable authoritative release without a ticket projection.

Pre: GenericRelease

### m49_t17

M49-T17 applies M49-EvaluateRelease from Released. Record exact released and remaining capacities for this epoch and project E208 once.

Pre: AvailableMeasured

### m49_t18

M49-T18 applies M49-EvaluateRelease from Released. Record the measured dimensions and the hold reason. Publish the scoped outcome once.

Pre: HeldMeasured

### m49_t19

M49-T19 applies M49-EvaluateRelease from Released. Request owning M13 evidence and preserve unknown availability.

Pre: CapacityUnknown

### m49_t20_1

M49-T20-1 applies E426 from DeliveryComplete. Recheck tracker-backed ownership. Retain partial custody disposition and abandon only the unsettled release.

Pre: ReopenedBeforeRelease

### m49_t20_2

M49-T20-2 applies E426 from SettlingChildren. Recheck tracker-backed ownership. Retain partial custody disposition and abandon only the unsettled release.

Pre: ReopenedBeforeRelease

### m49_t20_3

M49-T20-3 applies E426 from SettlingResources. Recheck tracker-backed ownership. Retain partial custody disposition and abandon only the unsettled release.

Pre: ReopenedBeforeRelease

### m49_t20_4

M49-T20-4 applies E426 from SettlingEffects. Recheck tracker-backed ownership. Retain partial custody disposition and abandon only the unsettled release.

Pre: ReopenedBeforeRelease

### m49_t20_5

M49-T20-5 applies E426 from ReleaseAuthorized. Recheck tracker-backed ownership. Retain partial custody disposition and abandon only the unsettled release.

Pre: ReopenedBeforeRelease

### m49_t25_clock_1

M49-T25-Clock-1 applies M49-SettlementDeadline from SettlingChildren. Record an owned intervention for this step, leaving every custody predicate unchanged.

Pre: DeadlineObserved

### m49_t25_clock_2

M49-T25-Clock-2 applies M49-SettlementDeadline from SettlingResources. Record an owned intervention for this step, leaving every custody predicate unchanged.

Pre: DeadlineObserved

### m49_t25_clock_3

M49-T25-Clock-3 applies M49-SettlementDeadline from SettlingEffects. Record an owned intervention for this step, leaving every custody predicate unchanged.

Pre: DeadlineObserved

### m49_t25_clock_4

M49-T25-Clock-4 applies M49-SettlementDeadline from Released. Record an owned intervention for this step, leaving every custody predicate unchanged.

Pre: DeadlineObserved

## States

| State | Description |
|---|---|
| Active | Exact member epoch is assigned. The release needs a current scoped outcome. |
| DeliveryComplete | A qualified outcome starts settlement for that one case or previous holder epoch. |
| SettlingChildren | Original child reservations are accounted by their owning Runtime authority. |
| SettlingResources | Worktree, build and artifact resources are accounted and any cleanup is scoped. |
| SettlingEffects | Original effects and live waits or wakes must be settled or covered by qualified ownership disposition. |
| ReleaseAuthorized | Every required custody layer is qualified. Current epoch and retained duties are checked at release commit. |
| Released | One original epoch is durably released. Lane availability still needs current evidence. |
| CapacityAvailable | A new measurement accounts for the settled epoch and proves free eligible capacity. |
| CapacityHeld | A new measurement accounts for the settled epoch and shows a current reason that remaining capacity stays held. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Active | DeliveryComplete | m49_t02 | OutcomeClosed | |
| Active | DeliveryComplete | m49_t02_readback | CaseOutcome | |
| Active | DeliveryComplete | m49_t04 | TransferFenced | |
| Active | DeliveryComplete | m49_t05 | WithdrawnExact | |
| Active | Active | m49_t06 | TransferProposed |  |
| DeliveryComplete | SettlingChildren | m49_t07 | StartChildren | |
| SettlingChildren | SettlingResources | m49_t08_evaluate | ChildrenSettled | |
| SettlingChildren | SettlingResources | m49_t08_child | ChildrenSettled | |
| SettlingChildren | SettlingResources | m49_t08_inventory | ChildrenSettled | |
| SettlingChildren | SettlingChildren | m49_t09 | ChildOutstanding |  |
| SettlingChildren | SettlingChildren | m49_t10_fence | GenerationEnded |  |
| SettlingChildren | SettlingChildren | m49_t10_close | GenerationClosed |  |
| SettlingResources | SettlingResources | m49_t10_cleanup | RequestCleanup | |
| SettlingResources | SettlingEffects | m49_t11_evaluate | ResourcesSettled | |
| SettlingResources | SettlingEffects | m49_t11_cleanup | ResourcesSettled | |
| SettlingResources | SettlingEffects | m49_t11_artifact | ResourcesSettled | |
| SettlingResources | SettlingEffects | m49_t11_resource | ResourcesSettled | |
| SettlingResources | SettlingResources | m49_t12 | ResourceChanged |  |
| SettlingResources | SettlingResources | m49_t13_request | ResourceChanged |  |
| SettlingResources | SettlingResources | m49_t13_publication | ResourceChanged |  |
| SettlingEffects | ReleaseAuthorized | m49_t14_evaluate | EffectsSettled | |
| SettlingEffects | ReleaseAuthorized | m49_t14_effect | EffectsSettled | |
| SettlingEffects | ReleaseAuthorized | m49_t14_wait | EffectsSettled | |
| SettlingEffects | ReleaseAuthorized | m49_t14_resume | EffectsSettled | |
| SettlingEffects | SettlingEffects | m49_t15_evaluation | EffectOutstanding |  |
| SettlingEffects | SettlingEffects | m49_t15_claim | EffectOutstanding |  |
| ReleaseAuthorized | Released | m49_t16_ticket | TicketRelease | |
| ReleaseAuthorized | Released | m49_t16_case | GenericRelease |  |
| Released | CapacityAvailable | m49_t17 | AvailableMeasured | |
| Released | CapacityHeld | m49_t18 | HeldMeasured | |
| Released | Released | m49_t19 | CapacityUnknown |  |
| DeliveryComplete | Active | m49_t20_1 | ReopenedBeforeRelease |  |
| SettlingChildren | Active | m49_t20_2 | ReopenedBeforeRelease |  |
| SettlingResources | Active | m49_t20_3 | ReopenedBeforeRelease |  |
| SettlingEffects | Active | m49_t20_4 | ReopenedBeforeRelease |  |
| ReleaseAuthorized | Active | m49_t20_5 | ReopenedBeforeRelease |  |
| SettlingChildren | SettlingChildren | m49_t25_clock_1 | DeadlineObserved |  |
| SettlingResources | SettlingResources | m49_t25_clock_2 | DeadlineObserved |  |
| SettlingEffects | SettlingEffects | m49_t25_clock_3 | DeadlineObserved |  |
| Released | Released | m49_t25_clock_4 | DeadlineObserved |  |

## Operating Rules

### Authorities and inputs

| Actor binding | Qualification and source |
|---|---|
| board | Board release controller qualified for the exact original epoch and current settlement revision. |
| assignment | M12 Board assignment authority, serializing current epoch and compare-and-release. |
| linear | Original Linear adapter for the exact tracker-backed case and revision. |
| runtime | Owning Runtime authority for exact old session generation, scoped children, waits and wakes. |
| effects | M31 reconciliation authority for each exact original effect. |
| resource | Owning provider for each named worktree, build, artifact or resource disposition. |
| clock | Board clock bound to the original step, scope and sealed deadline. |

### Authority, settlement and accounting

- T01 creates Active by reading the exact current adopted M12 Assignment named by E075 or its independently verified authoritative receipt, including the role definition, task-kind definition, case and all three revisions. Resolve applicable completion and release policy from those declarations. Tracker-backed cases use their exact bound ticket, while non-tracker cases use their declared case owner. No synthetic tracker identity is needed.
- The first qualified delivery or handoff moves only this member epoch to DeliveryComplete. Premature E205 lacks the separately qualified M48 decision and permits no move. If M48 later settles it, an internal exact readback can reevaluate the same original provider observation without a second E205. A transfer request and a verified transfer are distinct. Session death alone leaves settlement facts unknown.
- The separate step states make the next evidence owner explicit. An E428 records each successfully committed step with a stable identity, prior step, exact scope and evidence snapshot. Later evaluations read that receipt. Replayed or stale step outputs do not drive another effect. Positive step alternatives validate the complete current guard separately from the triggering source fact.
- E206 comes from the protected Board release authority after a verified child step and exact worktree cleanup decision. Persist original ordered resource and exclusion sets. E207 retains independent resource-owner dispositions. The protected resource step includes terminal or durably accepted disposition of the exact build attempts and artifact custody. Receipt from one owner cannot settle a neighbour's resource.
- For wake custody, join the original M24 registration and claim keys with Runtime and Relay evidence. The original M31 effect remains owned when unconfirmed. Another owner can accept an explicit durable transfer under the existing custody policy. Mere attribution, missing inventory or a seen cleanup request cannot settle outstanding live custody.
- At ReleaseAuthorized, M49 exposes the immutable custody and original-effect disposition before release. The declared case owner qualifies M12 T22 using that disposition and its original case settlement at the exact order and epoch. T16 serializes that member close and the M49 release record under the same protected compare-and-commit, so T22 does not wait for post-release evidence. M12 T32 can consume an original independent release readback only when every member epoch of the order is closed. Ticket and non-ticket outcomes are disjoint. A ticket profile projects E427 after the authoritative result and exact verified ticket binding. A non-ticket outcome uses the shared retained release record. Other epochs and surviving duties keep their identity and owner. A duty requiring the exact lane session continues to constrain that session and capacity after the case ownership closes.
- T17 and T18 are disjoint current capacity outcomes from M13 readback, M09 lane control, M12 live assignments and M11 retained duties. Capacity requires complete exact evidence. Other owners may retain duties without occupying this lane. If a ticket reopens after release, T21 records it as new case work without reactivating the released epoch. M13 owns later capacity recomputations.
- For T23–T26, compare the original event identity and current scoped reference before evaluation. Replayed events return the recorded result, stale epochs refuse, unknown evidence leaves a named duty, and an inapplicable event records no move. Runtime fencing and closure outside the child wait can update the same scoped evidence record through T22 without advancing progress.

### Clock policy

| Clock | Clock owner and start | Duration and expiry |
|---|---|---|
| Settlement age | Board M49 at each committed E428 step and its evidence revision | Versioned `settlement_step_due` supplied by release policy for the named owner and step. Expiry names the missing proof or owner and routes the duty to M14. The next step retires the previous scoped deadline. |
| Released capacity age | Board M49 on the exact committed assignment release record for either profile | Versioned `released_capacity_due` supplied by release policy. Expiry names the M13 evidence owner and does not publish capacity. |

Durations are declared policy inputs at the original start and in that authority's elapsed-time domain. The source supplies no universal numeric value. Missing configuration preserves a named policy gap with no inferred expiry. The original clock tuple includes the exact epoch, phase, revision and expiry event.

### T3 §9 implementation disposition

| Existing path | Decision |
|---|---|
| `lead case-close`, `case-adopt` and resume bindings | Keep as originating protected case operations and readbacks. |
| `defer-cleanup`, worktree and build cleanup methods | Keep as named resource obligations with independent owner evidence. |
| `fleet assign` replacing the complete lane scope to remove one case | Change to remove a single recorded epoch, preserving sibling claims and scopes. |
| Lead status `COMPLETE` and automatic `push_next_ticket` on idle | Remove as availability deciders. Replace with independent current capacity readback and E208. |
| M35 worktree and M59 resource disposition | Keep owning release and preservation authority, with scoped settlement readback here. |

### Verification and formal bound

Normalized Quire extraction gives nine reachable states, seven nonterminal states with exits, and 40 transition bindings. T02, T07, T08, T11, T14 and T16 reach Released. T17 and T18 reach the two independent capacity dispositions. T20 returns a reopened case to Active while the same epoch remains under settlement.

The [custody model](m49-custody.fsl) checks `LaneCannotReleaseHeldCustody` over 512 cases spanning two profiles, four custody predicates, two retained duty types, and two capacity predicates. It models one released epoch and one preserved neighbouring epoch on the same lane, a serialized scope commit, and previously qualified owning authority evidence. Removing the live-wait recheck or ignoring a same-session duty in capacity classification makes the model return false. [Run manifest](m49-custody.run.json)

T3 E128/E129 remain covered through the authoritative E130 inventory. E427 and E208 are original release outputs and E049 remains the existing Change-specific projection. D-013/D-014 resolve the owner decisions.
