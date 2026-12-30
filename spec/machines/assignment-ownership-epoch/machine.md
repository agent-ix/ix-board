---
id: M12-AssignmentOwnershipEpoch
title: "M12 Assignment and ownership epoch"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M12-CommitRequested
  - type: consumes
    target: ix://agent-ix/ix-board-events/E008
  - type: consumes
    target: ix://agent-ix/ix-board/M12-WithdrawalRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationElapsed
  - type: consumes
    target: ix://agent-ix/ix-board-events/E094
  - type: consumes
    target: ix://agent-ix/ix-board-events/E095
  - type: consumes
    target: ix://agent-ix/ix-board-events/E098
  - type: consumes
    target: ix://agent-ix/ix-board-events/E101
  - type: consumes
    target: ix://agent-ix/ix-board-events/E107
  - type: consumes
    target: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
  - type: consumes
    target: ix://agent-ix/ix-board-events/E105
  - type: consumes
    target: ix://agent-ix/ix-board/M12-AdoptionRequested
  - type: consumes
    target: ix://agent-ix/ix-board-events/E039
  - type: consumes
    target: ix://agent-ix/ix-board/M12-MemberActivationQualified
  - type: consumes
    target: ix://agent-ix/ix-board-events/E049
  - type: consumes
    target: ix://agent-ix/ix-board/M12-TransferSettlement
  - type: consumes
    target: ix://agent-ix/ix-board-events/E208
  - type: consumes
    target: ix://agent-ix/ix-board-events/E116
  - type: consumes
    target: ix://agent-ix/ix-board/M12-AppendRequested
  - type: consumes
    target: ix://agent-ix/ix-board-events/E076
  - type: consumes
    target: ix://agent-ix/ix-board/M12-TransferCancellationRequested
  - type: consumes
    target: ix://agent-ix/ix-board-events/E106
  - type: consumes
    target: ix://agent-ix/ix-board-events/E034
  - type: consumes
    target: ix://agent-ix/ix-board-events/E035
  - type: consumes
    target: ix://agent-ix/ix-board-events/E036
  - type: consumes
    target: ix://agent-ix/ix-board-events/E071
  - type: consumes
    target: ix://agent-ix/ix-board-events/E127
  - type: consumes
    target: ix://agent-ix/ix-board-events/E207
  - type: raises
    target: ix://agent-ix/ix-board-events/E072
  - type: raises
    target: ix://agent-ix/ix-board-events/E340
  - type: raises
    target: ix://agent-ix/ix-board-events/E073
  - type: raises
    target: ix://agent-ix/ix-board-events/E078
  - type: raises
    target: ix://agent-ix/ix-board-events/E342
  - type: raises
    target: ix://agent-ix/ix-board-events/E075
  - type: raises
    target: ix://agent-ix/ix-board-events/E077
  - type: raises
    target: ix://agent-ix/ix-board-events/E074
  - type: raises
    target: ix://agent-ix/ix-board-events/E341
  - type: raises
    target: ix://agent-ix/ix-board-events/E071
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1572
  subject: ix://agent-ix/ix-board/M12-AssignmentOwnershipEpoch
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "2e72f7cbee97e5135a7c0db2da60fccd33b204ea"
  initial_state: Proposed
  terminal_states: [Released, Superseded, Refused, Cancelled]
  actors:
    - id: board
      authority: ix://agent-ix/ix-board/FR-1572
    - id: relay
      authority: ix://agent-ix/ix-board/FR-1572
    - id: native
      authority: ix://agent-ix/ix-board/FR-1572
    - id: case_owner
      authority: ix://agent-ix/ix-board/FR-1572
    - id: release_owner
      authority: ix://agent-ix/ix-board/FR-1572
    - id: coordinator
      authority: ix://agent-ix/ix-board/FR-1572
  transitions:
    - id: M12-T02
      operation: m12_t02
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E072]
    - id: M12-T03
      operation: m12_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E340]
    - id: M12-T05
      operation: m12_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-CommitRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E073]
    - id: M12-T06
      operation: m12_t06
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E008
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T07
      operation: m12_t07
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T07E
      operation: m12_t07e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationElapsed
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T08
      operation: m12_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E094
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T09
      operation: m12_t09
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E095
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T10
      operation: m12_t10
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E098
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T11P
      operation: m12_t11p
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E101
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T11D
      operation: m12_t11d
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E101
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T12P
      operation: m12_t12p
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E107
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T12D
      operation: m12_t12d
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E107
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T13P
      operation: m12_t13p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E342]
    - id: M12-T13D
      operation: m12_t13d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E342]
    - id: M12-T14
      operation: m12_t14
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E105
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T15
      operation: m12_t15
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AdoptionRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E075]
    - id: M12-T17
      operation: m12_t17
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-MemberActivationQualified
      actor: case_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T21
      operation: m12_t21
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-MemberActivationQualified
      actor: case_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T22
      operation: m12_t22
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E049
      actor: case_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T25
      operation: m12_t25
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T30
      operation: m12_t30
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T32
      operation: m12_t32
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E208
      actor: release_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T34A
      operation: m12_t34a
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E116
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T34C
      operation: m12_t34c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E116
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T19C
      operation: m12_t19c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E074]
    - id: M12-T23C
      operation: m12_t23c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24C
      operation: m12_t24c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T27C
      operation: m12_t27c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E341]
    - id: M12-T28C
      operation: m12_t28c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29C
      operation: m12_t29c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T19P
      operation: m12_t19p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E074]
    - id: M12-T23P
      operation: m12_t23p
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24P
      operation: m12_t24p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T27P
      operation: m12_t27p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E341]
    - id: M12-T28P
      operation: m12_t28p
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29P
      operation: m12_t29p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T19D
      operation: m12_t19d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E074]
    - id: M12-T23D
      operation: m12_t23d
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24D
      operation: m12_t24d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T27D
      operation: m12_t27d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E341]
    - id: M12-T28D
      operation: m12_t28d
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29D
      operation: m12_t29d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T19A
      operation: m12_t19a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E074]
    - id: M12-T23A
      operation: m12_t23a
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24A
      operation: m12_t24a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T27A
      operation: m12_t27a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E341]
    - id: M12-T29A
      operation: m12_t29a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E078]
    - id: M12-T19V
      operation: m12_t19v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E074]
    - id: M12-T23V
      operation: m12_t23v
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24V
      operation: m12_t24v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E077, ix://agent-ix/ix-board-events/E073]
    - id: M12-T27V
      operation: m12_t27v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E341]
  guards:
    - clause: ReservationAdmitted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationDefinitivelyDenied
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationCommitAuthorized
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: OriginalUncertain
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: OriginalUnused
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactQueued
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactRefusal
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactDelivery
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactConsumption
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: VerifiedSuccessor
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactTerminalDispatch
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactAcceptance
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AdoptionCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: MemberActivationCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReturnedMemberClose
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferWhole
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: WithdrawalCustody
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReleaseCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: NewSessionVerified
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AppendAdmitted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferFenced
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialCommitted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreCommitted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: WholeSupersession
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialDispatchPending
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreDispatchPending
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialDelivered
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreDelivered
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialAdopted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreAdopted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialActive
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreActive
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
  clocks:
    - id: reservation_hold
      authority: ix://agent-ix/ix-board/FR-1572
      starts_on: ix://agent-ix/ix-board-events/E072
      expires_as: ix://agent-ix/ix-board/M12-ReservationElapsed
      duration_rule: ix://agent-ix/ix-board/FR-1572
      cancel_on: [ix://agent-ix/ix-board-events/E073, ix://agent-ix/ix-board-events/E078]
---
# [M12-AssignmentOwnershipEpoch] M12 Assignment and ownership epoch

[Owning specification](FR-1572-assignment-ownership-epoch.md) records guard evidence, operating effects, migrations, and diagnostic rows that select no state advance. The numbered event IDs are provisional reference bindings until the shared catalogue and exact production authorities are approved. Each local candidate input lists its own wire and authority dependencies without claiming a catalogue allocation.

Creation is the M07-authorized Board proposal that records E071. It does not enter a transition with a nonexistent source. The Board authority owns all state changes. Input actor labels resolve to the qualified role and source declared in FR-1572, even where the Board accepts external evidence. The grant authority publishes its own grant references to the assignment decision. For dynamic transfer restoration each prior-state alternative is distinguished by the preserved prior state and custody guard.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Proposed
    Proposed --> Reserved
    Proposed --> Refused
    Reserved --> Committed
    Reserved --> Cancelled
    Committed --> DispatchPending
    DispatchPending --> Delivered
    Delivered --> DispatchPending
    DispatchPending --> Committed
    Delivered --> Committed
    Delivered --> Adopted
    Adopted --> Active
    TransferPending --> Superseded
    Active --> Cancelled
    Active --> Released
    Committed --> TransferPending
    TransferPending --> Committed
    Committed --> Superseded
    Committed --> Cancelled
    DispatchPending --> TransferPending
    TransferPending --> DispatchPending
    DispatchPending --> Superseded
    DispatchPending --> Cancelled
    Delivered --> TransferPending
    TransferPending --> Delivered
    Delivered --> Superseded
    Delivered --> Cancelled
    Adopted --> TransferPending
    TransferPending --> Adopted
    Adopted --> Cancelled
    Active --> TransferPending
    TransferPending --> Active
    Released --> [*]
    Superseded --> [*]
    Refused --> [*]
    Cancelled --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| reservationadmitted_established | Boolean | 1..1 | |
| reservationdefinitivelydenied_established | Boolean | 1..1 | |
| reservationcommitauthorized_established | Boolean | 1..1 | |
| reservationcommitproved_established | Boolean | 1..1 | |
| originaluncertain_established | Boolean | 1..1 | |
| originalunused_established | Boolean | 1..1 | |
| exactqueued_established | Boolean | 1..1 | |
| exactrefusal_established | Boolean | 1..1 | |
| exactdelivery_established | Boolean | 1..1 | |
| exactconsumption_established | Boolean | 1..1 | |
| verifiedsuccessor_established | Boolean | 1..1 | |
| exactterminaldispatch_established | Boolean | 1..1 | |
| exactacceptance_established | Boolean | 1..1 | |
| adoptioncurrent_established | Boolean | 1..1 | |
| memberactivationcurrent_established | Boolean | 1..1 | |
| returnedmemberclose_established | Boolean | 1..1 | |
| transferwhole_established | Boolean | 1..1 | |
| withdrawalcustody_established | Boolean | 1..1 | |
| releasecurrent_established | Boolean | 1..1 | |
| newsessionverified_established | Boolean | 1..1 | |
| appendadmitted_established | Boolean | 1..1 | |
| transferfenced_established | Boolean | 1..1 | |
| transferpartialcommitted_established | Boolean | 1..1 | |
| restorecommitted_established | Boolean | 1..1 | |
| wholesupersession_established | Boolean | 1..1 | |
| transferpartialdispatchpending_established | Boolean | 1..1 | |
| restoredispatchpending_established | Boolean | 1..1 | |
| transferpartialdelivered_established | Boolean | 1..1 | |
| restoredelivered_established | Boolean | 1..1 | |
| transferpartialadopted_established | Boolean | 1..1 | |
| restoreadopted_established | Boolean | 1..1 | |
| transferpartialactive_established | Boolean | 1..1 | |
| restoreactive_established | Boolean | 1..1 | |

## Invariants

The properties are projections of positively qualified guards at one recorded revision. An unknown input remains unknown in the owning selector. The Boolean clause never converts it into a verified false or a permitted move.

### ReservationAdmitted

All applicable reservation guards true against the exact proposal, all members compared and no provider custody gap.

```filament
self.reservationadmitted_established = true
```

### ReservationDefinitivelyDenied

An applicable false guard and no potentially applicable unknown guard authorize only the exact refusal result.

```filament
self.reservationdefinitivelydenied_established = true
```

### ReservationCommitAuthorized

The exact current reservation revision still holds all original exclusive claims. The request matches its original lookup and ordered member set. Verify each immutable M05 preparation receipt against the exact owning grant and held claim, original member, reservation and lookup, and current compared revisions. Each receipt qualifies the original spend without posting it.

```filament
self.reservationcommitauthorized_established = true
```

### ReservationCommitProved

Durable readback by the original lookup proves one atomic Board write of the full ordered set, the corresponding M12 epochs, the M05 spends and stable E073/E036 outbox identities. Replay returns the same result.

```filament
self.reservationcommitproved_established = true
```

### OriginalUncertain

Evidence identifies an incomplete or uncertain original operation. Record that gap and continue readback without starting another operation. An exact committed result completes the original authorized T05 using its durable evidence.

```filament
self.originaluncertain_established = true
```

### OriginalUnused

Final nonapplication of the original pending operation and disposition of custody and grant are verified.

```filament
self.originalunused_established = true
```

### ExactQueued

The exact original order and current expected recipient are bound to the Relay queue receipt.

```filament
self.exactqueued_established = true
```

### ExactRefusal

A verified fault binds the exact original attempt.

```filament
self.exactrefusal_established = true
```

### ExactDelivery

Delivery proof is for the exact message, route and generation.

```filament
self.exactdelivery_established = true
```

### ExactConsumption

Consumption evidence binds the current generation, order and applicable member epochs.

```filament
self.exactconsumption_established = true
```

### VerifiedSuccessor

Successor binding is qualified and the earlier consuming generation cannot authorize the successor.

```filament
self.verifiedsuccessor_established = true
```

### ExactTerminalDispatch

Readback qualifies final delivery disposition for the exact assignment and message when issued.

```filament
self.exactterminaldispatch_established = true
```

### ExactAcceptance

Acceptance evidence matches current assignment, message and session.

```filament
self.exactacceptance_established = true
```

### AdoptionCurrent

Consumption, explicit acceptance, case revision, recipient and member epochs match authoritative current values.

```filament
self.adoptioncurrent_established = true
```

### MemberActivationCurrent

A distinct M06 case-owner qualification recorded after the exact current E075 adoption verifies the member, epoch, order and case revisions, actor generation and receipt. Verify predecessor settlement where applicable. Historical E039 cannot establish this guard.

```filament
self.memberactivationcurrent_established = true
```

### ReturnedMemberClose

Verified returned case disposition and resource/custody review for the named member.

```filament
self.returnedmemberclose_established = true
```

### TransferWhole

Transfer custody is complete, exact successor was verified, and no old member remains.

```filament
self.transferwhole_established = true
```

### WithdrawalCustody

Original custody was either not applied or is settled with recorded preservation, including any provider side effects.

```filament
self.withdrawalcustody_established = true
```

### ReleaseCurrent

All member epochs and M49 custody are discharged for this assignment.

```filament
self.releasecurrent_established = true
```

### NewSessionVerified

Authoritative generation changed. Newly observed generation does not have inherited adoption proof.

```filament
self.newsessionverified_established = true
```

### AppendAdmitted

All added member claims, authority, eligibility, operation, scope and measurable capacity were verified together. Require exact durable M05 preparations and compare both owners' pins in the joint write before emitting E074 for the addition. Preserve existing claims and epochs.

```filament
self.appendadmitted_established = true
```

### TransferFenced

Verified current scoped transfer request and old authority fence have been recorded before replacement.

```filament
self.transferfenced_established = true
```

### TransferPartialCommitted

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Committed.

```filament
self.transferpartialcommitted_established = true
```

### RestoreCommitted

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Committed.

```filament
self.restorecommitted_established = true
```

### WholeSupersession

Newer authoritative assignment covers all old members and both Relay order supersession and Board epoch disposition are verified.

```filament
self.wholesupersession_established = true
```

### TransferPartialDispatchPending

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly DispatchPending.

```filament
self.transferpartialdispatchpending_established = true
```

### RestoreDispatchPending

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally DispatchPending.

```filament
self.restoredispatchpending_established = true
```

### TransferPartialDelivered

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Delivered.

```filament
self.transferpartialdelivered_established = true
```

### RestoreDelivered

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Delivered.

```filament
self.restoredelivered_established = true
```

### TransferPartialAdopted

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Adopted.

```filament
self.transferpartialadopted_established = true
```

### RestoreAdopted

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Adopted.

```filament
self.restoreadopted_established = true
```

### TransferPartialActive

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Active.

```filament
self.transferpartialactive_established = true
```

### RestoreActive

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Active.

```filament
self.restoreactive_established = true
```

## Operations

### m12_t02

M12-T02 records the qualified M12-ReservationRequested boundary for Proposed to Reserved.  See the owning specification for input and effect details.

Pre: ReservationAdmitted

### m12_t03

M12-T03 records the qualified M12-ReservationRequested boundary for Proposed to Refused.  See the owning specification for input and effect details.

Pre: ReservationDefinitivelyDenied

### m12_t05

M12-T05 compares and commits the M12 reservation and M05 preparations in one authoritative Board transaction for the original lookup. The assignment, epochs, permanent grant spends and stable E073/E036 publication records become durable together. Qualify presentation and publication from exact commit readback. An uncertain write stays Reserved and reconciles by the original lookup.

Pre: ReservationCommitAuthorized

Post: ReservationCommitProved

### m12_t06

M12-T06 records the qualified E008 boundary for Reserved to Reserved.  See the owning specification for input and effect details.

Pre: OriginalUncertain

### m12_t07

M12-T07 records the qualified M12-WithdrawalRequested boundary for Reserved to Cancelled.  See the owning specification for input and effect details.

Pre: OriginalUnused

### m12_t07e

M12-T07E records the qualified M12-ReservationElapsed boundary for Reserved to Cancelled.  See the owning specification for input and effect details.

Pre: OriginalUnused

### m12_t08

M12-T08 records the qualified E094 boundary for Committed to DispatchPending.  See the owning specification for input and effect details.

Pre: ExactQueued

### m12_t09

M12-T09 records the qualified E095 boundary for Committed to Committed.  See the owning specification for input and effect details.

Pre: ExactRefusal

### m12_t10

M12-T10 records the qualified E098 boundary for DispatchPending to Delivered.  See the owning specification for input and effect details.

Pre: ExactDelivery

### m12_t11p

M12-T11P records the qualified E101 boundary for DispatchPending to DispatchPending.  See the owning specification for input and effect details.

Pre: ExactConsumption

### m12_t11d

M12-T11D records the qualified E101 boundary for Delivered to Delivered.  See the owning specification for input and effect details.

Pre: ExactConsumption

### m12_t12p

M12-T12P records the qualified E107 boundary for DispatchPending to DispatchPending.  See the owning specification for input and effect details.

Pre: VerifiedSuccessor

### m12_t12d

M12-T12D records the qualified E107 boundary for Delivered to DispatchPending.  See the owning specification for input and effect details.

Pre: VerifiedSuccessor

### m12_t13p

M12-T13P records the qualified M12-DispatchTerminalObserved boundary for DispatchPending to Committed.  See the owning specification for input and effect details.

Pre: ExactTerminalDispatch

### m12_t13d

M12-T13D records the qualified M12-DispatchTerminalObserved boundary for Delivered to Committed.  See the owning specification for input and effect details.

Pre: ExactTerminalDispatch

### m12_t14

M12-T14 records the qualified E105 boundary for Delivered to Delivered.  See the owning specification for input and effect details.

Pre: ExactAcceptance

### m12_t15

M12-T15 records the qualified M12-AdoptionRequested boundary for Delivered to Adopted.  See the owning specification for input and effect details.

Pre: AdoptionCurrent

### m12_t17

M12-T17 records the qualified M12-MemberActivationQualified boundary for Adopted to Active.  See the owning specification for input and effect details.

Pre: MemberActivationCurrent

### m12_t21

M12-T21 records the qualified M12-MemberActivationQualified boundary for Active to Active.  See the owning specification for input and effect details.

Pre: MemberActivationCurrent

### m12_t22

M12-T22 records the qualified E049 boundary for Active to Active.  See the owning specification for input and effect details.

Pre: ReturnedMemberClose

### m12_t25

M12-T25 records the qualified M12-TransferSettlement boundary for TransferPending to Superseded.  See the owning specification for input and effect details.

Pre: TransferWhole

### m12_t30

M12-T30 records the qualified M12-WithdrawalRequested boundary for Active to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t32

M12-T32 records the qualified E208 boundary for Active to Released.  See the owning specification for input and effect details.

Pre: ReleaseCurrent

### m12_t34a

M12-T34A records the qualified E116 boundary for Adopted to Adopted.  See the owning specification for input and effect details.

Pre: NewSessionVerified

### m12_t34c

M12-T34C records the qualified E116 boundary for Active to Active.  See the owning specification for input and effect details.

Pre: NewSessionVerified

### m12_t19c

M12-T19C records the qualified M12-AppendRequested boundary for Committed to Committed.  See the owning specification for input and effect details.

Pre: AppendAdmitted

### m12_t23c

M12-T23C records the qualified E076 boundary for Committed to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24c

M12-T24C records the qualified M12-TransferSettlement boundary for TransferPending to Committed.  See the owning specification for input and effect details.

Pre: TransferPartialCommitted

### m12_t27c

M12-T27C records the qualified M12-TransferCancellationRequested boundary for TransferPending to Committed.  See the owning specification for input and effect details.

Pre: RestoreCommitted

### m12_t28c

M12-T28C records the qualified E106 boundary for Committed to Superseded.  See the owning specification for input and effect details.

Pre: WholeSupersession

### m12_t29c

M12-T29C records the qualified M12-WithdrawalRequested boundary for Committed to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t19p

M12-T19P records the qualified M12-AppendRequested boundary for DispatchPending to DispatchPending.  See the owning specification for input and effect details.

Pre: AppendAdmitted

### m12_t23p

M12-T23P records the qualified E076 boundary for DispatchPending to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24p

M12-T24P records the qualified M12-TransferSettlement boundary for TransferPending to DispatchPending.  See the owning specification for input and effect details.

Pre: TransferPartialDispatchPending

### m12_t27p

M12-T27P records the qualified M12-TransferCancellationRequested boundary for TransferPending to DispatchPending.  See the owning specification for input and effect details.

Pre: RestoreDispatchPending

### m12_t28p

M12-T28P records the qualified E106 boundary for DispatchPending to Superseded.  See the owning specification for input and effect details.

Pre: WholeSupersession

### m12_t29p

M12-T29P records the qualified M12-WithdrawalRequested boundary for DispatchPending to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t19d

M12-T19D records the qualified M12-AppendRequested boundary for Delivered to Delivered.  See the owning specification for input and effect details.

Pre: AppendAdmitted

### m12_t23d

M12-T23D records the qualified E076 boundary for Delivered to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24d

M12-T24D records the qualified M12-TransferSettlement boundary for TransferPending to Delivered.  See the owning specification for input and effect details.

Pre: TransferPartialDelivered

### m12_t27d

M12-T27D records the qualified M12-TransferCancellationRequested boundary for TransferPending to Delivered.  See the owning specification for input and effect details.

Pre: RestoreDelivered

### m12_t28d

M12-T28D records the qualified E106 boundary for Delivered to Superseded.  See the owning specification for input and effect details.

Pre: WholeSupersession

### m12_t29d

M12-T29D records the qualified M12-WithdrawalRequested boundary for Delivered to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t19a

M12-T19A records the qualified M12-AppendRequested boundary for Adopted to Adopted.  See the owning specification for input and effect details.

Pre: AppendAdmitted

### m12_t23a

M12-T23A records the qualified E076 boundary for Adopted to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24a

M12-T24A records the qualified M12-TransferSettlement boundary for TransferPending to Adopted.  See the owning specification for input and effect details.

Pre: TransferPartialAdopted

### m12_t27a

M12-T27A records the qualified M12-TransferCancellationRequested boundary for TransferPending to Adopted.  See the owning specification for input and effect details.

Pre: RestoreAdopted

### m12_t29a

M12-T29A records the qualified M12-WithdrawalRequested boundary for Adopted to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t19v

M12-T19V records the qualified M12-AppendRequested boundary for Active to Active.  See the owning specification for input and effect details.

Pre: AppendAdmitted

### m12_t23v

M12-T23V records the qualified E076 boundary for Active to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24v

M12-T24V records the qualified M12-TransferSettlement boundary for TransferPending to Active.  See the owning specification for input and effect details.

Pre: TransferPartialActive

### m12_t27v

M12-T27V records the qualified M12-TransferCancellationRequested boundary for TransferPending to Active.  See the owning specification for input and effect details.

Pre: RestoreActive

## States

| State | Description |
|---|---|
| Proposed | Current proposal with no ticket claim |
| Reserved | Exclusive proposal claims await exact settlement |
| Committed | An ordered assignment exists without delivery |
| DispatchPending | Exact message awaits transport evidence |
| Delivered | Transport proof exists and adoption remains to be proved |
| Adopted | Current recipient owns the order but the first case need not be active |
| Active | One or more member cases have activated under exact epochs |
| TransferPending | Named old epochs are fenced until verified disposition |
| Released | Member epochs and custody settled under M49 |
| Superseded | All affected member authorities replaced by verified successor epochs |
| Refused | Definitively refused proposal with no claim |
| Cancelled | Qualified withdrawal settled the assignment |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Reserved | m12_t02 | ReservationAdmitted | |
| Proposed | Refused | m12_t03 | ReservationDefinitivelyDenied | |
| Reserved | Committed | m12_t05 | ReservationCommitAuthorized | |
| Reserved | Reserved | m12_t06 | OriginalUncertain | |
| Reserved | Cancelled | m12_t07 | OriginalUnused | |
| Reserved | Cancelled | m12_t07e | OriginalUnused | |
| Committed | DispatchPending | m12_t08 | ExactQueued | |
| Committed | Committed | m12_t09 | ExactRefusal | |
| DispatchPending | Delivered | m12_t10 | ExactDelivery | |
| DispatchPending | DispatchPending | m12_t11p | ExactConsumption | |
| Delivered | Delivered | m12_t11d | ExactConsumption | |
| DispatchPending | DispatchPending | m12_t12p | VerifiedSuccessor | |
| Delivered | DispatchPending | m12_t12d | VerifiedSuccessor | |
| DispatchPending | Committed | m12_t13p | ExactTerminalDispatch | |
| Delivered | Committed | m12_t13d | ExactTerminalDispatch | |
| Delivered | Delivered | m12_t14 | ExactAcceptance | |
| Delivered | Adopted | m12_t15 | AdoptionCurrent | |
| Adopted | Active | m12_t17 | MemberActivationCurrent | |
| Active | Active | m12_t21 | MemberActivationCurrent | |
| Active | Active | m12_t22 | ReturnedMemberClose | |
| TransferPending | Superseded | m12_t25 | TransferWhole | |
| Active | Cancelled | m12_t30 | WithdrawalCustody | |
| Active | Released | m12_t32 | ReleaseCurrent | |
| Adopted | Adopted | m12_t34a | NewSessionVerified | |
| Active | Active | m12_t34c | NewSessionVerified | |
| Committed | Committed | m12_t19c | AppendAdmitted | |
| Committed | TransferPending | m12_t23c | TransferFenced | |
| TransferPending | Committed | m12_t24c | TransferPartialCommitted | |
| TransferPending | Committed | m12_t27c | RestoreCommitted | |
| Committed | Superseded | m12_t28c | WholeSupersession | |
| Committed | Cancelled | m12_t29c | WithdrawalCustody | |
| DispatchPending | DispatchPending | m12_t19p | AppendAdmitted | |
| DispatchPending | TransferPending | m12_t23p | TransferFenced | |
| TransferPending | DispatchPending | m12_t24p | TransferPartialDispatchPending | |
| TransferPending | DispatchPending | m12_t27p | RestoreDispatchPending | |
| DispatchPending | Superseded | m12_t28p | WholeSupersession | |
| DispatchPending | Cancelled | m12_t29p | WithdrawalCustody | |
| Delivered | Delivered | m12_t19d | AppendAdmitted | |
| Delivered | TransferPending | m12_t23d | TransferFenced | |
| TransferPending | Delivered | m12_t24d | TransferPartialDelivered | |
| TransferPending | Delivered | m12_t27d | RestoreDelivered | |
| Delivered | Superseded | m12_t28d | WholeSupersession | |
| Delivered | Cancelled | m12_t29d | WithdrawalCustody | |
| Adopted | Adopted | m12_t19a | AppendAdmitted | |
| Adopted | TransferPending | m12_t23a | TransferFenced | |
| TransferPending | Adopted | m12_t24a | TransferPartialAdopted | |
| TransferPending | Adopted | m12_t27a | RestoreAdopted | |
| Adopted | Cancelled | m12_t29a | WithdrawalCustody | |
| Active | Active | m12_t19v | AppendAdmitted | |
| Active | TransferPending | m12_t23v | TransferFenced | |
| TransferPending | Active | m12_t24v | TransferPartialActive | |
| TransferPending | Active | m12_t27v | RestoreActive | |
