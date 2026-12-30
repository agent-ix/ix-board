---
id: M09-LaneControl
title: Lane control
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E022
  - type: consumes
    target: ix://agent-ix/ix-board/E024
  - type: consumes
    target: ix://agent-ix/ix-board/E025
  - type: consumes
    target: ix://agent-ix/ix-runtime/E066
  - type: consumes
    target: ix://agent-ix/ix-board/E092
  - type: consumes
    target: ix://agent-ix/ix-runtime/E130
  - type: consumes
    target: ix://agent-ix/ix-board/M09-PauseRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M09-ResumeRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M09-PauseElapsed
  - type: consumes
    target: ix://agent-ix/ix-board/M09-DrainRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M09-DrainProofReceived
  - type: consumes
    target: ix://agent-ix/ix-board/M09-DrainElapsed
  - type: consumes
    target: ix://agent-ix/ix-board/M09-RetireRequested
  - type: raises
    target: ix://agent-ix/ix-board/E060
  - type: raises
    target: ix://agent-ix/ix-board/E061
  - type: raises
    target: ix://agent-ix/ix-board/E062
  - type: raises
    target: ix://agent-ix/ix-board/E063
  - type: raises
    target: ix://agent-ix/ix-board/E064
operating_contract:
  owner: ix://agent-ix/ix-board/BoardCapacityController
  subject: ix://agent-ix/ix-board/BoardLaneControlRecord
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Enabled
  terminal_states: [Retired]
  actors:
    - id: operator
      authority: ix://agent-ix/ix-board/BoardOperatorAuthority
    - id: clock
      authority: ix://agent-ix/ix-board/BoardLaneControlClock
    - id: capacity
      authority: ix://agent-ix/ix-board/BoardCapacityController
  transitions:
    - id: M09-T02
      operation: PauseEnabled
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-PauseRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E060]
    - id: M09-T03
      operation: ResumePaused
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-ResumeRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T04
      operation: ResumePendingDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-ResumeRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T03E
      operation: ExpirePause
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-PauseElapsed
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T04E
      operation: ExpirePauseToDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-PauseElapsed
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T05A
      operation: RequestOperatorDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E062]
    - id: M09-T05B
      operation: RequestCapacityDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainRequested
      actor: capacity
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E062]
    - id: M09-T06
      operation: PauseDraining
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-PauseRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E060]
    - id: M09-T07
      operation: CancelDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-ResumeRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T08
      operation: ParkAfterDrain
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainProofReceived
      actor: capacity
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E063]
    - id: M09-T09
      operation: AdvanceRetirement
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainProofReceived
      actor: capacity
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E063]
    - id: M09-T10
      operation: RecordDrainDeadline
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainElapsed
      actor: clock
      permitted_effects: []
      emitted_events: []
    - id: M09-T11
      operation: Retire
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-RetireRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E064]
    - id: M09-T13
      operation: CancelRetirement
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-ResumeRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E061]
    - id: M09-T14
      operation: QueueRetirementWhilePaused
      guard_mode: clause
      event: ix://agent-ix/ix-board/M09-DrainRequested
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E062]
  guards:
    - clause: OperatorPause
      evidence:
        - fact: ix://agent-ix/ix-board/M09-PauseRequested
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
    - clause: ResumeNoPendingDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-ResumeRequested
          authority: ix://agent-ix/ix-board/BoardLaneControlStore
      on_unknown: wait-for-evidence
    - clause: ResumeWithPendingDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-ResumeRequested
          authority: ix://agent-ix/ix-board/BoardLaneControlStore
      on_unknown: wait-for-evidence
    - clause: ExpireNoPendingDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-PauseElapsed
          authority: ix://agent-ix/ix-board/BoardLaneControlClock
      on_unknown: wait-for-evidence
    - clause: ExpirePendingDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-PauseElapsed
          authority: ix://agent-ix/ix-board/BoardLaneControlClock
      on_unknown: wait-for-evidence
    - clause: OperatorDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainRequested
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
    - clause: CapacityDrain
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainRequested
          authority: ix://agent-ix/ix-board/BoardCapacityController
      on_unknown: wait-for-evidence
    - clause: OperatorCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/M09-ResumeRequested
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
    - clause: DrainedForCapacity
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainProofReceived
          authority: ix://agent-ix/ix-board/BoardCapacityController
      on_unknown: wait-for-evidence
    - clause: DrainedForRetirement
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainProofReceived
          authority: ix://agent-ix/ix-board/BoardCapacityController
      on_unknown: wait-for-evidence
    - clause: DrainDeadlineMatches
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainElapsed
          authority: ix://agent-ix/ix-board/BoardLaneControlClock
      on_unknown: wait-for-evidence
    - clause: NoCustody
      evidence:
        - fact: ix://agent-ix/ix-board/M09-RetireRequested
          authority: ix://agent-ix/ix-board/BoardLaneControlStore
      on_unknown: wait-for-evidence
    - clause: OperatorRetireWhilePaused
      evidence:
        - fact: ix://agent-ix/ix-board/M09-DrainRequested
          authority: ix://agent-ix/ix-board/BoardProgramStore
      on_unknown: wait-for-evidence
  clocks:
    - id: pause_deadline
      authority: ix://agent-ix/ix-board/BoardLaneControlClock
      starts_on: ix://agent-ix/ix-board/E060
      expires_as: ix://agent-ix/ix-board/M09-PauseElapsed
      duration_rule: ix://agent-ix/ix-board/M09-ClockPause
      cancel_on: [ix://agent-ix/ix-board/E061]
    - id: drain_deadline
      authority: ix://agent-ix/ix-board/BoardLaneControlClock
      starts_on: ix://agent-ix/ix-board/E062
      expires_as: ix://agent-ix/ix-board/M09-DrainElapsed
      duration_rule: ix://agent-ix/ix-board/M09-ClockDrain
      cancel_on: [ix://agent-ix/ix-board/E063, ix://agent-ix/ix-board/E061]
---
# M09 · Lane control

Specification draft for SWM-1569. FR-020 supplies the common operating contract. FR-1546 supplies the numbered event fields and canonical owner URIs. The owning repository's typed event definition is required to resolve each URI. Event URIs establish no provider or event-publishing authority. The empty external effect lists grant no provider actuation. Operations describe Board records and verified readback.

Decisions D-020/D-033/D-034 and cross-check X-007 govern program pause, drained-lane re-enable and missing session evidence.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Enabled: E022 creation
    Enabled --> Paused: T02
    Paused --> Enabled: T03 or T03E
    Paused --> Draining: T04 or T04E
    Enabled --> Draining: T05A or T05B
    Draining --> Paused: T06 or T08
    Draining --> Enabled: T07
    Draining --> Retiring: T09
    Draining --> Draining: T10 deadline
    Retiring --> Retired: T11
    Retiring --> Enabled: T13
    Paused --> Paused: T14
    Retired --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| operatorPause | Boolean | 0..1 | |
| resumeNoPendingDrain | Boolean | 0..1 | |
| resumeWithPendingDrain | Boolean | 0..1 | |
| expireNoPendingDrain | Boolean | 0..1 | |
| expirePendingDrain | Boolean | 0..1 | |
| operatorDrain | Boolean | 0..1 | |
| capacityDrain | Boolean | 0..1 | |
| operatorCurrent | Boolean | 0..1 | |
| drainedForCapacity | Boolean | 0..1 | |
| drainedForRetirement | Boolean | 0..1 | |
| drainDeadlineMatches | Boolean | 0..1 | |
| noCustody | Boolean | 0..1 | |
| operatorRetireWhilePaused | Boolean | 0..1 | |

## Invariants

Each property is an attributed normalized guard for the exact evidence cut. True qualifies its clause. Proven false records refusal. An unavailable property remains unknown and prevents selection under FR-020, even if another potentially applicable guard is true.

### OperatorPause

```filament
self.operatorPause = true
```

### ResumeNoPendingDrain

```filament
self.resumeNoPendingDrain = true
```

### ResumeWithPendingDrain

```filament
self.resumeWithPendingDrain = true
```

### ExpireNoPendingDrain

```filament
self.expireNoPendingDrain = true
```

### ExpirePendingDrain

```filament
self.expirePendingDrain = true
```

### OperatorDrain

```filament
self.operatorDrain = true
```

### CapacityDrain

```filament
self.capacityDrain = true
```

### OperatorCurrent

```filament
self.operatorCurrent = true
```

### DrainedForCapacity

```filament
self.drainedForCapacity = true
```

### DrainedForRetirement

```filament
self.drainedForRetirement = true
```

### DrainDeadlineMatches

```filament
self.drainDeadlineMatches = true
```

### NoCustody

```filament
self.noCustody = true
```

### OperatorRetireWhilePaused

```filament
self.operatorRetireWhilePaused = true
```

## Operations

### PauseEnabled

Store the qualified expiry or manual-only marker and keep every assignment and reservation.

Pre: OperatorPause

### ResumePaused

Clear only the qualified current pause.

Pre: ResumeNoPendingDrain

### ResumePendingDrain

Clear the pause, preserving the original drain reason and deadline.

Pre: ResumeWithPendingDrain

### ExpirePause

Clear the exact expired pause after verifying no pending drain.

Pre: ExpireNoPendingDrain

### ExpirePauseToDrain

Clear only the exact expired pause. Continue the verified pending drain.

Pre: ExpirePendingDrain

### RequestOperatorDrain

Record the scoped drain reason and deadline before refusing new assignment.

Pre: OperatorDrain

### RequestCapacityDrain

Record the verified capacity-owned drain and refuse new placement.

Pre: CapacityDrain

### PauseDraining

Preserve the original drain as pending and retain all custody.

Pre: OperatorPause

### CancelDrain

Cancel only the exact original drain by explicit operator move.

Pre: OperatorCurrent

### ParkAfterDrain

Record qualified drain completion and manual-only empty park.

Pre: DrainedForCapacity

### AdvanceRetirement

Record verified drain completion without roster removal.

Pre: DrainedForRetirement

### RecordDrainDeadline

Record deadline evidence for M14 CompleteDrain, preserving the lane and every obligation.

Pre: DrainDeadlineMatches

### Retire

Record complete qualified custody absence, then remove from future rosters while retaining the terminal record.

Pre: NoCustody

### CancelRetirement

Cancel the exact retirement without discarding custody information.

Pre: OperatorCurrent

### QueueRetirementWhilePaused

Preserve pause and record a retirement drain pending.

Pre: OperatorRetireWhilePaused

## States

| State | Description |
|---|---|
| Enabled | Control permits M12 to evaluate assignment subject to current program and all independent guards. |
| Paused | Control rejects new assignment. Its current obligations and custody remain recorded. |
| Draining | Current work may drain. New assignment remains refused. |
| Retiring | Verified drain is recorded; disposal of remaining custody needs an explicit qualified operator move. |
| Retired | The durable terminal record attests qualified removal from future rosters. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Enabled | Paused | PauseEnabled | OperatorPause | |
| Paused | Enabled | ResumePaused | ResumeNoPendingDrain | |
| Paused | Draining | ResumePendingDrain | ResumeWithPendingDrain | |
| Paused | Enabled | ExpirePause | ExpireNoPendingDrain | |
| Paused | Draining | ExpirePauseToDrain | ExpirePendingDrain | |
| Enabled | Draining | RequestOperatorDrain | OperatorDrain | |
| Enabled | Draining | RequestCapacityDrain | CapacityDrain | |
| Draining | Paused | PauseDraining | OperatorPause | |
| Draining | Enabled | CancelDrain | OperatorCurrent | |
| Draining | Paused | ParkAfterDrain | DrainedForCapacity | |
| Draining | Retiring | AdvanceRetirement | DrainedForRetirement | |
| Draining | Draining | RecordDrainDeadline | DrainDeadlineMatches | |
| Retiring | Retired | Retire | NoCustody | |
| Retiring | Enabled | CancelRetirement | OperatorCurrent | |
| Paused | Paused | QueueRetirementWhilePaused | OperatorRetireWhilePaused | |

## Guard evidence

| Clause | Verified predicate |
|---|---|
| OperatorPause | Exact authorized operator, current control revision, scoped lane and valid explicit pause deadline or indefinite marker. |
| ResumeNoPendingDrain | Verified operator at current revision and affirmatively no current pending drain. An unknown marker cannot re-enable. |
| ResumeWithPendingDrain | Verified operator at current revision and validated current pending drain. |
| ExpireNoPendingDrain | Matching current timed pause lease and revision, qualified authoritative expiry and proved no pending drain. |
| ExpirePendingDrain | Matching current timed pause lease/revision, qualified authoritative expiry and a current pending drain. |
| OperatorDrain | Qualified operator, exact lane and revision, permitted capacity or retire reason and declared deadline. |
| CapacityDrain | Current capacity controller owns the scoped lane and basis, with current revision and capacity reason. |
| OperatorCurrent | Exact authorized operator at current control revision whose command names the original drain or retirement to cancel. |
| DrainedForCapacity | Exact original capacity reason and qualified complete drain proof: no active assignment or outstanding placement custody, no live tool, child, build or wait. |
| DrainedForRetirement | Same qualified complete drain proof with exact original retirement reason. |
| DrainDeadlineMatches | Exact original drain and clock, authoritative deadline reached and completion unverified. The due observation is recorded once per original deadline. |
| NoCustody | Verified operator and retiring revision plus refreshed drain proof and complete current absence of assigned/reserved work, live session custody, worktree and retained resource, queued mail, unresolved external effect and pending wait. |
| OperatorRetireWhilePaused | Qualified current operator and revision, exact paused lane, retirement reason and declared deadline. |

## Lifecycle authority

M09 owns control decisions and typed receipts. Relay stores the control record and M03 owns program roster authority. At T01, authenticated E022 validation is only a creation candidate. Read back the exact current Active governing program revision, its authorized E023 initial publication or exact published successor receipt, and the validated roster of that revision. The requested registered lane address must be an exact member of the roster. E022 on an unpublished Draft or successor, stale governing revision, unknown roster, lease or elapsed time supplies no Enabled authority. Compare and append revision one only when the qualified control record is absent. A qualified duplicate returns the original record. Program pause E024 overlays the retained lane state. M10 reports it and M12 cannot assign through it. Previously authorized work can continue unless individually paused. Session end, program retirement and observed intervention settlement do not retire a lane. M25/M16 own launch and registration. Missing registration creates no new control state.

Every command has exact scope, actor, control revision and original request ID. Unknown control or custody facts keep the lane and its obligations where they are. T12 is a refusal diagnostic, not a state change; it can yield qualified evidence for M14 ReconcileOwnership or CompleteCleanup. T15 is the program overlay, not a local mutation. M12 must use a current authorized control proof for an atomic claim. Absence of compilation, an elapsed deadline, no visible pane or an unavailable reading grants neither retirement nor replacement. Where an operation outcome is uncertain, reconcile original intent/readback under FR-020.

## Candidate event payloads

| Fact | Issuer and fields |
|---|---|
| E022, E023, E024, E025 | M03 supplies scope:ScopeRef, roster:RosterRef, mode:ExecutionMode and results:ValidationResult for validation. Read back E023 or the published successor receipt with the exact governing M03 record and roster; this adds no direct E023 subscription. E024 carries revision and action for program control; E025 carries final_revision and disposition for retirement. E022's direct M09 consumer remains a catalogue candidate. |
| E060 | Qualified operator pause record carries lane:LaneAddress, control_revision:Revision, pause:enum(timed,manual_only) and duration:Duration? exactly for timed. A manual-only pause remains in force until an independently authorized control revision changes it. Capacity completion parks under E063. |
| E061 | Qualified operator or exact clock facts, lane:LaneAddress, revision:Revision and authoritative_time:Instant. The old pause and pending drain identities retain their own boundaries. |
| E062 | lane:LaneAddress, reason:enum(capacity,retire), deadline:DeadlineRef and the original exact control revision in the common case binding. |
| E063, E064 | E063 lane and remaining_custody_evidence:EvidenceRef[] prove drain without becoming roster removal. E064 lane and final_disposition:Disposition fix the retained retirement receipt. |
| E066, E092, E130 | Native end, M14 obligation termination and session custody are scoped evidence. A session end or missing inventory is insufficient to infer retirement. |
| Command/clock proposals | Operator and controller commands bind lane, control_revision, actor, authority_reference and attempt. Pause carries deadline:DeadlineRef?; drain carries reason and deadline; resume identifies the pause or original drain/retirement. Drain proof carries custody_evidence:EvidenceRef[] and current coverage. Timer fact carries lane, control_revision, clock_instance:ClockRef, deadline:DeadlineRef and observed_at:Instant. Local request names remain proposals. |

For completion and retirement consume independent current proof from M12 (assignments/reservations), M10/M28 (owned activity and child), M24 (wait), M26 (native custody), M35 (worktree), M59 (resource settlement), M18 (mail) and M31 (effect status). M13 supplies the qualified capacity basis for its own drain. M14 alone records any resulting intervention and disposition. Ended execution and retained resource custody are distinct.

For any assignment-dependent custody or capacity assertion, use the current M12 record and verify the exact declared role and task kind definitions and their revisions, the matching case of that kind and case revision, and the existing ownership coordinates. Use the governing capacity rule for that declaration and lane. Missing definitions, policy or matching assignment evidence cannot prove a resource available, drained or absent. Operator control and capacity-controller commands retain their independently declared scoped authorities.

## Clocks and proposed decisions

| Clock or policy | Proposed disposition |
|---|---|
| Pause | Board M09 uses the authoritative Relay control-clock domain. The pause deadline rule arms only on a timed E060 with its verified duration and exact control revision. A manual-only pause starts no timer. An explicit operator resume or superseding control revision cancels the original instance. Timed expiry can clear only the matching pause and cannot cancel a drain or retirement. |
| Drain | Capture the existing FR-041 default ceiling of four hours from the qualified drain mark, configurable in the owning policy. Bind the timer to the original drain identity and its captured value. Cancel on verified drain completion or explicit drain cancellation. Expiry only supplies CompleteDrain evidence for M14; never release custody or conclude drained. |
| Capacity park | D-033 retains an indefinite Paused state after qualified capacity drain. Require current authorized E061 to re-enable it. M03 pause may still prevent M12 action after resume. |
| First observed lane | D-034 keeps registration, launch and activity with M16, M25 and M10. A lane without a session still uses the same control states. |

## Invariants and row qualification

Only a positively current Enabled control plus a positively unpaused program admits M12 evaluation. Paused, Draining, Retiring and Retired suppress new placements. None drops existing custody. An elapsed pause is not an authorized drain cancellation. A drain deadline never proves a free lane. Retired implies complete no-custody readback at the exact qualified move.

| Rows | Positive fixture and refusal counterpart |
|---|---|
| T01 | Authenticated E022 with exact current Active published program and matching registered roster lane creates once. Draft or unpublished-successor E022, foreign or stale governing revision, unknown roster, lease/time alone and duplicate creation never establish another Enabled record. |
| T02/T06 | Current operator pause retains exact assignments and pending drain. A timed E060 requires its duration. A manual-only E060 omits duration and arms no expiry. Wrong actor, expired intent and stale control revision refuse. |
| T03/T04/T03E/T04E | Resume or exact pause expiry with known no pending drain reaches Enabled. A known pending drain reaches Draining and retains its deadline. An unknown marker or stale timer never opens capacity. |
| T05A/T05B/T14 | Current operator or qualifying capacity authority can mark the scoped drain. A paused retirement records pending intent without free capacity. A capacity controller cannot select the retirement-only branch. |
| T07/T13 | Explicit operator cancellation retains history and respects revised control. Timer expiry cannot cancel. |
| T08/T09 | Qualified drained proof branches by exact reason. A queued or unassociated resource, unreadable ownership or missing provider fact does not establish completion. |
| T10 | Exact due observation escalates under M14 with all custody retained. Stale timeout never revives a finished drain. |
| T11/T12/T15 | Full no-custody proof permits retirement. Open or unknown resource/assignment/mail/effect keeps Retiring. A verified program pause suppresses placement without altering lane state. |

The FSL model checks 17,280 normalized transitions plus state witnesses and assignment gating. It abstracts authorization, input qualification and readback as verified facts; positive no-custody tests against all named providers remain outside the bounded model.

## Reachability and implementation

Authenticated E022 plus exact Active publication readback and the matching roster creates Enabled. T02 reaches Paused. T05A/B reaches Draining. T09 reaches Retiring on qualified drain and T11 reaches Retired after complete no-custody. Other nonterminal exits require current operator, matching pause expiry, or qualified drain proof. The adjacent finite FSL model checks creation qualification, transition coverage, stale timers, custody-protected retirement and positive witnesses.

Retain the Relay control adapters and history. Bind the Board capacity drain/remove commands to current scope, drained and no-custody gates. Keep Fleet's PAUSED display projection. Replace the use of selection-class and absent compile series as proof of no custody; retain only as diagnostic inputs to qualified source reads. M12 owns assignment; M49 records verified release. Preserve T3 §9 capacity measurement and storage boundaries.

## Did I fully develop this?

All retained control states have qualified transitions and custody cannot disappear through pause, timer or roster observation. FR-1546 declares E060's manual-only mode. Local command and clock codec approval and independent review are still open.
