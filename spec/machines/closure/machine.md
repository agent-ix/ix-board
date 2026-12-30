---
id: M48
title: "M48 Delivery and tracker closure"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/ix-board/M48-EvaluateDelivery
  - type: consumes
    target: ix://agent-ix/ix-board/E204
  - type: consumes
    target: ix://agent-ix/dev-team/E005
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/ix-board/E426
  - type: consumes
    target: ix://agent-ix/ix-board/M48-ClosureDeadline
  - type: raises
    target: ix://agent-ix/ix-board/M48-ClosureFinalized
  - type: raises
    target: ix://agent-ix/ix-board/E202
  - type: raises
    target: ix://agent-ix/ix-board/E425
  - type: raises
    target: ix://agent-ix/ix-board/E203
  - type: raises
    target: ix://agent-ix/dev-team/E004
  - type: raises
    target: ix://agent-ix/ix-board/M48-UnconfirmedRecorded
  - type: raises
    target: ix://agent-ix/ix-board/M48-UnconfirmedResolved
operating_contract:
  owner: ix://agent-ix/ix-board/M48
  subject: ix://agent-ix/ix-board/M48-TicketClosureAttempt
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: AwaitingDelivery
  terminal_states: [Closed, Reopened]
  actors:
    - id: board
      authority: ix://agent-ix/ix-board/M48
    - id: merge
      authority: ix://agent-ix/ix-board/M47
    - id: github
      authority: ix://agent-ix/ix-board/M47
    - id: case_owner
      authority: ix://agent-ix/ix-board/M06
    - id: requester
      authority: ix://agent-ix/ix-board/FR-1572
    - id: adapter
      authority: ix://agent-ix/ix-board/M31
    - id: linear
      authority: ix://agent-ix/ix-board/E205
    - id: reconciler
      authority: ix://agent-ix/ix-board/M31
    - id: runtime
      authority: ix://agent-ix/ix-runtime/E149
    - id: clock
      authority: ix://agent-ix/ix-board/M48
  transitions:
    - id: M48-T03
      operation: m48_t03
      event: ix://agent-ix/ix-board/E201
      actor: github
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T04
      operation: m48_t04
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: merge
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T05
      operation: m48_t05
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T06
      operation: m48_t06
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E202]
    - id: M48-T07
      operation: m48_t07
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E425]
    - id: M48-T08
      operation: m48_t08
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T09-Merge
      operation: m48_t09_merge
      event: ix://agent-ix/ix-board/E201
      actor: github
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T09-Evidence
      operation: m48_t09_evidence
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T10
      operation: m48_t10
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E202]
    - id: M48-T11
      operation: m48_t11
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T12
      operation: m48_t12
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E203, ix://agent-ix/dev-team/E004]
    - id: M48-T13
      operation: m48_t13
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T14
      operation: m48_t14
      event: ix://agent-ix/ix-board/E204
      actor: requester
      guard_mode: clause
      permitted_effects: [ix://agent-ix/ix-board/M48-LinearClose]
      emitted_events: []
    - id: M48-T14-Dispatch
      operation: m48_t14_dispatch
      event: ix://agent-ix/dev-team/E005
      actor: adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T15
      operation: m48_t15
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T16
      operation: m48_t16
      event: ix://agent-ix/dev-team/E008
      actor: adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedRecorded]
    - id: M48-T17
      operation: m48_t17
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T18-Linear
      operation: m48_t18_linear
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedResolved, ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T18-Reconcile
      operation: m48_t18_reconcile
      event: ix://agent-ix/dev-team/E009
      actor: reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedResolved, ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T19
      operation: m48_t19
      event: ix://agent-ix/dev-team/E009
      actor: reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedResolved]
    - id: M48-T20
      operation: m48_t20
      event: ix://agent-ix/dev-team/E009
      actor: reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T21
      operation: m48_t21
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E203, ix://agent-ix/dev-team/E004]
    - id: M48-T22
      operation: m48_t22
      event: ix://agent-ix/dev-team/E009
      actor: reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T23-1
      operation: m48_t23_1
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-2
      operation: m48_t23_2
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-3
      operation: m48_t23_3
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-4
      operation: m48_t23_4
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-5
      operation: m48_t23_5
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-LaterMerge
      operation: m48_t23_latermerge
      event: ix://agent-ix/ix-board/E201
      actor: github
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T23-ProveDelivery
      operation: m48_t23_provedelivery
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E202]
    - id: M48-T24
      operation: m48_t24
      event: ix://agent-ix/ix-board/E426
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T25
      operation: m48_t25
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: M48-T26
      operation: m48_t26
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T27-Interrupt
      operation: m48_t27_interrupt
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedRecorded]
    - id: M48-T27-Fence
      operation: m48_t27_fence
      event: ix://agent-ix/ix-board/M48-EvaluateDelivery
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M48-UnconfirmedRecorded]
    - id: M48-T28
      operation: m48_t28
      event: ix://agent-ix/ix-board/M48-ClosureDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T31-Clock-1
      operation: m48_t31_clock_1
      event: ix://agent-ix/ix-board/M48-ClosureDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T31-Clock-2
      operation: m48_t31_clock_2
      event: ix://agent-ix/ix-board/M48-ClosureDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T31-Clock-3
      operation: m48_t31_clock_3
      event: ix://agent-ix/ix-board/M48-ClosureDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M48-T31-Clock-4
      operation: m48_t31_clock_4
      event: ix://agent-ix/ix-board/M48-ClosureDeadline
      actor: clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: MergeMatch
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: CandidateSuperseded
      evidence:
        - fact: ix://agent-ix/ix-board/E424
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: CancelUnused
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: CompleteProof
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: MixedProof
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: SourceGap
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: NewEvidence
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: PrematureRequest
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: CanAuthorize
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: RemainingDuty
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: CloseRequestExact
      evidence:
        - fact: ix://agent-ix/ix-board/E204
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: DispatchExact
      evidence:
        - fact: ix://agent-ix/dev-team/E005
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: ClosedOriginal
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: UncertainOriginal
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/M31
      on_unknown: reconcile
    - clause: RefusedOriginal
      evidence:
        - fact: ix://agent-ix/dev-team/E007
          authority: ix://agent-ix/ix-board/M31
      on_unknown: reconcile
    - clause: ReconciledClosed
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
      on_unknown: reconcile
    - clause: ReconciledOpen
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
      on_unknown: reconcile
    - clause: ReconciledUnknown
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
      on_unknown: reconcile
    - clause: CanReauthorize
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: EarlyClose
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/E205
      on_unknown: reconcile
    - clause: EarlyReadback
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: reconcile
    - clause: ReopenExact
      evidence:
        - fact: ix://agent-ix/ix-board/E426
          authority: ix://agent-ix/ix-board/E426
      on_unknown: wait-for-evidence
    - clause: GenerationInterrupted
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-runtime/E162
      on_unknown: reconcile
    - clause: GenerationFenced
      evidence:
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/E149
      on_unknown: reconcile
    - clause: MustRebind
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: ExpiredUnused
      evidence:
        - fact: ix://agent-ix/ix-board/M48-ClosureDeadline
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: DeadlineObserved
      evidence:
        - fact: ix://agent-ix/ix-board/M48-ClosureDeadline
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: EarlyMerge
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: EarlyDelivery
      evidence:
        - fact: ix://agent-ix/ix-board/M48-EvaluateDelivery
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
  clocks:
    - id: partial_due
      authority: ix://agent-ix/ix-board/M48
      starts_on: ix://agent-ix/ix-board/E425
      expires_as: ix://agent-ix/ix-board/M48-ClosureDeadline
      duration_rule: ix://agent-ix/ix-board/M48
      cancel_on: [ix://agent-ix/ix-board/E202, ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: closure_due
      authority: ix://agent-ix/ix-board/M48
      starts_on: ix://agent-ix/ix-board/E202
      expires_as: ix://agent-ix/ix-board/M48-ClosureDeadline
      duration_rule: ix://agent-ix/ix-board/M48
      cancel_on: [ix://agent-ix/ix-board/E204, ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: intent_lifetime
      authority: ix://agent-ix/ix-board/M31
      starts_on: ix://agent-ix/dev-team/E004
      expires_as: ix://agent-ix/ix-board/M48-ClosureDeadline
      duration_rule: ix://agent-ix/ix-board/M31
      cancel_on: [ix://agent-ix/dev-team/E005, ix://agent-ix/ix-board/M48-ClosureFinalized]
    - id: uncertain_due
      authority: ix://agent-ix/ix-board/M31
      starts_on: ix://agent-ix/ix-board/M48-UnconfirmedRecorded
      expires_as: ix://agent-ix/ix-board/M48-ClosureDeadline
      duration_rule: ix://agent-ix/ix-board/M48
      cancel_on: [ix://agent-ix/ix-board/M48-UnconfirmedResolved]
---
# [M48] Delivery and tracker closure

Board owns one closure attempt for one exact Linear ticket and its declared Change case revision. Attempt identity is the verified ticket, the case identity and revision, and a Board closure ordinal. M48 is a tracker-backed task profile. Its executing role is any applicable versioned Assignment role with the declared close capability. D-011 fixes per-ticket delivery, and D-012 permits settling a verified early close after delivery has been proved.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> AwaitingDelivery
    AwaitingDelivery --> CheckingDelivery
    AwaitingDelivery --> Reopened
    CheckingDelivery --> Delivered
    CheckingDelivery --> PartlyDelivered
    PartlyDelivered --> CheckingDelivery
    PartlyDelivered --> Delivered
    Delivered --> CloseAuthorized
    CloseAuthorized --> CloseRequested
    CloseRequested --> Closed
    CloseRequested --> CloseUnconfirmed
    CloseRequested --> ReconciliationRequired
    CloseUnconfirmed --> Closed
    CloseUnconfirmed --> ReconciliationRequired
    ReconciliationRequired --> CloseAuthorized
    ReconciliationRequired --> Closed
    AwaitingDelivery --> ReconciliationRequired
    CheckingDelivery --> ReconciliationRequired
    PartlyDelivered --> ReconciliationRequired
    Delivered --> ReconciliationRequired
    CloseAuthorized --> ReconciliationRequired
    ReconciliationRequired --> Reopened
    CloseAuthorized --> Delivered
    Closed --> [*]
    Reopened --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| mergematch_established | Boolean | 1..1 | |
| candidatesuperseded_established | Boolean | 1..1 | |
| cancelunused_established | Boolean | 1..1 | |
| completeproof_established | Boolean | 1..1 | |
| mixedproof_established | Boolean | 1..1 | |
| sourcegap_established | Boolean | 1..1 | |
| newevidence_established | Boolean | 1..1 | |
| prematurerequest_established | Boolean | 1..1 | |
| canauthorize_established | Boolean | 1..1 | |
| remainingduty_established | Boolean | 1..1 | |
| closerequestexact_established | Boolean | 1..1 | |
| dispatchexact_established | Boolean | 1..1 | |
| closedoriginal_established | Boolean | 1..1 | |
| uncertainoriginal_established | Boolean | 1..1 | |
| refusedoriginal_established | Boolean | 1..1 | |
| reconciledclosed_established | Boolean | 1..1 | |
| reconciledopen_established | Boolean | 1..1 | |
| reconciledunknown_established | Boolean | 1..1 | |
| canreauthorize_established | Boolean | 1..1 | |
| earlyclose_established | Boolean | 1..1 | |
| earlyreadback_established | Boolean | 1..1 | |
| reopenexact_established | Boolean | 1..1 | |
| generationinterrupted_established | Boolean | 1..1 | |
| generationfenced_established | Boolean | 1..1 | |
| mustrebind_established | Boolean | 1..1 | |
| expiredunused_established | Boolean | 1..1 | |
| deadlineobserved_established | Boolean | 1..1 | |
| earlymerge_established | Boolean | 1..1 | |
| earlydelivery_established | Boolean | 1..1 | |

## Invariants

A guard property is true only after the listed source authority and exact current scope establish its clause. The owning selector preserves false and unknown separately and records the missing authority for an unknown clause. Replayed events preserve the original identity and resulting revision. A stale revision, conflicting concurrent claim, unrelated event or unauthorized actor permits no new effect.

### MergeMatch

Original GitHub candidate, merged head, target, merge commit and frozen ticket binding identify one declared part of this exact ticket and case. An outside merge may be evidence but must pass the same binding.

```filament
self.mergematch_established = true
```

### CandidateSuperseded

Read the original candidate supersession or final no-candidate decision for this ticket in its exact M47 scope. It records a hold only.

```filament
self.candidatesuperseded_established = true
```

### CancelUnused

The case-cancellation evaluation reads original E048: the authorized owner cancelled this case and no declared part was merged or otherwise delivered.

```filament
self.cancelunused_established = true
```

### CompleteProof

For every declared part, its applicable frozen PR-to-ticket mapping and original merge commit are verified on the expected current target, or its own authorized exception is verified. The positive decision references the complete expected set.

```filament
self.completeproof_established = true
```

### MixedProof

The current complete evaluation establishes a nonempty verified delivery subset and a nonempty known missing subset, with an owned obligation for each missing part.

```filament
self.mixedproof_established = true
```

### SourceGap

The exact evidence source recorded a current error, unavailable result or incomplete coverage for this part. Store the cause and owner without deciding delivery.

```filament
self.sourcegap_established = true
```

### NewEvidence

The owning source supplied an attributable changed proof or exception proposal for this exact part and case. Evaluate the complete expected set again.

```filament
self.newevidence_established = true
```

### PrematureRequest

A close request has been proposed while a required part is known unproved and has no applicable exception. This is a refusal of the proposed action.

```filament
self.prematurerequest_established = true
```

### CanAuthorize

Current verified delivery, verified receipt-backed claimant and tracker identity and current acceptance are present, and there is no unresolved finding or competing effect. M31 supplies the scoped exclusive reservation and permitted route.

```filament
self.canauthorize_established = true
```

### RemainingDuty

The owning decision positively identifies an applicable acceptance, finding, tracker, authority or delivery-related duty and its owner that still bars authorisation.

```filament
self.remainingduty_established = true
```

### CloseRequestExact

The request names the exact original unexpired reserved intent, current Assignment role and capability, case and ticket revisions and current generation. The unspent reservation and stable provider attempt lookup agree.

```filament
self.closerequestexact_established = true
```

### DispatchExact

Read the attributable E005 for the same original intent and attempt. Transition records provider dispatch once and does not issue another call.

```filament
self.dispatchexact_established = true
```

### ClosedOriginal

The original attributable provider close observation matches the exact ticket, current closed status, required dispatch or independently accepted reconciliation evidence, and a newer tracker revision when this machine dispatched. Delivery proof and applicable acceptance still cover the exact case.

```filament
self.closedoriginal_established = true
```

### UncertainOriginal

The original protected close may have reached Linear and its final outcome is unknown. Keep the case, reservation and original attempt lookup without granting another call.

```filament
self.uncertainoriginal_established = true
```

### RefusedOriginal

The refusal evaluation reads original provider E007. An attributable terminal provider refusal rules out late application for this exact attempt. Uncertain finality goes through original M31 reconciliation.

```filament
self.refusedoriginal_established = true
```

### ReconciledClosed

E009 resolves the original intent and carries an attributable Linear observation of the exact current closed ticket. The same current delivery, acceptance and applicable finding gates still hold.

```filament
self.reconciledclosed_established = true
```

### ReconciledOpen

The original attempt is authoritatively final without application and the exact ticket is still open. An open snapshot alone cannot discharge the earlier effect.

```filament
self.reconciledopen_established = true
```

### ReconciledUnknown

The reconciliation result still lacks reliable original outcome or exact tracker readback. The prior intent remains unresolved.

```filament
self.reconciledunknown_established = true
```

### CanReauthorize

CanAuthorize holds, a previous attempt is positively finally refused or unapplied, the recorded cause is cleared or the new route is permitted, and there is no retained early closed observation to reconcile.

```filament
self.canreauthorize_established = true
```

### EarlyClose

An attributable Linear closed observation for this exact ticket arrived before applicable authorised dispatch. Preserve it as a distinct premature closure and record divergence. This clause does not assert delivery.

```filament
self.earlyclose_established = true
```

### EarlyReadback

This is the separate accept-early-close evaluation. The retained original premature close is independently read back on the exact currently closed ticket. The already committed current E202 decision covers every part or authorized exception, acceptance and findings are current, and any M31 effect is reconciled.

```filament
self.earlyreadback_established = true
```

### ReopenExact

An exact current Linear reopen follows the retained premature close at a newer verified tracker revision. Record it without creating a close or releasing the lane.

```filament
self.reopenexact_established = true
```

### GenerationInterrupted

The interruption evaluation reads original Runtime E162 for this exact generation. It may follow dispatch and lacks positive proof that its result resolved.

```filament
self.generationinterrupted_established = true
```

### GenerationFenced

The distinct fence evaluation reads original Runtime E149 for this exact generation. Existing dispatch or result remains unresolved. Preserve the original attempt and reconcile.

```filament
self.generationfenced_established = true
```

### MustRebind

The generation changed before protected dispatch. M31 independently verifies final nonapplication and current successor authority before any rebind. The Board retains the existing case and discards no provider evidence.

```filament
self.mustrebind_established = true
```

### ExpiredUnused

The original M31 intent-lifetime clock elapsed and the protected reservation is fenced. Independent M31 proof establishes that the original attempt was finally never dispatched. An elapsed clock alone holds the intent and its original lookup.

```filament
self.expiredunused_established = true
```

### DeadlineObserved

The original diagnostic partial-delivery, closure-due or unconfirmed-age clock elapsed at the exact phase and clock revision. Intent lifetime expiry is handled by its distinct original instance and M31 finality qualification.

```filament
self.deadlineobserved_established = true
```

### EarlyMerge

A retained original premature close is current for this closure attempt. The newly observed exact GitHub candidate, merged head, target, merge commit and frozen ticket binding identify one declared part; retain the early observation and divergence.

```filament
self.earlymerge_established = true
```

### EarlyDelivery

This is the reconcile-delivery evaluation for the retained premature closure. CompleteProof holds for the same exact expected set. The delivery decision is newly established under its versioned proof, and no current equivalent E202 was already committed.

```filament
self.earlydelivery_established = true
```

## Operations

### m48_t03

M48-T03 applies E201 from AwaitingDelivery. Read target and binding evidence for the expected part.

Pre: MergeMatch

### m48_t04

M48-T04 applies M48-EvaluateDelivery from AwaitingDelivery. Keep the expected obligations pending another qualified candidate.

Pre: CandidateSuperseded

### m48_t05

M48-T05 applies M48-EvaluateDelivery from AwaitingDelivery. Read the original E048 under its owning authority and exact scope. Record cancellation before delivery. M06 owns the case outcome.

Pre: CancelUnused

### m48_t06

M48-T06 applies M48-EvaluateDelivery from CheckingDelivery. Commit the qualified delivery decision and publish E202 by its original recorded identity.

Pre: CompleteProof

### m48_t07

M48-T07 applies M48-EvaluateDelivery from CheckingDelivery. Commit the partial decision and owned missing obligations.

Pre: MixedProof

### m48_t08

M48-T08 applies M48-EvaluateDelivery from CheckingDelivery. Record the named evidence gap. Provider retry uses its original scope.

Pre: SourceGap

### m48_t09_merge

M48-T09-Merge applies E201 from PartlyDelivered. Read the newly merged part and re-evaluate the current set.

Pre: MergeMatch

### m48_t09_evidence

M48-T09-Evidence applies M48-EvaluateDelivery from PartlyDelivered. Recheck all declared parts, preserving previous originals.

Pre: NewEvidence

### m48_t10

M48-T10 applies M48-EvaluateDelivery from PartlyDelivered. Store applicable exceptions with their authority and publish one E202 decision.

Pre: CompleteProof

### m48_t11

M48-T11 applies M48-EvaluateDelivery from PartlyDelivered. Refuse the requested close intent and record the exact missing part.

Pre: PrematureRequest

### m48_t12

M48-T12 applies M48-EvaluateDelivery from Delivered. Commit a one-use authorization under M31 reservation and record its original identities.

Pre: CanAuthorize

### m48_t13

M48-T13 applies M48-EvaluateDelivery from Delivered. Persist a named duty without issuing an intent.

Pre: RemainingDuty

### m48_t14

M48-T14 applies E204 from CloseAuthorized. Record the authorized request and route the same reserved attempt to the owning provider adapter.

Pre: CloseRequestExact

### m48_t14_dispatch

M48-T14-Dispatch applies E005 from CloseRequested. Record original provider dispatch without requesting another close.

Pre: DispatchExact

### m48_t15

M48-T15 applies E205 from CloseRequested. Persist qualified original close evidence and expose the protected M48 closure decision.

Pre: ClosedOriginal

### m48_t16

M48-T16 applies E008 from CloseRequested. Keep an owned CompleteClosure or ReconcileProviderEffect duty and reconcile the original attempt.

Pre: UncertainOriginal

### m48_t17

M48-T17 applies M48-EvaluateDelivery from CloseRequested. Read the original E007 under its owning authority and exact scope. Record the provider refusal and owned CompleteClosure duty.

Pre: RefusedOriginal

### m48_t18_linear

M48-T18-Linear applies E205 from CloseUnconfirmed. Record qualified original close evidence without any second provider effect.

Pre: ClosedOriginal

### m48_t18_reconcile

M48-T18-Reconcile applies E009 from CloseUnconfirmed. Use the original authoritative provider receipt and decision.

Pre: ReconciledClosed

### m48_t19

M48-T19 applies E009 from CloseUnconfirmed. Record final nonapplication and the remaining closure duty.

Pre: ReconciledOpen

### m48_t20

M48-T20 applies E009 from CloseUnconfirmed. Preserve uncertainty and owner responsibility.

Pre: ReconciledUnknown

### m48_t21

M48-T21 applies M48-EvaluateDelivery from ReconciliationRequired. Issue a newly authorized ordinal only after final nonapplication and fresh acceptance.

Pre: CanReauthorize

### m48_t22

M48-T22 applies E009 from ReconciliationRequired. Verify the same original scoped closure without a new E205.

Pre: ReconciledClosed

### m48_t23_1

M48-T23-1 applies E205 from AwaitingDelivery. Record the original early close and divergence. Route reporting through its owning reconciliation rule without minting another provider fact.

Pre: EarlyClose

### m48_t23_2

M48-T23-2 applies E205 from CheckingDelivery. Record the original early close and divergence. Route reporting through its owning reconciliation rule without minting another provider fact.

Pre: EarlyClose

### m48_t23_3

M48-T23-3 applies E205 from PartlyDelivered. Record the original early close and divergence. Route reporting through its owning reconciliation rule without minting another provider fact.

Pre: EarlyClose

### m48_t23_4

M48-T23-4 applies E205 from Delivered. Record the original early close and divergence. Route reporting through its owning reconciliation rule without minting another provider fact.

Pre: EarlyClose

### m48_t23_5

M48-T23-5 applies E205 from CloseAuthorized. Record the original early close and divergence. Route reporting through its owning reconciliation rule without minting another provider fact.

Pre: EarlyClose

### m48_t23_latermerge

M48-T23-LaterMerge applies E201 from ReconciliationRequired. Read the newly merged part and keep the original closed receipt and divergence.

Pre: EarlyMerge

### m48_t23_provedelivery

M48-T23-ProveDelivery applies M48-EvaluateDelivery from ReconciliationRequired. Commit the current exact delivery decision and publish original E202 once while retaining the early closure and divergence.

Pre: EarlyDelivery

### m48_t24

M48-T24 applies E426 from ReconciliationRequired. End the premature attempt and preserve prior proof for a newly scoped one.

Pre: ReopenExact

### m48_t25

M48-T25 applies M48-EvaluateDelivery from ReconciliationRequired. Accept the existing authoritative closure, preserve divergence and expose the exact M48 decision to M49 without a manufactured reopen or E205.

Pre: EarlyReadback

### m48_t26

M48-T26 applies M48-EvaluateDelivery from CloseAuthorized. Requalify current authority after establishing final nonapplication of the original intent.

Pre: MustRebind

### m48_t27_interrupt

M48-T27-Interrupt applies M48-EvaluateDelivery from CloseRequested. Read the original E162 under its owning authority and exact scope. Submit original-attempt reconciliation to M31.

Pre: GenerationInterrupted

### m48_t27_fence

M48-T27-Fence applies M48-EvaluateDelivery from CloseRequested. Read the original E149 under its owning authority and exact scope. Submit original-attempt reconciliation without assuming finality.

Pre: GenerationFenced

### m48_t28

M48-T28 applies M48-ClosureDeadline from CloseAuthorized. Clear only the finally unused intent and require fresh authorization.

Pre: ExpiredUnused

### m48_t31_clock_1

M48-T31-Clock-1 applies M48-ClosureDeadline from PartlyDelivered. Raise the scoped clock observation to the owner as a duty. Delivery and provider facts are unchanged.

Pre: DeadlineObserved

### m48_t31_clock_2

M48-T31-Clock-2 applies M48-ClosureDeadline from Delivered. Raise the scoped clock observation to the owner as a duty. Delivery and provider facts are unchanged.

Pre: DeadlineObserved

### m48_t31_clock_3

M48-T31-Clock-3 applies M48-ClosureDeadline from CloseAuthorized. Raise the scoped clock observation to the owner as a duty. Delivery and provider facts are unchanged.

Pre: DeadlineObserved

### m48_t31_clock_4

M48-T31-Clock-4 applies M48-ClosureDeadline from CloseUnconfirmed. Raise the scoped clock observation to the owner as a duty. Delivery and provider facts are unchanged.

Pre: DeadlineObserved

## States

| State | Description |
|---|---|
| AwaitingDelivery | Original attempt records the exact ticket and frozen expected deliverable set. |
| CheckingDelivery | Readbacks are qualified per expected deliverable and target. |
| PartlyDelivered | Some parts proved and some known missing. Missing owners are recorded. |
| Delivered | Every declared part is evidenced or has a recorded applicable exception. |
| CloseAuthorized | One current reserved close route with exact authority and expiry. |
| CloseRequested | The original close has been requested. Provider dispatch and result are accounted separately. |
| CloseUnconfirmed | The original attempt may have applied. A further close is fenced pending original readback. |
| ReconciliationRequired | A refusal or early close is recorded with the original receipts and responsible owner. |
| Closed | Ticket-specific delivery and the attributable exact current closure have both been verified. |
| Reopened | This attempt ended with an attributable reopen or with a separate cancellation-before-delivery disposition. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| AwaitingDelivery | CheckingDelivery | m48_t03 | MergeMatch | |
| AwaitingDelivery | AwaitingDelivery | m48_t04 | CandidateSuperseded | |
| AwaitingDelivery | Reopened | m48_t05 | CancelUnused | |
| CheckingDelivery | Delivered | m48_t06 | CompleteProof | |
| CheckingDelivery | PartlyDelivered | m48_t07 | MixedProof | |
| CheckingDelivery | CheckingDelivery | m48_t08 | SourceGap | |
| PartlyDelivered | CheckingDelivery | m48_t09_merge | MergeMatch | |
| PartlyDelivered | CheckingDelivery | m48_t09_evidence | NewEvidence | |
| PartlyDelivered | Delivered | m48_t10 | CompleteProof | |
| PartlyDelivered | PartlyDelivered | m48_t11 | PrematureRequest | |
| Delivered | CloseAuthorized | m48_t12 | CanAuthorize | |
| Delivered | Delivered | m48_t13 | RemainingDuty | |
| CloseAuthorized | CloseRequested | m48_t14 | CloseRequestExact | |
| CloseRequested | CloseRequested | m48_t14_dispatch | DispatchExact | |
| CloseRequested | Closed | m48_t15 | ClosedOriginal | |
| CloseRequested | CloseUnconfirmed | m48_t16 | UncertainOriginal | |
| CloseRequested | ReconciliationRequired | m48_t17 | RefusedOriginal | |
| CloseUnconfirmed | Closed | m48_t18_linear | ClosedOriginal | |
| CloseUnconfirmed | Closed | m48_t18_reconcile | ReconciledClosed | |
| CloseUnconfirmed | ReconciliationRequired | m48_t19 | ReconciledOpen | |
| CloseUnconfirmed | CloseUnconfirmed | m48_t20 | ReconciledUnknown | |
| ReconciliationRequired | CloseAuthorized | m48_t21 | CanReauthorize | |
| ReconciliationRequired | Closed | m48_t22 | ReconciledClosed | |
| AwaitingDelivery | ReconciliationRequired | m48_t23_1 | EarlyClose | |
| CheckingDelivery | ReconciliationRequired | m48_t23_2 | EarlyClose | |
| PartlyDelivered | ReconciliationRequired | m48_t23_3 | EarlyClose | |
| Delivered | ReconciliationRequired | m48_t23_4 | EarlyClose | |
| CloseAuthorized | ReconciliationRequired | m48_t23_5 | EarlyClose | |
| ReconciliationRequired | ReconciliationRequired | m48_t23_latermerge | EarlyMerge | |
| ReconciliationRequired | ReconciliationRequired | m48_t23_provedelivery | EarlyDelivery | |
| ReconciliationRequired | Reopened | m48_t24 | ReopenExact | |
| ReconciliationRequired | Closed | m48_t25 | EarlyReadback | |
| CloseAuthorized | Delivered | m48_t26 | MustRebind | |
| CloseRequested | CloseUnconfirmed | m48_t27_interrupt | GenerationInterrupted | |
| CloseRequested | CloseUnconfirmed | m48_t27_fence | GenerationFenced | |
| CloseAuthorized | Delivered | m48_t28 | ExpiredUnused | |
| PartlyDelivered | PartlyDelivered | m48_t31_clock_1 | DeadlineObserved | |
| Delivered | Delivered | m48_t31_clock_2 | DeadlineObserved | |
| CloseAuthorized | CloseAuthorized | m48_t31_clock_3 | DeadlineObserved | |
| CloseUnconfirmed | CloseUnconfirmed | m48_t31_clock_4 | DeadlineObserved | |

## Operating Rules

### Authorities and inputs

| Actor binding | Qualification and source |
|---|---|
| board | Board closure controller with authority for the exact case and ticket. |
| merge | M47 Board merge authority for the existing candidate or provider observation. |
| github | Original authenticated GitHub observation for the expected repository candidate and target. |
| case_owner | Owning case authority for a current cancellation of this tracker-backed Change. |
| requester | Current Assignment principal with the declared close capability, exact scope, epoch and session generation. |
| adapter | Original provider adapter for the same protected tracker effect. |
| linear | Linear adapter for the exact ticket and provider revision. |
| reconciler | Reconciler authorised to resolve the original intent and provider attempt. |
| runtime | Original Runtime generation or interruption readback. |
| clock | Board clock for the original attempt and current sealed deadline. |

### Identity, selection and projection

- T01 creates AwaitingDelivery from the first exact M47 E198 readback plus the current M06 tracker-backed case and frozen expected part set. T02 admits an out-of-band E201 with that same verified binding when no closure attempt exists. Its initial creation and T03 processing occur once for the original evidence.
- M48 stores D-011's frozen candidate mapping as part of the E041 source readback. For each part it reads repository, candidate, exact reviewed head, intended target, provider merge commit, target branch ancestry at a named revision and the named ticket membership. Keep applicable exceptions separately with their exact approval and linked replacement or removed scope. Free-form commit text never supplies ticket membership.
- On one versioned expected set, the complete, mixed and unknown evaluation branches are disjoint. A known missing part can be identified independently of an unknown outside part, while partial classification requires the relevant declared set coverage. Inapplicable events, stale revisions and already-processed source identities in T29–T32 record no new effect. M31 serializes intent reservation and routes original-attempt recovery.
- E203 and E004 describe the original one-use authorization. E204 records the request through the existing declared close-capability profile, E005 records the provider dispatch, and E205 records Linear's original observation. `M48-LinearClose` is the one permitted invocation of the authorized Linear adapter for the exact ticket and original reserved attempt. E006 and E009 can supply correlated readbacks only when they resolve the original exact tracker receipt. Runtime interruption and clock expiry alone each leave finality unknown.
- M48 stores the owner-qualified Board closure decision separately from Linear's E205. M06 and M49 can join the original receipt and current protected Closed decision during independent readback. T23-LaterMerge records new exact delivery evidence while still ReconciliationRequired. T23-ProveDelivery publishes E202 once after that proof becomes complete, and a separately qualified T25 deliberately retains the early divergence and the same receipt. A later E426 after Closed belongs to a new case revision, leaving this attempt's historical state intact.

### Clock policy

| Clock | Clock owner and start | Duration and expiry |
|---|---|---|
| Partial delivery age | Board M48 at the committed E425 for this attempt | Versioned `partial_delivery_due` from the owning closure policy; value declared by that policy. Elapsed observation names the missing part and owner. |
| Closure due | Board M48 at qualified E202 while the request is outstanding | Versioned `closure_request_due` from the owning closure policy. Elapsed observation names CompleteClosure. |
| Close intent lifetime | M31 at the committed authorization, bound to its original ordinal | M31's versioned expiry value, read at reservation. The original scoped clock emits M48-ClosureDeadline. M31 final nonapplication proof is required before another attempt. |
| Unconfirmed close age | M31 and Board M48 at the committed M48-UnconfirmedRecorded from E008 or Runtime evidence | Versioned `closure_reconciliation_due` from the reconciliation policy. Elapsed observation names the unresolved intent. |

Each duration is an elapsed timer in its owning clock domain read at its original recorded start, with owner, subject revision, clock revision and expiry event sealed together. A missing numeric policy remains an explicit unresolved clock parameter. No missing value acts as zero. Replaced, canceled and duplicate deadlines are ignored. Only M48-UnconfirmedResolved for the original instance retires the uncertainty-age clock. An unresolved E009 and other diagnostic reads never reset it. M48-ClosureFinalized retires matched attempt-level due clocks.

### T3 §9 implementation disposition

| Existing path | Decision |
|---|---|
| `tracker.rs`, `linear.rs`, `linear_summary.rs` adapter and readback | Keep provider protocols and immutable receipts behind the scoped adapter. |
| `plan/controller.rs` close authorization, unconfirmed and reconciled phases | Change to explicit M48 states, one M31-owned intent and original-effect recovery. |
| `lead case-close` and protected tracker close adapter | Keep as bindings for any declared authorized role. Add exact ticket-specific proof and original attempt lookup as required context. |
| Direct tracker status mutation as a closure method | Remove as a decider. Actual out-of-band provider observation is preserved for D-012 reconciliation. |
| `ix-board reconcile` premature-close detection | Keep as evidence for T23 and move the qualified case decision to M48. |

### Verification and formal bound

Normalized Quire extraction gives 10 reachable states, eight nonterminal states with exits, and 40 transition bindings. T03, T06 and T12–T15 give the ordinary Closed path. T07 selects partial delivery, T16 the uncertain close, and T17 or T23 reconciliation. T23-LaterMerge and T23-ProveDelivery precede T25 for a confirmed early close. T05 and T24 reach Reopened for their distinct causes.

The [closure model](m48-closure.fsl) checks `CannotCloseBeforeDeclaredDelivery` over 288 early-close combinations of two declared parts, an exact ticket, a current readback and acceptance, plus eight cases of authority and original-attempt recovery. It assumes source qualifications are already proved, serializes one closure attempt, and uses two representative required parts. Removing the delivery predicate or accepting a foreign ticket binding makes the model return false. [Run manifest](m48-closure.run.json)

T3 E206 is a separate cleanup fact under M35/M49. E048, E007, E162 and E149 are original source readbacks in the local evaluator while their direct subscription proposals are unresolved. E228, E424 and E001 are also read as owning source records. E426 and E425 retain their catalogue allocations. The source table's provider fact re-emissions are represented by original receipt readback, and D-011/D-012 resolve the owner decisions.
