---
id: M69
title: "M69 Tool request and feature acceptance"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/ix-board/M69-FeatureDecision
  - type: consumes
    target: ix://agent-ix/ix-board/E274
  - type: consumes
    target: ix://agent-ix/ix-board/M69-CheckDutyArmed
  - type: consumes
    target: ix://agent-ix/dev-team/E271
  - type: consumes
    target: ix://agent-ix/dev-team/E272
  - type: consumes
    target: ix://agent-ix/ix-board/E278
  - type: consumes
    target: ix://agent-ix/ix-board/E276
  - type: consumes
    target: ix://agent-ix/ix-board/M69-CheckWaiverReadback
  - type: consumes
    target: ix://agent-ix/ix-board/M69-CheckDutySettled
  - type: consumes
    target: ix://agent-ix/ix-board/E012
  - type: consumes
    target: ix://agent-ix/ix-board/M69-CheckDueReadback
  - type: raises
    target: ix://agent-ix/ix-board/E277
  - type: raises
    target: ix://agent-ix/ix-board/E279
operating_contract:
  owner: ix://agent-ix/ix-board/M69
  subject: ix://agent-ix/ix-board/M69-FeatureRequestBinding
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Planned
  terminal_states: [Declined, Closed]
  actors:
    - id: board
      authority: ix://agent-ix/ix-board/M69
    - id: linear
      authority: ix://agent-ix/ix-board/E205
    - id: assessor
      authority: ix://agent-ix/dev-team/E271
    - id: checker
      authority: ix://agent-ix/ix-board/M69
    - id: waiver_owner
      authority: ix://agent-ix/ix-board/M68
    - id: planner
      authority: ix://agent-ix/ix-board/M04
    - id: duty_owner
      authority: ix://agent-ix/ix-board/M68
  transitions:
    - id: M69-T12
      operation: m69_t12
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T12-Read
      operation: m69_t12_read
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T13
      operation: m69_t13
      event: ix://agent-ix/ix-board/E205
      actor: linear
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T13-Read
      operation: m69_t13_read
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T14
      operation: m69_t14
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E277]
    - id: M69-T14-DutyReady
      operation: m69_t14_dutyready
      event: ix://agent-ix/ix-board/E274
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T14-DutyChecking
      operation: m69_t14_dutychecking
      event: ix://agent-ix/ix-board/E274
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T14-Clock-1
      operation: m69_t14_clock_1
      event: ix://agent-ix/ix-board/M69-CheckDutyArmed
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T14-Clock-2
      operation: m69_t14_clock_2
      event: ix://agent-ix/ix-board/M69-CheckDutyArmed
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T15
      operation: m69_t15
      event: ix://agent-ix/dev-team/E271
      actor: assessor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T16
      operation: m69_t16
      event: ix://agent-ix/dev-team/E272
      actor: assessor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T17
      operation: m69_t17
      event: ix://agent-ix/ix-board/E278
      actor: checker
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T18
      operation: m69_t18
      event: ix://agent-ix/ix-board/E278
      actor: checker
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T19
      operation: m69_t19
      event: ix://agent-ix/ix-board/E278
      actor: checker
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T20-Ready
      operation: m69_t20_ready
      event: ix://agent-ix/ix-board/E276
      actor: waiver_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T20-Checking
      operation: m69_t20_checking
      event: ix://agent-ix/ix-board/E276
      actor: waiver_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T20-Waived-Read-1
      operation: m69_t20_waived_read_1
      event: ix://agent-ix/ix-board/M69-CheckWaiverReadback
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T20-Waived-Read-2
      operation: m69_t20_waived_read_2
      event: ix://agent-ix/ix-board/M69-CheckWaiverReadback
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T21
      operation: m69_t21
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T22
      operation: m69_t22
      event: ix://agent-ix/ix-board/E012
      actor: planner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T22-Read
      operation: m69_t22_read
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T23
      operation: m69_t23
      event: ix://agent-ix/ix-board/M69-FeatureDecision
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E279]
    - id: M69-T24-DueReady
      operation: m69_t24_dueready
      event: ix://agent-ix/ix-board/M69-CheckDueReadback
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M69-T24-DueChecking
      operation: m69_t24_duechecking
      event: ix://agent-ix/ix-board/M69-CheckDueReadback
      actor: duty_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: DeliveredOriginal
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: DeliveredReadback
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M48
      on_unknown: wait-for-evidence
    - clause: CancelledOriginal
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: CancelledReadback
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: CheckReadiness
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: DutyBound
      evidence:
        - fact: ix://agent-ix/ix-board/E274
          authority: ix://agent-ix/ix-board/M68
      on_unknown: wait-for-evidence
    - clause: CheckOpened
      evidence:
        - fact: ix://agent-ix/dev-team/E271
          authority: ix://agent-ix/dev-team/E271
      on_unknown: wait-for-evidence
    - clause: CriterionEvidence
      evidence:
        - fact: ix://agent-ix/dev-team/E272
          authority: ix://agent-ix/dev-team/E272
      on_unknown: wait-for-evidence
    - clause: VerdictAllPassed
      evidence:
        - fact: ix://agent-ix/ix-board/E278
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: VerdictFailed
      evidence:
        - fact: ix://agent-ix/ix-board/E278
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: VerdictIncomplete
      evidence:
        - fact: ix://agent-ix/ix-board/E278
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: WaiverMatches
      evidence:
        - fact: ix://agent-ix/ix-board/E276
          authority: ix://agent-ix/ix-board/M68
      on_unknown: wait-for-evidence
    - clause: ConfirmAccepted
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: ReworkLinked
      evidence:
        - fact: ix://agent-ix/ix-board/E012
          authority: ix://agent-ix/ix-board/M04
      on_unknown: wait-for-evidence
    - clause: ConfirmRejected
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M69
      on_unknown: wait-for-evidence
    - clause: CheckDueReadback
      evidence:
        - fact: ix://agent-ix/ix-board/M69-CheckDueReadback
          authority: ix://agent-ix/ix-board/M68
      on_unknown: wait-for-evidence
    - clause: DutyArmed
      evidence:
        - fact: ix://agent-ix/ix-board/M69-CheckDutyArmed
          authority: ix://agent-ix/ix-board/M68
      on_unknown: wait-for-evidence
    - clause: WaiverReadback
      evidence:
        - fact: ix://agent-ix/ix-board/M69-CheckWaiverReadback
          authority: ix://agent-ix/ix-board/M68
      on_unknown: wait-for-evidence
    - clause: ReworkPlanned
      evidence:
        - fact: ix://agent-ix/ix-board/M69-FeatureDecision
          authority: ix://agent-ix/ix-board/M04
      on_unknown: wait-for-evidence
  clocks:
    - id: feature_check_due
      authority: ix://agent-ix/ix-board/M68
      starts_on: ix://agent-ix/ix-board/M69-CheckDutyArmed
      expires_as: ix://agent-ix/ix-board/M69-CheckDueReadback
      duration_rule: ix://agent-ix/ix-board/M69
      cancel_on: [ix://agent-ix/ix-board/M69-CheckDutySettled]
---
# [M69] Tool request and feature acceptance

Board owns the exact requester-facing feature verification after M01 intake and M04 plan linkage. One durable WorkRequest identity remains in force across delivery and rework. Assignment-based actors are resolved through their current declared role, task kind and case binding. A feature verdict concerns the delivered change and its stated criteria.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Planned
    Planned --> Implemented
    Planned --> Declined
    Implemented --> ReadyForCheck
    ReadyForCheck --> Checking
    Checking --> AcceptedByRequester
    Checking --> Returned
    ReadyForCheck --> Closed
    Checking --> Closed
    AcceptedByRequester --> Closed
    Returned --> Planned
    Returned --> Closed
    Declined --> [*]
    Closed --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| deliveredoriginal_established | Boolean | 1..1 | |
| deliveredreadback_established | Boolean | 1..1 | |
| cancelledoriginal_established | Boolean | 1..1 | |
| cancelledreadback_established | Boolean | 1..1 | |
| checkreadiness_established | Boolean | 1..1 | |
| dutybound_established | Boolean | 1..1 | |
| checkopened_established | Boolean | 1..1 | |
| criterionevidence_established | Boolean | 1..1 | |
| verdictallpassed_established | Boolean | 1..1 | |
| verdictfailed_established | Boolean | 1..1 | |
| verdictincomplete_established | Boolean | 1..1 | |
| waivermatches_established | Boolean | 1..1 | |
| confirmaccepted_established | Boolean | 1..1 | |
| reworklinked_established | Boolean | 1..1 | |
| confirmrejected_established | Boolean | 1..1 | |
| checkduereadback_established | Boolean | 1..1 | |
| dutyarmed_established | Boolean | 1..1 | |
| waiverreadback_established | Boolean | 1..1 | |
| reworkplanned_established | Boolean | 1..1 | |

## Invariants

A guard property is true only after the listed source authority and exact current scope establish its clause. The owning selector preserves false and unknown separately and records the missing authority for an unknown clause. Replayed events preserve the original identity and resulting revision. A stale revision, conflicting concurrent claim, unrelated event or unauthorized actor permits no new effect.

### DeliveredOriginal

The original Linear ticket and tracker revision match the current request's linked work. Exact current M48 Closed and frozen target evidence verify delivered scope; a tracker signal alone leaves the decision unknown.

```filament
self.deliveredoriginal_established = true
```

### DeliveredReadback

The check_delivery step independently reads the original exact Linear closure and newly qualified M48 Closed decision for this request, project and pinned delivery. This covers evidence lag or a verified early close accepted after delivery.

```filament
self.deliveredreadback_established = true
```

### CancelledOriginal

The linked current case has an authoritative cancelled-before-delivery disposition and the exact tracker closure reports cancellation. Current owning reads positively establish no verified delivery of the requested work.

```filament
self.cancelledoriginal_established = true
```

### CancelledReadback

The check_cancellation step independently reads the original cancellation and exact tracker scope for this linked request. Verify current cancelled-before-delivery and the separate non-delivery proof; incomplete or ambiguous delivery evidence cannot decline.

```filament
self.cancelledreadback_established = true
```

### CheckReadiness

The prepare_check step uses the exact M48 delivered revision, complete declared criteria set and assigned scope. The actor holds current delivery capability. Pin criteria against the delivered revision and authorize a scoped M68 duty request or the declared requester route.

```filament
self.checkreadiness_established = true
```

### DutyBound

The original exact M68 duty exists for this WorkRequest, delivered revision, checking scope and named role. Preserve its original obligation identity and authoritative due attribution.

```filament
self.dutybound_established = true
```

### CheckOpened

The current original assessment names this WorkRequest, current delivered revision, immutable criterion set and exact checker authority. The real requester or a current M68-assigned checker can act; an unrelated assessment cannot start checking.

```filament
self.checkopened_established = true
```

### CriterionEvidence

The original evidence submission belongs to this exact open assessment and delivered revision. Its actor, per-criterion association and evidence identities are attributable and authorized.

```filament
self.criterionevidence_established = true
```

### VerdictAllPassed

The original E278 reports accepted for the exact current request and assessment. Every criterion in the complete pinned set has a distinct qualified passing verdict, independently attributable to the requester or current scoped M68 checker.

```filament
self.verdictallpassed_established = true
```

### VerdictFailed

The original E278 reports rejected for the exact current request and assessment. Every criterion in the complete pinned set has an attributable verdict and at least one fails.

```filament
self.verdictfailed_established = true
```

### VerdictIncomplete

The original E278 reports incomplete for this current assessment scope and names at least one missing or unresolved criterion receipt. It supplies no final outcome.

```filament
self.verdictincomplete_established = true
```

### WaiverMatches

Original authorized E276 and an independent exact durable M68 Waived disposition agree for this feature verification duty, request and delivered revision. The source compares original reason, authority and current duty revision. Raw E276 or an M68 refusal while Submitted or Accepted cannot close the feature.

```filament
self.waivermatches_established = true
```

### ConfirmAccepted

The close_accepted step resolves the qualified accepted classification, original current verdict and supporting evidence for the same delivered revision. Any existing applicable M68 obligation has an independently verified disposition. Claim the original close key under the authorized feature owner.

```filament
self.confirmaccepted_established = true
```

### ReworkLinked

The original E012 planner decision names an actual verified rework ticket, correct project, owner and acceptance conditions. The same linked intake has reached current M01 Planned through its protected plan admission and current M04 membership resolves the exact original E026. Retain the unchanged WorkRequest identity and original prior verdict.

```filament
self.reworklinked_established = true
```

### ConfirmRejected

The close_rejected step resolves the original complete rejected assessment, its failing criteria, current owner authority and the explicit authorized reason to end verification. Persist a linked not-accepted result for this exact delivered revision.

```filament
self.confirmrejected_established = true
```

### CheckDueReadback

Independent M68 readback establishes expiry of the original configured timer for this exact still-pending feature check and its recorded scope. The receipt records the responsible proof and owner, while the original decision remains open.

```filament
self.checkduereadback_established = true
```

### DutyArmed

Independent M68 clock-owner readback verifies the actual original configured timer, duration policy, exact duty and delivered revision. Only this owning disposition can arm the matched clock.

```filament
self.dutyarmed_established = true
```

### WaiverReadback

An original exact E276 and subsequent durable corresponding M68 Waived disposition now match this still-current feature, request, delivery and duty revision. No equivalent feature close was already committed. This readback is available with or without a configured clock. It cannot retire a clock.

```filament
self.waiverreadback_established = true
```

### ReworkPlanned

The rework_plan_confirmed step independently reads the exact original E012 and the now verified current M01 Planned and M04 PlanItem membership for this same linked rework. The original WorkRequest remains the stable feature identity.

```filament
self.reworkplanned_established = true
```

## Operations

### m69_t12

M69-T12 applies E205 from Planned. Record the exact verified delivery and original tracker observation.

Pre: DeliveredOriginal

### m69_t12_read

M69-T12-Read applies M69-FeatureDecision from Planned. Read the original qualifying M48 and Linear records; store the same delivery without a second provider effect.

Pre: DeliveredReadback

### m69_t13

M69-T13 applies E205 from Planned. Record the verified cancellation-before-delivery disposition against the exact original request.

Pre: CancelledOriginal

### m69_t13_read

M69-T13-Read applies M69-FeatureDecision from Planned. Retain both attributable cancellation and positive absence of delivery at this exact scope.

Pre: CancelledReadback

### m69_t14

M69-T14 applies M69-FeatureDecision from Implemented. Commit readiness once with the delivered revision and exact criteria. Route applicable declared checker duty to M68 under its originating request.

Pre: CheckReadiness

### m69_t14_dutyready

M69-T14-DutyReady applies E274 from ReadyForCheck. Bind the original scoped M68 check duty. A separately verified configured timer may be projected by its owner.

Pre: DutyBound

### m69_t14_dutychecking

M69-T14-DutyChecking applies E274 from Checking. Account for the exact current scoped duty without reissuing readiness or resetting an original assessment.

Pre: DutyBound

### m69_t14_clock_1

M69-T14-Clock-1 applies M69-CheckDutyArmed from ReadyForCheck. Bind the exact configured clock once through its original M68 authority.

Pre: DutyArmed

### m69_t14_clock_2

M69-T14-Clock-2 applies M69-CheckDutyArmed from Checking. Bind the exact configured clock once through its original M68 authority.

Pre: DutyArmed

### m69_t15

M69-T15 applies E271 from ReadyForCheck. Record the exact current assessment and freeze its criterion scope.

Pre: CheckOpened

### m69_t16

M69-T16 applies E272 from Checking. Attach the original scoped evidence to its own criterion without recording a new result.

Pre: CriterionEvidence

### m69_t17

M69-T17 applies E278 from Checking. Project the original feature verdict and make the attributable evidence available to the owning M68 duty.

Pre: VerdictAllPassed

### m69_t18

M69-T18 applies E278 from Checking. Record precisely which original criterion findings failed.

Pre: VerdictFailed

### m69_t19

M69-T19 applies E278 from Checking. Record the exact remaining criterion gaps without resetting the original deadline.

Pre: VerdictIncomplete

### m69_t20_ready

M69-T20-Ready applies E276 from ReadyForCheck. Persist the original authorized waiver and its distinct closure reason once.

Pre: WaiverMatches

### m69_t20_checking

M69-T20-Checking applies E276 from Checking. Persist the original authorized waiver and preserve any partial assessment evidence.

Pre: WaiverMatches

### m69_t20_waived_read_1

M69-T20-Waived-Read-1 applies M69-CheckWaiverReadback from ReadyForCheck. Close once after exact independent M68 Waived readback and preserve original E276.

Pre: WaiverReadback

### m69_t20_waived_read_2

M69-T20-Waived-Read-2 applies M69-CheckWaiverReadback from Checking. Close once after exact independent M68 Waived readback and preserve original E276.

Pre: WaiverReadback

### m69_t21

M69-T21 applies M69-FeatureDecision from AcceptedByRequester. Record the original accepted closure decision with exact delivery and claimant evidence.

Pre: ConfirmAccepted

### m69_t22

M69-T22 applies E012 from Returned. Bind original M01/M04 rework evidence to the same request while retaining the previous delivery result.

Pre: ReworkLinked

### m69_t22_read

M69-T22-Read applies M69-FeatureDecision from Returned. Join late verified current plan membership to the original rework decision and preserve prior feature outcomes.

Pre: ReworkPlanned

### m69_t23

M69-T23 applies M69-FeatureDecision from Returned. Record the original not-accepted outcome, reason, and failing criteria.

Pre: ConfirmRejected

### m69_t24_dueready

M69-T24-DueReady applies M69-CheckDueReadback from ReadyForCheck. Keep the same original readiness and report the named check debt to its owning duty.

Pre: CheckDueReadback

### m69_t24_duechecking

M69-T24-DueChecking applies M69-CheckDueReadback from Checking. Retain exact assessment evidence and original deadline disposition.

Pre: CheckDueReadback

## States

| State | Description |
|---|---|
| Planned | The original M01 request has an exact owned project and linked PlanItem and ticket. |
| Implemented | M48 verified delivery of the exact linked work and target revision. |
| ReadyForCheck | Original delivered revision, immutable criteria and eligible checker route recorded. |
| Checking | Original attributable assessment is current and criterion observations are retained. |
| AcceptedByRequester | A qualified checker verdict proves every pinned acceptance criterion passed. |
| Returned | A complete independent verdict records at least one failing criterion. |
| Declined | The exact linked work was cancelled with verified no delivery for this request. |
| Closed | Original accepted, owner-waived or justified not-accepted disposition is durably recorded. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Planned | Implemented | m69_t12 | DeliveredOriginal | |
| Planned | Implemented | m69_t12_read | DeliveredReadback | |
| Planned | Declined | m69_t13 | CancelledOriginal | |
| Planned | Declined | m69_t13_read | CancelledReadback | |
| Implemented | ReadyForCheck | m69_t14 | CheckReadiness | |
| ReadyForCheck | ReadyForCheck | m69_t14_dutyready | DutyBound | |
| Checking | Checking | m69_t14_dutychecking | DutyBound | |
| ReadyForCheck | ReadyForCheck | m69_t14_clock_1 | DutyArmed | |
| Checking | Checking | m69_t14_clock_2 | DutyArmed | |
| ReadyForCheck | Checking | m69_t15 | CheckOpened | |
| Checking | Checking | m69_t16 | CriterionEvidence | |
| Checking | AcceptedByRequester | m69_t17 | VerdictAllPassed | |
| Checking | Returned | m69_t18 | VerdictFailed | |
| Checking | Checking | m69_t19 | VerdictIncomplete | |
| ReadyForCheck | Closed | m69_t20_ready | WaiverMatches | |
| Checking | Closed | m69_t20_checking | WaiverMatches | |
| ReadyForCheck | Closed | m69_t20_waived_read_1 | WaiverReadback | |
| Checking | Closed | m69_t20_waived_read_2 | WaiverReadback | |
| AcceptedByRequester | Closed | m69_t21 | ConfirmAccepted | |
| Returned | Planned | m69_t22 | ReworkLinked | |
| Returned | Planned | m69_t22_read | ReworkPlanned | |
| Returned | Closed | m69_t23 | ConfirmRejected | |
| ReadyForCheck | ReadyForCheck | m69_t24_dueready | CheckDueReadback | |
| Checking | Checking | m69_t24_duechecking | CheckDueReadback | |

## Operating Rules

### Authorities and inputs

| Actor binding | Qualification and source |
|---|---|
| board | Board feature controller for the exact WorkRequest and current delivered or rework revision. |
| linear | Original Linear adapter with independently attributable exact ticket and tracker revision. |
| assessor | Owning assessment source for the exact subject, authorized requester or assigned checker. |
| checker | Original authenticated requester or independently qualified M68 checker bound to the current assessment and delivery. |
| waiver_owner | Authorized waiver authority established by the original exact M68 duty and owning policy. |
| planner | Current declared planning authority through the original M01 intake and M04 scoped plan. |
| duty_owner | Original schedule controller for the related check duty, including its independently verified configured clock. |

### Shared intake and original authority

D-112 assigns shared intake through Planned to M01 and planning to the exact M04 plan record. Board creates this feature verification record once after an independently qualified current M01 Planned handoff and exact E026 source readback. E026 is a review candidate for this consumer and the original planning record remains sufficient through the qualified local creation boundary. T01–T11 intake rows and E010–E014 and E500 are owned by M01. E012 here joins the original verified rework decision to an existing Returned request with a real linked ticket only after exact current M01 Planned and M04 membership are independently verified; M69 neither creates a second intake identity nor issues a tracker mutation.

E205 is the original Linear fact and M48 owns the verified delivery decision. T12–T13 distinguish current verified delivery and explicitly verified cancellation before delivery. Revised M48 proof can qualify the original receipt through T12-Read. An early or unreadable tracker signal retains Planned. E277 readiness is the original M69 protected decision. M68 owns any scoped checker duty, E274 assignment, E275 obligation evidence acceptance and E276 waiver; the justifying actor compare uses the actual duty or authorized requester. Existing capability definitions can name other role and task kinds without changing the machine.

E271–E272 carry the original scoped assessment receipts. The E278 result cites a current original checked evidence snapshot. Each terminal verdict binds every named criterion to its true attributable result at the exact current delivered revision. Missing results stay incomplete. Only a protected M69 close or a durable exact M68 Waived outcome following the authorized E276 may commit original E279, and one committed decision has one event identity. Assessment and feature verdicts are distinct from the acknowledgement of a binding coordinator assignment.

### Unknown, replays and cancellation

Compare and commit the selected move against one current request revision and original source identity. A concurrent waiver, verdict or closure that loses this comparison reloads the original disposition before any new effect. T24 returns the recorded result on exact replay and records conflict for a reused identity with changed content. T25 refuses a stale request revision and exposes the current revision. T26 leaves terminal history intact. An unreadable source or actor qualification has a named evidence owner and cannot authorize a fallback terminal move. Interruption preserves the original assessment, criterion evidence, M68 duty and owned attempt. Recovery reads that immutable scope. Elapsed deadline evidence leaves the feature verdict and waiver authority unchanged.

### Clock policy

| Clock | Owner and phase | Expiry |
|---|---|---|
| Feature check due | The M68 schedule policy declares `feature_check_due` after binding the exact E274 duty; the original configured owner timer is established separately by M69-CheckDutyArmed. Use the original clock domain, duration, owner and revision, configured per duty; the design supplies no universal number. | The Scheduler owns the original E248 occurrence, which M68 independently qualifies for this duty. Read that exact scope through M69-CheckDueReadback. ReadyForCheck or Checking retain their state. Only the original qualified owner disposition read through M69-CheckDutySettled can retire a previously matched timer. |

A duration missing its declared policy still leaves the readiness or assessment decision available. A qualified newer duty has its own scope and cannot overwrite an earlier deadline or fabricate a timer. A report of infrastructure failure or delivery timeout does not establish the feature's verdict.

### T3 §9 implementation disposition

| Existing path | Decision |
|---|---|
| `feature-request` and `ix-board problem report` | Keep the origin-bound request methods through M01 and use its original planned handoff. |
| `ticket-triage` intake classifications | Keep them at the shared M01 intake boundary under D-112; remove duplicated M69 intake state choices. |
| `feature-check` accepted/rejected/incomplete and `feature-feedback` | Keep the real feature verdicts and qualified per-criterion original evidence; the owner verifies exact revision and scope. |
| Developer tooling run and RollingOut summary | Use M69 for feature verification after Planned. Install and rollout stay outside the current D-113/D-126 scope. |

### Verification

The normalized graph contains eight reachable states, six nonterminal states with exits, and 24 transition bindings. T12, T14, T15, T17 and T21 give the ordinary closure path. T13 reaches Declined, T18 reaches Returned with T22/T22-Read or T23 exits, and T20 records a durable M68 waiver. The [bounded feature acceptance model](m69-feature.fsl) checks 576 combinations of verified delivery, exact scope, two representative criterion results, checker authority and original closure evidence. It separately checks both waiver arrival orders from ReadyForCheck and Checking with and without an armed clock, including missing and foreign M68 commits and independent clock retirement. A foreign delivery, incomplete criterion set or expired check deadline cannot close a feature through an unqualified route. [Run manifest](m69-feature.run.json)
