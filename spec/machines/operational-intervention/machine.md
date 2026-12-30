---
id: M14-OperationalIntervention
title: "M14 Operational intervention and escalation"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board-events/E084
  - type: consumes
    target: ix://agent-ix/ix-board/M14-DueDeadlineElapsed
  - type: consumes
    target: ix://agent-ix/ix-board/M14-ClaimRequested
  - type: consumes
    target: ix://agent-ix/ix-board-events/E087
  - type: consumes
    target: ix://agent-ix/ix-board/M14-ClaimDeadlineElapsed
  - type: consumes
    target: ix://agent-ix/ix-board/M14-UnusedReturnVerified
  - type: consumes
    target: ix://agent-ix/ix-board-events/E095
  - type: consumes
    target: ix://agent-ix/ix-board-events/E007
  - type: consumes
    target: ix://agent-ix/ix-board-events/E008
  - type: consumes
    target: ix://agent-ix/ix-board-events/E094
  - type: consumes
    target: ix://agent-ix/ix-board-events/E098
  - type: consumes
    target: ix://agent-ix/ix-board/M14-OperationReceiptVerified
  - type: consumes
    target: ix://agent-ix/ix-board/M14-DeliveryTerminalVerified
  - type: consumes
    target: ix://agent-ix/ix-board-events/E342
  - type: consumes
    target: ix://agent-ix/ix-board-events/E101
  - type: consumes
    target: ix://agent-ix/ix-board-events/E105
  - type: consumes
    target: ix://agent-ix/ix-board-events/E088
  - type: consumes
    target: ix://agent-ix/ix-board/M14-RecoveryDeadlineElapsed
  - type: consumes
    target: ix://agent-ix/ix-board-events/E108
  - type: consumes
    target: ix://agent-ix/ix-board-events/E109
  - type: consumes
    target: ix://agent-ix/ix-board-events/E111
  - type: consumes
    target: ix://agent-ix/ix-board-events/E110
  - type: consumes
    target: ix://agent-ix/ix-board-events/E091
  - type: consumes
    target: ix://agent-ix/ix-board-events/E089
  - type: consumes
    target: ix://agent-ix/ix-board/M14-EndingEvidence
  - type: consumes
    target: ix://agent-ix/ix-board-events/E002
  - type: consumes
    target: ix://agent-ix/ix-board-events/E003
  - type: consumes
    target: ix://agent-ix/ix-board-events/E393
  - type: raises
    target: ix://agent-ix/ix-board-events/E085
  - type: raises
    target: ix://agent-ix/ix-board-events/E086
  - type: raises
    target: ix://agent-ix/ix-board-events/E344
  - type: raises
    target: ix://agent-ix/ix-board-events/E092
  - type: raises
    target: ix://agent-ix/ix-board-events/E090
  - type: raises
    target: ix://agent-ix/ix-board-events/E084
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1574
  subject: ix://agent-ix/ix-board/M14-OperationalIntervention
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "2e72f7cbee97e5135a7c0db2da60fccd33b204ea"
  initial_state: Observed
  terminal_states: [Resolved, Withdrawn, Superseded]
  actors:
    - id: board
      authority: ix://agent-ix/ix-board/FR-1574
    - id: clock
      authority: ix://agent-ix/ix-board/FR-1574
    - id: executor
      authority: ix://agent-ix/ix-board/FR-1574
    - id: provider
      authority: ix://agent-ix/ix-board/FR-1574
    - id: recipient
      authority: ix://agent-ix/ix-board/FR-1574
    - id: evidence
      authority: ix://agent-ix/ix-board/FR-1574
    - id: operator
      authority: ix://agent-ix/ix-board/FR-1574
    - id: source
      authority: ix://agent-ix/ix-board/FR-1574
  transitions:
    - id: M14-T02
      operation: m14_t02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T03
      operation: m14_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-DueDeadlineElapsed
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E085]
    - id: M14-T04
      operation: m14_t04
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-ClaimRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E086]
    - id: M14-T08
      operation: m14_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E087
      actor: executor
      permitted_effects: []
      emitted_events: []
    - id: M14-T09E
      operation: m14_t09e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-ClaimDeadlineElapsed
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E344]
    - id: M14-T09R
      operation: m14_t09r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-UnusedReturnVerified
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E344]
    - id: M14-T10M
      operation: m14_t10m
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E095
      actor: provider
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E344]
    - id: M14-T10O
      operation: m14_t10o
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E007
      actor: provider
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E344]
    - id: M14-T11
      operation: m14_t11
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E008
      actor: provider
      permitted_effects: []
      emitted_events: []
    - id: M14-T12
      operation: m14_t12
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E094
      actor: provider
      permitted_effects: []
      emitted_events: []
    - id: M14-T13
      operation: m14_t13
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E098
      actor: provider
      permitted_effects: []
      emitted_events: []
    - id: M14-T14
      operation: m14_t14
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-OperationReceiptVerified
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T15P
      operation: m14_t15p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-DeliveryTerminalVerified
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T15B
      operation: m14_t15b
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E342
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T16C
      operation: m14_t16c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E101
      actor: recipient
      permitted_effects: []
      emitted_events: []
    - id: M14-T16A
      operation: m14_t16a
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E105
      actor: recipient
      permitted_effects: []
      emitted_events: []
    - id: M14-T17
      operation: m14_t17
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E088
      actor: evidence
      permitted_effects: []
      emitted_events: []
    - id: M14-T21E
      operation: m14_t21e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-RecoveryDeadlineElapsed
      actor: clock
      permitted_effects: []
      emitted_events: []
    - id: M14-T21O
      operation: m14_t21o
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T25F
      operation: m14_t25f
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E108
      actor: operator
      permitted_effects: []
      emitted_events: []
    - id: M14-T25I
      operation: m14_t25i
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E109
      actor: operator
      permitted_effects: []
      emitted_events: []
    - id: M14-T25C
      operation: m14_t25c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E111
      actor: provider
      permitted_effects: []
      emitted_events: []
    - id: M14-T26
      operation: m14_t26
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E110
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E085]
    - id: M14-T27
      operation: m14_t27
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E110
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T28
      operation: m14_t28
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E091
      actor: operator
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E085]
    - id: M14-T18U
      operation: m14_t18u
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E089
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E085]
    - id: M14-T19U
      operation: m14_t19u
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E089
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E090]
    - id: M14-T18C
      operation: m14_t18c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E089
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E085]
    - id: M14-T19C
      operation: m14_t19c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E089
      actor: clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E090]
    - id: M14-T22O
      operation: m14_t22o
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23O
      operation: m14_t23o
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24O
      operation: m14_t24o
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29OE
      operation: m14_t29oe
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29OC
      operation: m14_t29oc
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T02D
      operation: m14_t02d
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22D
      operation: m14_t22d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23D
      operation: m14_t23d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24D
      operation: m14_t24d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29DE
      operation: m14_t29de
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29DC
      operation: m14_t29dc
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T02L
      operation: m14_t02l
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22L
      operation: m14_t22l
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23L
      operation: m14_t23l
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24L
      operation: m14_t24l
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T02S
      operation: m14_t02s
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22S
      operation: m14_t22s
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23S
      operation: m14_t23s
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24S
      operation: m14_t24s
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T02U
      operation: m14_t02u
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22U
      operation: m14_t22u
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23U
      operation: m14_t23u
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24U
      operation: m14_t24u
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29UE
      operation: m14_t29ue
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29UC
      operation: m14_t29uc
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T02C
      operation: m14_t02c
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22C
      operation: m14_t22c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23C
      operation: m14_t23c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24C
      operation: m14_t24c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29CE
      operation: m14_t29ce
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29CC
      operation: m14_t29cc
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T02E
      operation: m14_t02e
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E084
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M14-T22E
      operation: m14_t22e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23E
      operation: m14_t23e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24E
      operation: m14_t24e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29EE
      operation: m14_t29ee
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29EC
      operation: m14_t29ec
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T22R
      operation: m14_t22r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T23R
      operation: m14_t23r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T24R
      operation: m14_t24r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M14-EndingEvidence
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E092]
    - id: M14-T29RE
      operation: m14_t29re
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E002
      actor: source
      permitted_effects: []
      emitted_events: []
    - id: M14-T29RC
      operation: m14_t29rc
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E003
      actor: source
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: SameObservation
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DueCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: ClaimPermitted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: OriginalSendProven
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: FinalUnused
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: reconcile
    - clause: OriginalRefusalProven
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: reconcile
    - clause: UncertainOriginal
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: reconcile
    - clause: QueueCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DeliveryCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: OperationReceiptCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: OriginalDeliveryTerminal
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: AcknowledgmentObserved
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: UptakeCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: ConditionStillHolds
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: MatchingEscalation
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: AuthorizedRetry
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DecisionWithdraws
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: BudgetRemaining
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: BudgetExhausted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DispositionResolved
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DispositionWithdrawn
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: DispositionSuperseded
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
    - clause: CurrentEvidenceGap
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1574
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: wait-for-evidence
  clocks:
    - id: claim_expiry
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/ix-board-events/E086
      expires_as: ix://agent-ix/ix-board/M14-ClaimDeadlineElapsed
      duration_rule: ix://agent-ix/ix-board/FR-1574
      cancel_on: [ix://agent-ix/ix-board-events/E087, ix://agent-ix/ix-board-events/E344]
    - id: recovery_window
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/ix-board-events/E088
      expires_as: ix://agent-ix/ix-board/M14-RecoveryDeadlineElapsed
      duration_rule: ix://agent-ix/ix-board/FR-1574
      cancel_on: [ix://agent-ix/ix-board-events/E092]
---
# [M14-OperationalIntervention] M14 Operational intervention and escalation

[Owning specification](FR-1574-operational-intervention.md) records guard evidence, operating effects, migrations, and diagnostic rows that select no state advance. The numbered event IDs are provisional reference bindings until the shared catalogue and exact production authorities are approved. Each local candidate input lists its own wire and authority dependencies without claiming a catalogue allocation.

Creation records one qualified E084 from a sealed observation or its explicitly approved reconciliation projection. Candidate E393 relates one M32 route receipt to the exact original obligation without minting a claim. Duplicate observations and refused claims remain diagnostics until an applicable typed move is authorized. Resolved, Withdrawn and Superseded all require the terminal accounting in FR-1574. An outstanding effect requires durable M31 custody acceptance with exact obligation, claim, epoch, ordinal, lookup, budget revision and custodian. A late original receipt follows that recorded route, accounts once against the original ledger and leaves the terminal state unchanged.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Observed
    Observed --> Due
    Due --> Claimed
    Claimed --> Sent
    Claimed --> Due
    Claimed --> Cooldown
    Sent --> AwaitingUptake
    Sent --> Cooldown
    AwaitingUptake --> Recovering
    Recovering --> Cooldown
    Escalated --> Due
    Escalated --> Withdrawn
    AwaitingUptake --> Due
    AwaitingUptake --> Escalated
    Cooldown --> Due
    Cooldown --> Escalated
    Observed --> Resolved
    Observed --> Withdrawn
    Observed --> Superseded
    Due --> Resolved
    Due --> Withdrawn
    Due --> Superseded
    Claimed --> Resolved
    Claimed --> Withdrawn
    Claimed --> Superseded
    Sent --> Resolved
    Sent --> Withdrawn
    Sent --> Superseded
    AwaitingUptake --> Resolved
    AwaitingUptake --> Withdrawn
    AwaitingUptake --> Superseded
    Cooldown --> Resolved
    Cooldown --> Withdrawn
    Cooldown --> Superseded
    Escalated --> Resolved
    Escalated --> Superseded
    Recovering --> Resolved
    Recovering --> Withdrawn
    Recovering --> Superseded
    Resolved --> [*]
    Withdrawn --> [*]
    Superseded --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| sameobservation_established | Boolean | 1..1 | |
| duecurrent_established | Boolean | 1..1 | |
| claimpermitted_established | Boolean | 1..1 | |
| originalsendproven_established | Boolean | 1..1 | |
| finalunused_established | Boolean | 1..1 | |
| originalrefusalproven_established | Boolean | 1..1 | |
| uncertainoriginal_established | Boolean | 1..1 | |
| queuecurrent_established | Boolean | 1..1 | |
| deliverycurrent_established | Boolean | 1..1 | |
| operationreceiptcurrent_established | Boolean | 1..1 | |
| originaldeliveryterminal_established | Boolean | 1..1 | |
| acknowledgmentobserved_established | Boolean | 1..1 | |
| uptakecurrent_established | Boolean | 1..1 | |
| conditionstillholds_established | Boolean | 1..1 | |
| matchingescalation_established | Boolean | 1..1 | |
| authorizedretry_established | Boolean | 1..1 | |
| decisionwithdraws_established | Boolean | 1..1 | |
| budgetremaining_established | Boolean | 1..1 | |
| budgetexhausted_established | Boolean | 1..1 | |
| dispositionresolved_established | Boolean | 1..1 | |
| dispositionwithdrawn_established | Boolean | 1..1 | |
| dispositionsuperseded_established | Boolean | 1..1 | |
| currentevidencegap_established | Boolean | 1..1 | |

## Invariants

The properties are projections of positively qualified guards at one recorded revision. An unknown input remains unknown in the owning selector. The Boolean clause never converts it into a verified false or a permitted move.

### SameObservation

Original obligation identity and attributable observation agree. This action updates evidence only.

```filament
self.sameobservation_established = true
```

### DueCurrent

Original deadline and sealed condition are current and exact scope and actor are verified.

```filament
self.duecurrent_established = true
```

### ClaimPermitted

Atomic current claim absence, exact current epoch/executor, authorized action and control, condition, recipient gap and original lookup key all qualified.

```filament
self.claimpermitted_established = true
```

### OriginalSendProven

Exact attempt and qualified provider readback show accepted original dispatch; original ordinal is unspent.

```filament
self.originalsendproven_established = true
```

### FinalUnused

Authoritative qualified source proves final original nonapplication and no spend. Timer, owner return or absent send receipt alone is insufficient.

```filament
self.finalunused_established = true
```

### OriginalRefusalProven

Final provider refusal corresponds to an actual original attempt and exact live claim. Record the ordinal once.

```filament
self.originalrefusalproven_established = true
```

### UncertainOriginal

A qualified original provider effect remains uncertain. Record only the gap and preserve the claim.

```filament
self.uncertainoriginal_established = true
```

### QueueCurrent

Exact qualified queue receipt belongs to the same operation/communication. It does not establish acceptance.

```filament
self.queuecurrent_established = true
```

### DeliveryCurrent

Exact inbound receipt establishes delivery of the original action and original generation.

```filament
self.deliverycurrent_established = true
```

### OperationReceiptCurrent

Independent readback verifies the accepted original operation receipt, distinct from the recorded attempt.

```filament
self.operationreceiptcurrent_established = true
```

### OriginalDeliveryTerminal

Exact provider disposition proves final delivery failure for the same action and message.

```filament
self.originaldeliveryterminal_established = true
```

### AcknowledgmentObserved

Qualified receipt belongs to the exact original action. It makes no claim of independent uptake.

```filament
self.acknowledgmentobserved_established = true
```

### UptakeCurrent

Verified case or artifact progress belongs to the responsible actor, exact action, same scope and current epoch.

```filament
self.uptakecurrent_established = true
```

### ConditionStillHolds

Independent fresh evidence confirms the same condition remains under exact identity after recovery observation.

```filament
self.conditionstillholds_established = true
```

### MatchingEscalation

Exact incident and operator decision reference. Record only actor progress.

```filament
self.matchingescalation_established = true
```

### AuthorizedRetry

Original approval is attributed, matches current escalation and holds the surviving condition; original claim or effect cannot later change authority.

```filament
self.authorizedretry_established = true
```

### DecisionWithdraws

Authorized exact operator disposition removes this obligation and the exact terminal accounting required by FR-1574 is established, including durable M31 acceptance for unsettled effects.

```filament
self.decisionwithdraws_established = true
```

### BudgetRemaining

Persisted original attempt ledger and exact elapsed cooldown show known positive authority for another ordinal, and condition remains current.

```filament
self.budgetremaining_established = true
```

### BudgetExhausted

Qualified current cooldown and persisted current budget prove exhaustion; applicable condition verified and authorized destination known.

```filament
self.budgetexhausted_established = true
```

### DispositionResolved

Verified current condition clearance and terminal accounting under FR-1574, by exact settled ordinal, verified absence of an admitted claim or durable M31 acceptance.

```filament
self.dispositionresolved_established = true
```

### DispositionWithdrawn

Verified exact responsibility ended independently of this action and terminal accounting under FR-1574, by exact settled ordinal, verified absence of an admitted claim or durable M31 acceptance.

```filament
self.dispositionwithdrawn_established = true
```

### DispositionSuperseded

Verified old authority revision is no longer current and terminal accounting under FR-1574, by exact settled ordinal, verified absence of an admitted claim or durable M31 acceptance.

```filament
self.dispositionsuperseded_established = true
```

### CurrentEvidenceGap

Original obligation remains. Named required evidence expired or now conflicts.

```filament
self.currentevidencegap_established = true
```

## Operations

### m14_t02

M14-T02 records the qualified E084 boundary for Observed to Observed.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t03

M14-T03 records the qualified M14-DueDeadlineElapsed boundary for Observed to Due.  See the owning specification for input and effect details.

Pre: DueCurrent

### m14_t04

M14-T04 records the qualified M14-ClaimRequested boundary for Due to Claimed.  See the owning specification for input and effect details.

Pre: ClaimPermitted

### m14_t08

M14-T08 records the qualified E087 boundary for Claimed to Sent.  See the owning specification for input and effect details.

Pre: OriginalSendProven

### m14_t09e

M14-T09E records the qualified M14-ClaimDeadlineElapsed boundary for Claimed to Due.  See the owning specification for input and effect details.

Pre: FinalUnused

### m14_t09r

M14-T09R records the qualified M14-UnusedReturnVerified boundary for Claimed to Due.  See the owning specification for input and effect details.

Pre: FinalUnused

### m14_t10m

M14-T10M records the qualified E095 boundary for Claimed to Cooldown.  See the owning specification for input and effect details.

Pre: OriginalRefusalProven

### m14_t10o

M14-T10O records the qualified E007 boundary for Claimed to Cooldown.  See the owning specification for input and effect details.

Pre: OriginalRefusalProven

### m14_t11

M14-T11 records the qualified E008 boundary for Claimed to Claimed.  See the owning specification for input and effect details.

Pre: UncertainOriginal

### m14_t12

M14-T12 records the qualified E094 boundary for Sent to Sent.  See the owning specification for input and effect details.

Pre: QueueCurrent

### m14_t13

M14-T13 records the qualified E098 boundary for Sent to AwaitingUptake.  See the owning specification for input and effect details.

Pre: DeliveryCurrent

### m14_t14

M14-T14 records the qualified M14-OperationReceiptVerified boundary for Sent to AwaitingUptake.  See the owning specification for input and effect details.

Pre: OperationReceiptCurrent

### m14_t15p

M14-T15P records the qualified M14-DeliveryTerminalVerified boundary for Sent to Cooldown.  See the owning specification for input and effect details.

Pre: OriginalDeliveryTerminal

### m14_t15b

M14-T15B records the qualified E342 boundary for Sent to Cooldown.  See the owning specification for input and effect details.

Pre: OriginalDeliveryTerminal

### m14_t16c

M14-T16C records the qualified E101 boundary for AwaitingUptake to AwaitingUptake.  See the owning specification for input and effect details.

Pre: AcknowledgmentObserved

### m14_t16a

M14-T16A records the qualified E105 boundary for AwaitingUptake to AwaitingUptake.  See the owning specification for input and effect details.

Pre: AcknowledgmentObserved

### m14_t17

M14-T17 records the qualified E088 boundary for AwaitingUptake to Recovering.  See the owning specification for input and effect details.

Pre: UptakeCurrent

### m14_t21e

M14-T21E records the qualified M14-RecoveryDeadlineElapsed boundary for Recovering to Cooldown.  See the owning specification for input and effect details.

Pre: ConditionStillHolds

### m14_t21o

M14-T21O records the qualified E084 boundary for Recovering to Cooldown.  See the owning specification for input and effect details.

Pre: ConditionStillHolds

### m14_t25f

M14-T25F records the qualified E108 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: MatchingEscalation

### m14_t25i

M14-T25I records the qualified E109 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: MatchingEscalation

### m14_t25c

M14-T25C records the qualified E111 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: MatchingEscalation

### m14_t26

M14-T26 records the qualified E110 boundary for Escalated to Due.  See the owning specification for input and effect details.

Pre: AuthorizedRetry

### m14_t27

M14-T27 records the qualified E110 boundary for Escalated to Withdrawn.  See the owning specification for input and effect details.

Pre: DecisionWithdraws

### m14_t28

M14-T28 records the qualified E091 boundary for Escalated to Due.  See the owning specification for input and effect details.

Pre: AuthorizedRetry

### m14_t18u

M14-T18U records the qualified E089 boundary for AwaitingUptake to Due.  See the owning specification for input and effect details.

Pre: BudgetRemaining

### m14_t19u

M14-T19U records the qualified E089 boundary for AwaitingUptake to Escalated.  See the owning specification for input and effect details.

Pre: BudgetExhausted

### m14_t18c

M14-T18C records the qualified E089 boundary for Cooldown to Due.  See the owning specification for input and effect details.

Pre: BudgetRemaining

### m14_t19c

M14-T19C records the qualified E089 boundary for Cooldown to Escalated.  See the owning specification for input and effect details.

Pre: BudgetExhausted

### m14_t22o

M14-T22O records the qualified M14-EndingEvidence boundary for Observed to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23o

M14-T23O records the qualified M14-EndingEvidence boundary for Observed to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24o

M14-T24O records the qualified M14-EndingEvidence boundary for Observed to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29oe

M14-T29OE records the qualified E002 boundary for Observed to Observed.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29oc

M14-T29OC records the qualified E003 boundary for Observed to Observed.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t02d

M14-T02D records the qualified E084 boundary for Due to Due.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22d

M14-T22D records the qualified M14-EndingEvidence boundary for Due to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23d

M14-T23D records the qualified M14-EndingEvidence boundary for Due to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24d

M14-T24D records the qualified M14-EndingEvidence boundary for Due to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29de

M14-T29DE records the qualified E002 boundary for Due to Due.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29dc

M14-T29DC records the qualified E003 boundary for Due to Due.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t02l

M14-T02L records the qualified E084 boundary for Claimed to Claimed.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22l

M14-T22L records the qualified M14-EndingEvidence boundary for Claimed to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23l

M14-T23L records the qualified M14-EndingEvidence boundary for Claimed to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24l

M14-T24L records the qualified M14-EndingEvidence boundary for Claimed to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t02s

M14-T02S records the qualified E084 boundary for Sent to Sent.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22s

M14-T22S records the qualified M14-EndingEvidence boundary for Sent to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23s

M14-T23S records the qualified M14-EndingEvidence boundary for Sent to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24s

M14-T24S records the qualified M14-EndingEvidence boundary for Sent to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t02u

M14-T02U records the qualified E084 boundary for AwaitingUptake to AwaitingUptake.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22u

M14-T22U records the qualified M14-EndingEvidence boundary for AwaitingUptake to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23u

M14-T23U records the qualified M14-EndingEvidence boundary for AwaitingUptake to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24u

M14-T24U records the qualified M14-EndingEvidence boundary for AwaitingUptake to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29ue

M14-T29UE records the qualified E002 boundary for AwaitingUptake to AwaitingUptake.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29uc

M14-T29UC records the qualified E003 boundary for AwaitingUptake to AwaitingUptake.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t02c

M14-T02C records the qualified E084 boundary for Cooldown to Cooldown.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22c

M14-T22C records the qualified M14-EndingEvidence boundary for Cooldown to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23c

M14-T23C records the qualified M14-EndingEvidence boundary for Cooldown to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24c

M14-T24C records the qualified M14-EndingEvidence boundary for Cooldown to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29ce

M14-T29CE records the qualified E002 boundary for Cooldown to Cooldown.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29cc

M14-T29CC records the qualified E003 boundary for Cooldown to Cooldown.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t02e

M14-T02E records the qualified E084 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: SameObservation

### m14_t22e

M14-T22E records the qualified M14-EndingEvidence boundary for Escalated to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23e

M14-T23E records the qualified M14-EndingEvidence boundary for Escalated to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24e

M14-T24E records the qualified M14-EndingEvidence boundary for Escalated to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29ee

M14-T29EE records the qualified E002 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29ec

M14-T29EC records the qualified E003 boundary for Escalated to Escalated.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t22r

M14-T22R records the qualified M14-EndingEvidence boundary for Recovering to Resolved.  See the owning specification for input and effect details.

Pre: DispositionResolved

### m14_t23r

M14-T23R records the qualified M14-EndingEvidence boundary for Recovering to Withdrawn.  See the owning specification for input and effect details.

Pre: DispositionWithdrawn

### m14_t24r

M14-T24R records the qualified M14-EndingEvidence boundary for Recovering to Superseded.  See the owning specification for input and effect details.

Pre: DispositionSuperseded

### m14_t29re

M14-T29RE records the qualified E002 boundary for Recovering to Recovering.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

### m14_t29rc

M14-T29RC records the qualified E003 boundary for Recovering to Recovering.  See the owning specification for input and effect details.

Pre: CurrentEvidenceGap

## States

| State | Description |
|---|---|
| Observed | Condition recorded once with exact identity |
| Due | Current evidence permits requesting an intervention claim |
| Claimed | One live exclusive claim with original effect lookup |
| Sent | Qualified send recorded and exact ordinal spent |
| AwaitingUptake | Provider delivery or acceptance verified; independent uptake required |
| Cooldown | Earlier attempt remains counted while next window is held |
| Escalated | Named next actor/operator disposition awaited |
| Recovering | Independently verified uptake and ongoing evidence of clearance |
| Resolved | Duty independently proven settled |
| Withdrawn | Exact duty no longer applicable under verified disposition |
| Superseded | The authority or subject was replaced with independently verified disposition |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Observed | Observed | m14_t02 | SameObservation | |
| Observed | Due | m14_t03 | DueCurrent | |
| Due | Claimed | m14_t04 | ClaimPermitted | |
| Claimed | Sent | m14_t08 | OriginalSendProven | |
| Claimed | Due | m14_t09e | FinalUnused | |
| Claimed | Due | m14_t09r | FinalUnused | |
| Claimed | Cooldown | m14_t10m | OriginalRefusalProven | |
| Claimed | Cooldown | m14_t10o | OriginalRefusalProven | |
| Claimed | Claimed | m14_t11 | UncertainOriginal | |
| Sent | Sent | m14_t12 | QueueCurrent | |
| Sent | AwaitingUptake | m14_t13 | DeliveryCurrent | |
| Sent | AwaitingUptake | m14_t14 | OperationReceiptCurrent | |
| Sent | Cooldown | m14_t15p | OriginalDeliveryTerminal | |
| Sent | Cooldown | m14_t15b | OriginalDeliveryTerminal | |
| AwaitingUptake | AwaitingUptake | m14_t16c | AcknowledgmentObserved | |
| AwaitingUptake | AwaitingUptake | m14_t16a | AcknowledgmentObserved | |
| AwaitingUptake | Recovering | m14_t17 | UptakeCurrent | |
| Recovering | Cooldown | m14_t21e | ConditionStillHolds | |
| Recovering | Cooldown | m14_t21o | ConditionStillHolds | |
| Escalated | Escalated | m14_t25f | MatchingEscalation | |
| Escalated | Escalated | m14_t25i | MatchingEscalation | |
| Escalated | Escalated | m14_t25c | MatchingEscalation | |
| Escalated | Due | m14_t26 | AuthorizedRetry | |
| Escalated | Withdrawn | m14_t27 | DecisionWithdraws | |
| Escalated | Due | m14_t28 | AuthorizedRetry | |
| AwaitingUptake | Due | m14_t18u | BudgetRemaining | |
| AwaitingUptake | Escalated | m14_t19u | BudgetExhausted | |
| Cooldown | Due | m14_t18c | BudgetRemaining | |
| Cooldown | Escalated | m14_t19c | BudgetExhausted | |
| Observed | Resolved | m14_t22o | DispositionResolved | |
| Observed | Withdrawn | m14_t23o | DispositionWithdrawn | |
| Observed | Superseded | m14_t24o | DispositionSuperseded | |
| Observed | Observed | m14_t29oe | CurrentEvidenceGap | |
| Observed | Observed | m14_t29oc | CurrentEvidenceGap | |
| Due | Due | m14_t02d | SameObservation | |
| Due | Resolved | m14_t22d | DispositionResolved | |
| Due | Withdrawn | m14_t23d | DispositionWithdrawn | |
| Due | Superseded | m14_t24d | DispositionSuperseded | |
| Due | Due | m14_t29de | CurrentEvidenceGap | |
| Due | Due | m14_t29dc | CurrentEvidenceGap | |
| Claimed | Claimed | m14_t02l | SameObservation | |
| Claimed | Resolved | m14_t22l | DispositionResolved | |
| Claimed | Withdrawn | m14_t23l | DispositionWithdrawn | |
| Claimed | Superseded | m14_t24l | DispositionSuperseded | |
| Sent | Sent | m14_t02s | SameObservation | |
| Sent | Resolved | m14_t22s | DispositionResolved | |
| Sent | Withdrawn | m14_t23s | DispositionWithdrawn | |
| Sent | Superseded | m14_t24s | DispositionSuperseded | |
| AwaitingUptake | AwaitingUptake | m14_t02u | SameObservation | |
| AwaitingUptake | Resolved | m14_t22u | DispositionResolved | |
| AwaitingUptake | Withdrawn | m14_t23u | DispositionWithdrawn | |
| AwaitingUptake | Superseded | m14_t24u | DispositionSuperseded | |
| AwaitingUptake | AwaitingUptake | m14_t29ue | CurrentEvidenceGap | |
| AwaitingUptake | AwaitingUptake | m14_t29uc | CurrentEvidenceGap | |
| Cooldown | Cooldown | m14_t02c | SameObservation | |
| Cooldown | Resolved | m14_t22c | DispositionResolved | |
| Cooldown | Withdrawn | m14_t23c | DispositionWithdrawn | |
| Cooldown | Superseded | m14_t24c | DispositionSuperseded | |
| Cooldown | Cooldown | m14_t29ce | CurrentEvidenceGap | |
| Cooldown | Cooldown | m14_t29cc | CurrentEvidenceGap | |
| Escalated | Escalated | m14_t02e | SameObservation | |
| Escalated | Resolved | m14_t22e | DispositionResolved | |
| Escalated | Withdrawn | m14_t23e | DispositionWithdrawn | |
| Escalated | Superseded | m14_t24e | DispositionSuperseded | |
| Escalated | Escalated | m14_t29ee | CurrentEvidenceGap | |
| Escalated | Escalated | m14_t29ec | CurrentEvidenceGap | |
| Recovering | Resolved | m14_t22r | DispositionResolved | |
| Recovering | Withdrawn | m14_t23r | DispositionWithdrawn | |
| Recovering | Superseded | m14_t24r | DispositionSuperseded | |
| Recovering | Recovering | m14_t29re | CurrentEvidenceGap | |
| Recovering | Recovering | m14_t29rc | CurrentEvidenceGap | |
