---
id: M12-AssignmentOwnershipEpoch
title: "M12 Assignment and ownership epoch"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/Assignment
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M12-CommitRequested
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/ix-board/M12-WithdrawalRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationElapsed
  - type: consumes
    target: ix://agent-ix/ix-relay/E094
  - type: consumes
    target: ix://agent-ix/ix-relay/E095
  - type: consumes
    target: ix://agent-ix/ix-relay/E098
  - type: consumes
    target: ix://agent-ix/ix-relay/E101
  - type: consumes
    target: ix://agent-ix/ix-relay/E107
  - type: consumes
    target: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
  - type: consumes
    target: ix://agent-ix/ix-relay/E105
  - type: consumes
    target: ix://agent-ix/ix-runtime/E333
  - type: consumes
    target: ix://agent-ix/ix-board/M12-AdoptionRequested
  - type: raises
    target: ix://agent-ix/ix-board/M12-AdoptionCompareRefused
  - type: consumes
    target: ix://agent-ix/ix-board/E039
  - type: consumes
    target: ix://agent-ix/ix-board/M12-MemberActivationQualified
  - type: consumes
    target: ix://agent-ix/ix-board/M12-MemberSettlementQualified
  - type: consumes
    target: ix://agent-ix/ix-board/M12-TransferSettlement
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReleaseQualified
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationCommitted
  - type: consumes
    target: ix://agent-ix/ix-board/M12-ReservationSettled
  - type: consumes
    target: ix://agent-ix/ix-relay/E116
  - type: consumes
    target: ix://agent-ix/ix-board/M12-AppendRequested
  - type: consumes
    target: ix://agent-ix/ix-board/E076
  - type: consumes
    target: ix://agent-ix/ix-board/M12-TransferCancellationRequested
  - type: consumes
    target: ix://agent-ix/ix-relay/E106
  - type: consumes
    target: ix://agent-ix/ix-board/E034
  - type: consumes
    target: ix://agent-ix/ix-board/E035
  - type: consumes
    target: ix://agent-ix/ix-board/E036
  - type: consumes
    target: ix://agent-ix/ix-board/E071
  - type: consumes
    target: ix://agent-ix/ix-runtime/E127
  - type: consumes
    target: ix://agent-ix/dev-team/E207
  - type: raises
    target: ix://agent-ix/ix-board/E072
  - type: raises
    target: ix://agent-ix/ix-board/E340
  - type: raises
    target: ix://agent-ix/ix-board/E073
  - type: raises
    target: ix://agent-ix/ix-board/E078
  - type: raises
    target: ix://agent-ix/ix-board/E342
  - type: raises
    target: ix://agent-ix/ix-board/E075
  - type: raises
    target: ix://agent-ix/ix-board/E077
  - type: raises
    target: ix://agent-ix/ix-board/E074
  - type: raises
    target: ix://agent-ix/ix-board/E341
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1572
  subject: ix://agent-ix/ix-board/M12-AssignmentOwnershipEpoch
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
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
      emitted_events: [ix://agent-ix/ix-board/E072]
    - id: M12-T02-NoProjection
      operation: m12_t02_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T03
      operation: m12_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E340]
    - id: M12-T05
      operation: m12_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-CommitRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E073]
    - id: M12-T05-NoProjection
      operation: m12_t05_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-CommitRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T06
      operation: m12_t06
      guard_mode: clause
      event: ix://agent-ix/dev-team/E008
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T07
      operation: m12_t07
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T07E
      operation: m12_t07e
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReservationElapsed
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T08
      operation: m12_t08
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E094
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T09
      operation: m12_t09
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E095
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T10
      operation: m12_t10
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E098
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T11P
      operation: m12_t11p
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E101
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T11D
      operation: m12_t11d
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E101
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T12P
      operation: m12_t12p
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E107
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T12D
      operation: m12_t12d
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E107
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T13P
      operation: m12_t13p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E342]
    - id: M12-T13D
      operation: m12_t13d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-DispatchTerminalObserved
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E342]
    - id: M12-T14H
      operation: m12_t14h
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E105
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T14C
      operation: m12_t14c
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E333
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T14P
      operation: m12_t14p
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E333
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T14D
      operation: m12_t14d
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E333
      actor: native
      permitted_effects: []
      emitted_events: []
    - id: M12-T15R
      operation: m12_t15r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AdoptionRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E075]
    - id: M12-T15N
      operation: m12_t15n
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AdoptionRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E075]
    - id: M12-T15RRefused
      operation: m12_t15r_refused
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AdoptionRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M12-AdoptionCompareRefused]
    - id: M12-T15NRefused
      operation: m12_t15n_refused
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AdoptionRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M12-AdoptionCompareRefused]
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
      event: ix://agent-ix/ix-board/M12-MemberSettlementQualified
      actor: case_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T25
      operation: m12_t25
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T25-NoProjection
      operation: m12_t25_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T30
      operation: m12_t30
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T29CPartialOffer
      operation: m12_t29c_partial_offer
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T29PPartialOffer
      operation: m12_t29p_partial_offer
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T29DPartialOffer
      operation: m12_t29d_partial_offer
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T29APartialOffer
      operation: m12_t29a_partial_offer
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T30PartialOffer
      operation: m12_t30_partial_offer
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T32
      operation: m12_t32
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-ReleaseQualified
      actor: release_owner
      permitted_effects: []
      emitted_events: []
    - id: M12-T34A
      operation: m12_t34a
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E116
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T34C
      operation: m12_t34c
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E116
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T19C
      operation: m12_t19c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E074]
    - id: M12-T19C-NoProjection
      operation: m12_t19c_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T23C
      operation: m12_t23c
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24C
      operation: m12_t24c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T24C-NoProjection
      operation: m12_t24c_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T27C
      operation: m12_t27c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E341]
    - id: M12-T28C
      operation: m12_t28c
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29C
      operation: m12_t29c
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T19P
      operation: m12_t19p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E074]
    - id: M12-T19P-NoProjection
      operation: m12_t19p_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T23P
      operation: m12_t23p
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24P
      operation: m12_t24p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T24P-NoProjection
      operation: m12_t24p_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T27P
      operation: m12_t27p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E341]
    - id: M12-T28P
      operation: m12_t28p
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29P
      operation: m12_t29p
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T19D
      operation: m12_t19d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E074]
    - id: M12-T19D-NoProjection
      operation: m12_t19d_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T23D
      operation: m12_t23d
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24D
      operation: m12_t24d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T24D-NoProjection
      operation: m12_t24d_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T27D
      operation: m12_t27d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E341]
    - id: M12-T28D
      operation: m12_t28d
      guard_mode: clause
      event: ix://agent-ix/ix-relay/E106
      actor: relay
      permitted_effects: []
      emitted_events: []
    - id: M12-T29D
      operation: m12_t29d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T19A
      operation: m12_t19a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E074]
    - id: M12-T19A-NoProjection
      operation: m12_t19a_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T23A
      operation: m12_t23a
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24A
      operation: m12_t24a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T24A-NoProjection
      operation: m12_t24a_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T27A
      operation: m12_t27a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E341]
    - id: M12-T29A
      operation: m12_t29a
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-WithdrawalRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E078]
    - id: M12-T19V
      operation: m12_t19v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E074]
    - id: M12-T19V-NoProjection
      operation: m12_t19v_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-AppendRequested
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M12-T23V
      operation: m12_t23v
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M12-T24V
      operation: m12_t24v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077, ix://agent-ix/ix-board/E073]
    - id: M12-T24V-NoProjection
      operation: m12_t24v_no_projection
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferSettlement
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E077]
    - id: M12-T27V
      operation: m12_t27v
      guard_mode: clause
      event: ix://agent-ix/ix-board/M12-TransferCancellationRequested
      actor: board
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E341]
  guards:
    - clause: ReservationAdmittedWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationAdmittedWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationDefinitivelyDenied
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationCommitAuthorizedWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReservationCommitAuthorizedWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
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
    - clause: ExactHandoffOffer
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-relay/FR-067
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/FR-1584
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ExactNativeAcknowledgement
      evidence:
        - fact: ix://agent-ix/ix-runtime/E333
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/ix-runtime/E067
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AdoptionRelayCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-runtime/E333
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/ix-runtime/E067
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-relay/M20
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AdoptionNativeCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-runtime/E333
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/ix-runtime/E067
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AdoptionRelayCaseMismatch
      evidence:
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/M12-AdoptionRequested
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentCaseBinding
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1572-AC-5
        - fact: ix://agent-ix/ix-board/E039
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-runtime/E333
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/ix-runtime/E067
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-relay/M20
      on_unknown: wait-for-evidence
    - clause: AdoptionNativeCaseMismatch
      evidence:
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/M12-AdoptionRequested
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentCaseBinding
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1572-AC-5
        - fact: ix://agent-ix/ix-board/E039
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-runtime/E333
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/ix-runtime/E067
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: MemberActivationCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReturnedMemberClose
      evidence:
        - fact: ix://agent-ix/ix-board/M12-MemberSettlementQualified
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferWholeWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferWholeWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: WithdrawalCustody
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: PartialOfferWithdrawal
      evidence:
        - fact: ix://agent-ix/ix-board/M12-WithdrawalRequested
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentCaseBinding
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: ReleaseCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/M12-ReleaseQualified
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: NewSessionVerified
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AppendAdmittedWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: AppendAdmittedWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferFenced
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialCommittedWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialCommittedWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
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
    - clause: TransferPartialDispatchPendingWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialDispatchPendingWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreDispatchPending
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialDeliveredWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialDeliveredWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreDelivered
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialAdoptedWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialAdoptedWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: RestoreAdopted
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialActiveWithProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: TransferPartialActiveWithoutProjection
      evidence:
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/AssignmentIssuanceBasis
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
      starts_on: ix://agent-ix/ix-board/M12-ReservationCommitted
      expires_as: ix://agent-ix/ix-board/M12-ReservationElapsed
      duration_rule: ix://agent-ix/ix-board/FR-1572
      cancel_on: [ix://agent-ix/ix-board/M12-ReservationSettled]
---
# [M12-AssignmentOwnershipEpoch] M12 Assignment and ownership epoch

[Owning specification](FR-1572-assignment-ownership-epoch.md) records guard evidence, operating effects, migrations, and diagnostic rows that select no state advance. The numbered event IDs are provisional reference bindings until the shared catalogue and exact production authorities are approved. Each local candidate input lists its own wire and authority dependencies without claiming a catalogue allocation.

The Board creates Proposed from the exact original proposal qualified by M07. The durable proposal and its case bindings are sufficient for every eligible declared task kind. When there is an applicable ordered tracker-backed proposal, E071 projects the coordinator's original record with its real ticket list and can supply attributed evidence. The Board authority owns state changes and preserves the issuing authority of each input, including the original grant authority. Authorized Coordinator issuance binds at the protected commit. Native M29 may start the exact bound acknowledgment turn before E075. Protected work still requires its own current qualified adoption/activation or effect guards. Transfer restoration verifies the preserved prior state and custody guard before selecting its destination.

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
    Committed --> Adopted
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
| declaredbindingcurrent_established | Boolean | 1..1 | |
| catalogueprojectionapplicable_established | Boolean | 0..1 | |
| catalogueprojectionrecorded_established | Boolean | 1..1 | |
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
| exacthandoffoffer_established | Boolean | 1..1 | |
| exactnativeacknowledgement_established | Boolean | 1..1 | |
| originaluptakechain_established | Boolean | 1..1 | |
| issuancebasiscurrent_established | Boolean | 1..1 | |
| adoptioncurrent_established | Boolean | 1..1 | |
| adoptioncasemismatch_established | Boolean | 0..1 | |
| relayroute_established | Boolean | 1..1 | |
| exactrelayadoptionproof_established | Boolean | 1..1 | |
| memberactivationcurrent_established | Boolean | 1..1 | |
| returnedmemberclose_established | Boolean | 1..1 | |
| transferwhole_established | Boolean | 1..1 | |
| withdrawalcustody_established | Boolean | 1..1 | |
| partialofferwithdrawal_established | Boolean | 1..1 | |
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

Each typed transition lists exactly its outgoing events. E072, E073 and E074 each have mutually exclusive verified-applicable and verified-inapplicable arms on the original operation. An unknown comparison leaves the operation held before claims, grant spend or epoch change. The inapplicable arm still commits the authoritative result. Transfer emits E077 in both arms. E073 and E074 require actual ordered tracker ticket bindings that match their payloads. A standalone non-ticket case has a binding durable issuance available by original lookup without a ticket-order publication. E075 resolves the Assignment reference and bound case independently of E073 or E074 publication. No message can substitute for the active Board adoption receipt. For an out-of-order event, retain the original issued identity and raw source without authority. Reconcile against exact current provider readbacks and apply once when its source boundary qualifies. A replay cannot create a second observation, adoption, epoch or spend. M14 independently tracks any configured assignment-uptake obligation from original issuance. An absent parameter or unresolved clock does not block issuance, and a missed clock never reopens the issued order.

The properties are projections of positively qualified guards at one recorded revision. An unknown input remains unknown in the owning selector. The Boolean clause never converts it into a verified false or a permitted move.

The declared-binding predicate resolves each participating [Assignment](assignment.md) case binding and compares the exact pinned role identity and revision, task-kind identity and revision, case and case revision with the current owning evidence. It also checks role eligibility for that declared kind and the exact epoch where authority has been issued. Transfer checks both fenced predecessor scope and qualified successor bindings. This is one evidence rule for all declarations. No role name, rule order or list position can supply a substitute.

### CatalogueOutboxExact

Before choosing an arm, verify whether its catalogue projection is applicable from the exact inputs and unchanged payload definition. Compare those pins again in the owning protected write. Record one stable outbox identity exactly when its matching arm authorizes the projection. On inapplicability, persist the full authoritative result with that projection absent. An unresolved comparison cannot authorize either arm or prove this postcondition. Replay reads the original operation and publication decisions. E077 is the mandatory separate transfer disposition in both transfer arms.

```filament
self.catalogueprojectionrecorded_established = self.catalogueprojectionapplicable_established
```

### ReservationAdmittedWithProjection

All applicable reservation guards are true for the original proposal. For each plan-governed case, read the FR-098 evaluation for its exact case and governing plan revisions and evidence cut. A verified absent plan applicability requires the declared standalone or other source profile. The exact case bindings, approvals and provider custody are compared before any claim. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.reservationadmitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true
```

### ReservationAdmittedWithoutProjection

All applicable reservation guards are true for the original proposal. For each plan-governed case, read the FR-098 evaluation for its exact case and governing plan revisions and evidence cut. A verified absent plan applicability requires the declared standalone or other source profile. The exact case bindings, approvals and provider custody are compared before any claim. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.reservationadmitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false
```

### ReservationDefinitivelyDenied

An applicable false guard and no potentially applicable unknown guard authorize only the exact refusal result.

```filament
self.reservationdefinitivelydenied_established = true
```

### ReservationCommitAuthorizedWithProjection

The exact current reservation revision still holds all original exclusive claims and pins the same case binding coordinates as the proposal. The request matches its original lookup and bound case set. Verify each applicable M05 preparation receipt against the exact owning grant and held claim, original member, reservation, lookup and current revisions. Each receipt qualifies the original spend without posting it. Independently recheck the typed eligibility decision and compare its current plan and evidence fence in the joint commit. An open or unresolved applicable edge withholds new issuance and spends no grant. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.reservationcommitauthorized_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### ReservationCommitAuthorizedWithoutProjection

The exact current reservation revision still holds all original exclusive claims and pins the same case binding coordinates as the proposal. The request matches its original lookup and bound case set. Verify each applicable M05 preparation receipt against the exact owning grant and held claim, original member, reservation, lookup and current revisions. Each receipt qualifies the original spend without posting it. Independently recheck the typed eligibility decision and compare its current plan and evidence fence in the joint commit. An open or unresolved applicable edge withholds new issuance and spends no grant. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.reservationcommitauthorized_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### ReservationCommitProved

Durable readback by the original lookup proves one atomic Board write of the exact binding Coordinator issuance, case bindings, corresponding epochs, required M05 spends and stable outbox identities for applicable publications. Issuance authority takes effect at this commit; no recipient acknowledgment, offer reply or timer is required. A qualified ticket-order projection records E073. The original Assignment readback is available whether that projection applies or not. Replay returns the same result.

```filament
self.reservationcommitproved_established = true and self.catalogueprojectionrecorded_established = self.catalogueprojectionapplicable_established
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

The original authoritative issued binding declares the Relay-routed attempt. The exact original order and current expected recipient are bound to the Relay queue receipt.

```filament
self.exactqueued_established = true and self.relayroute_established = true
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

### ExactHandoffOffer

Only a real offered transfer in TransferPending can qualify E105. Independently resolve the original Relay Acted record/readback under FR-067 AC-10/11/13/14, issued by the verified recipient. Require the exact original send and delivered attempt, retained Delivered receipt, original explicit acceptance and acceptance time, operation/grant identity, permitted recipient session/scope at Acted and matching Send/Acted case, plan, assignment generation and issuing controller session/generation. Board's accepted label, free-text reply, E101 or transport receipt cannot replace that original proof. Missing, expired or unreadable retained Relay evidence is unknown, never synthesized as E105.

Separately resolve Board M21/FR-1584's original E076 offer by exact handoff ID/revision, intended recipient and transfer/case/member scope, plus the existing FR-1572 AssignmentIssuanceBasis. Both independent sources must match the current genuine offered transfer before new issuance. This is the original pre-issuance offer, not a demand for a successor that already exists or is adopted. An authentic Acted receipt for a different offer, stale recipient or wrong grant/controller does not qualify. Keep E105 Relay-owned and as original pre-issuance transfer evidence only: it cannot acknowledge a later issued Assignment, satisfy E333/E075 or issue a successor epoch. Direct orders require no E105. Exact historical replay returns the original disposition without new issuance or renewed authority.

```filament
self.exacthandoffoffer_established = true
```

### ExactNativeAcknowledgement

Read the original Runtime M29 E333 `assignment.taken_up`, with its exact `assignment`, `assignment_revision`, `recipient_seat`, `turn` and attributed `authentication`. Re-read the authoritative Board issued Assignment by exact original operation lookup. Compare Assignment ID and immutable issued revision, current role/task-kind pins, case/order/epoch binding and intended recipient. Independently resolve the current authenticated M27 seat, native session generation and provider generation where required.

Establish `originaluptakechain_established` from the E333 envelope's exact original E067 cause and the M26 protected ingress record for that opening. The readback must join the authenticated E067 native opening and its original occurrence to the exact protected assignment, immutable issued revision, case member, original protected native invocation identity and native attempt for the issued Assignment, native session and generation, and exact native turn. Match the E333 turn and occurrence to that opening. Verify the invocation identity and native attempt against the original assigned native input record. This M26 readback applies to both delivery routes independently of Relay, and is separate from the current M27 seat check. E067 is causal evidence read through M26, without a direct M12 subscription. Missing or conflicting original readback cannot qualify uptake or E075. A later opening, replay time, a current seat, E101 transport correlation, or an E105 offer response cannot supply that original chain. Exact replay retains the original identity, cause and occurrence. E333 qualification requires neither E075 nor Relay evidence.

```filament
self.exactnativeacknowledgement_established = true and self.originaluptakechain_established = true
```

### AdoptionRelayCurrent

Require the exact original Board-issued `relay_routed` delivery binding. Read the original Relay message and delivery attempt and independently verify required M20 E101 consumption for that exact Relay message, attempt, recipient, session, order and epoch. Requalify original M29 E333 using both the exact E067/M26 original ingress chain and the current M27 seat and generation checks under ExactNativeAcknowledgement. If the two provider facts name distinct turns, only independently verified original lineage between that Relay message and the protected native invocation for the same binding and authenticated recipient qualifies. Relay correlation does not replace the exact original native invocation, attempt or opening. Verify current declared scope, exact issuing route, and any permitted case successor before adoption.

```filament
self.adoptioncurrent_established = true and self.declaredbindingcurrent_established = true and self.issuancebasiscurrent_established = true and self.originaluptakechain_established = true and self.relayroute_established = true and self.exactrelayadoptionproof_established = true
```

### AdoptionNativeCurrent

Require independently verified `native_binding` in the original protected issued Assignment. Requalify original M29 E333 using both the exact E067/M26 original ingress chain and the current M27 seat and generation checks under ExactNativeAcknowledgement. No Relay delivery or consumption receipt is required. Missing or stale Relay evidence cannot turn a Relay-routed assignment into a native binding. Re-read the same case and declaration continuity, exact issuing route and epoch.

```filament
self.adoptioncurrent_established = true and self.declaredbindingcurrent_established = true and self.issuancebasiscurrent_established = true and self.originaluptakechain_established = true and self.relayroute_established = false
```

For both paths, verify any pre-issuance E105 solely as the immutable offered-transfer authority. A direct Coordinator issuance has no such receipt. For first Change adoption, original M06 E039 may qualify the Assigned successor of the pinned Ready revision. Verify the original move, both revisions and unchanged case, assignment, epoch, lane and declaration identities. Board commits the active receipt and E075 once, with no further claim or M05 spend.

### AdoptionRelayCaseMismatch

The otherwise qualified offered adoption fails the case revision comparison against the authoritative current case on the commit cut.

The AssignmentCaseBinding evidence is an independent current case-owner read. Its case identity, epoch and issued binding match the attempt. On a ticket route, the original E039 establishes the attempted predecessor of the comparison and the current M06 owner journal supplies the observed case revision and original. On a standalone route, the pinned task-kind owner supplies the watched current read. E039 is applicable only to a ticket binding. An otherwise qualified Relay successor with a newer committed case revision satisfies this clause using exact E101, E333 and E067 originals.

```filament
self.adoptioncurrent_established = false and self.adoptioncasemismatch_established = true and self.declaredbindingcurrent_established = true and self.issuancebasiscurrent_established = true and self.originaluptakechain_established = true and self.relayroute_established = true and self.exactrelayadoptionproof_established = true
```

### AdoptionNativeCaseMismatch

The otherwise qualified native adoption compares a different case revision under the same case-owner fence.

```filament
self.adoptioncurrent_established = false and self.adoptioncasemismatch_established = true and self.declaredbindingcurrent_established = true and self.issuancebasiscurrent_established = true and self.originaluptakechain_established = true and self.relayroute_established = false
```

### MemberActivationCurrent

A distinct qualification by the declared case owner after exact current E075 adoption verifies the binding, epoch, case and order revisions, actor generation and receipt. M06 supplies qualification for its own change cases. Verify predecessor settlement for ordered members where applicable. Historical E039 cannot establish this guard.

```filament
self.memberactivationcurrent_established = true and self.declaredbindingcurrent_established = true
```

### ReturnedMemberClose

Exact M12-MemberSettlementQualified reads the declared case owner's independently recorded disposition at the matching declaration and case revisions, assignment, order and current member epoch. Verify M49's original custody and effect dispositions. An attributable Change E049 may be cited as additional projection evidence for that kind; all kinds use the same exact settlement rule.

```filament
self.returnedmemberclose_established = true and self.declaredbindingcurrent_established = true
```

### TransferWholeWithProjection

Transfer custody is complete, the exact successor was verified, and no old member remains. Read the current direct Coordinator authority or earlier qualified E105 for the pinned offered transfer. Verify and compare each new member's FR-098 eligibility fence in the protected successor commit. No subsequent E333 or E075 is required before issuing the successor. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferwhole_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferWholeWithoutProjection

Transfer custody is complete, the exact successor was verified, and no old member remains. Read the current direct Coordinator authority or earlier qualified E105 for the pinned offered transfer. Verify and compare each new member's FR-098 eligibility fence in the protected successor commit. No subsequent E333 or E075 is required before issuing the successor. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferwhole_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### WithdrawalCustody

Original custody was either not applied or is settled with recorded preservation, including any provider side effects. Evidence covers every remaining member of this assignment.

```filament
self.withdrawalcustody_established = true and self.partialofferwithdrawal_established = false
```

### PartialOfferWithdrawal

The independently qualified Case and Custody readbacks cover the exact offered member, case revision, epoch, assignment and order named by the original E076 or its issued successor. At least one other member retains custody. Record original E078 for the withdrawn member and preserve all surviving custody and shared lane and slots.

```filament
self.withdrawalcustody_established = true and self.partialofferwithdrawal_established = true
```

### ReleaseCurrent

Exact M12-ReleaseQualified matches the original authoritative M49 release for this assignment, order revision and complete set of closed member epochs. Capacity observation E208 cannot provide this proof.

```filament
self.releasecurrent_established = true
```

### NewSessionVerified

Authoritative generation changed. Newly observed generation does not have inherited adoption proof.

```filament
self.newsessionverified_established = true
```

### AppendAdmittedWithProjection

All added ticket bindings, member claims, authority, eligibility, operation, scope and measurable capacity were verified together. Qualify each added plan-governed member with the same current typed eligibility decision and compare its plan and evidence fence in the joint commit. Require exact durable M05 preparations and compare both owners' pins in the joint write before emitting the applicable E074 ticket projection. Preserve existing claims and epochs. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.appendadmitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true
```

### AppendAdmittedWithoutProjection

All added ticket bindings, member claims, authority, eligibility, operation, scope and measurable capacity were verified together. Qualify each added plan-governed member with the same current typed eligibility decision and compare its plan and evidence fence in the joint commit. Require exact durable M05 preparations and compare both owners' pins in the joint write before emitting the applicable E074 ticket projection. Preserve existing claims and epochs. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.appendadmitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false
```

### TransferFenced

Verified current scoped transfer request and old authority fence have been recorded before replacement.

```filament
self.transferfenced_established = true and self.declaredbindingcurrent_established = true
```

### TransferPartialCommittedWithProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Committed. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialcommitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferPartialCommittedWithoutProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Committed. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialcommitted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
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

### TransferPartialDispatchPendingWithProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly DispatchPending. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialdispatchpending_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferPartialDispatchPendingWithoutProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly DispatchPending. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialdispatchpending_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### RestoreDispatchPending

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally DispatchPending.

```filament
self.restoredispatchpending_established = true
```

### TransferPartialDeliveredWithProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Delivered. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialdelivered_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferPartialDeliveredWithoutProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Delivered. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialdelivered_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### RestoreDelivered

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Delivered.

```filament
self.restoredelivered_established = true
```

### TransferPartialAdoptedWithProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Adopted. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialadopted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferPartialAdoptedWithoutProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Adopted. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialadopted_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### RestoreAdopted

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Adopted.

```filament
self.restoreadopted_established = true
```

### TransferPartialActiveWithProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Active. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified applicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialactive_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = true and self.issuancebasiscurrent_established = true
```

### TransferPartialActiveWithoutProjection

Complete verified transfer custody, an independently qualified successor, some original members retained, and the preserved prior state is exactly Active. Before issuing, verify the pinned direct Coordinator authority or the earlier exact E105 for this real offered transfer. Compare each new member's independently verified FR-098 eligibility fence in the protected successor commit. Neither route requires later E333 or E075 before successor issuance. This branch requires verified inapplicability of the catalogue projection on the same qualified evidence cut.

```filament
self.transferpartialactive_established = true and self.declaredbindingcurrent_established = true and self.catalogueprojectionapplicable_established = false and self.issuancebasiscurrent_established = true
```

### RestoreActive

No successor can apply or has applied, the original transfer fence is eligible for release, and the preserved prior state remains legally Active.

```filament
self.restoreactive_established = true
```

## Operations

### m12_t02

M12-T02 records the exact durable reservation of the bound cases. Record E072 in the outbox only for an exact reservation and grant that meet the catalogue declaration.

Pre: ReservationAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t02_no_projection

Use the same original authoritative operation and lookup as m12_t02. Persist the complete result and any mandatory E077; omit E072 because exact catalogue inapplicability was verified.

Pre: ReservationAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t03

M12-T03 records the qualified M12-ReservationRequested boundary for Proposed to Refused.  See the owning specification for input and effect details.

Pre: ReservationDefinitivelyDenied

### m12_t05

M12-T05 compares and commits the M12 reservation and M05 preparations in one authoritative Board transaction for the original lookup. The case bindings, epochs, required grant spends and publication records that match their existing catalogue shapes become durable together. Qualify presentation and publication from exact commit readback. An uncertain write stays Reserved and reconciles by the original lookup.

Pre: ReservationCommitAuthorizedWithProjection

Post: CatalogueOutboxExact

### m12_t05_no_projection

Use the same original authoritative operation and lookup as m12_t05. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: ReservationCommitAuthorizedWithoutProjection

Post: CatalogueOutboxExact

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

### m12_t14h

Retain the exact independently read Relay E105/FR-067 Acted evidence joined to Board M21's original E076/FR-1584 offer and FR-1572 issuance basis for this real offered transfer only. Board still independently verifies custody and pins the issuance basis before committing a successor. Exact replay returns the original proof/disposition without another issuance.

The focused [owner-join evidence](../../formal/Evidence-owner-join-checks.md) denies Board-only self-attestation and mismatched/unreadable original Relay/offer joins; it is bounded source evidence, not Relay implementation qualification.

Pre: ExactHandoffOffer

### m12_t14c

Retain independently qualified E333 for this exact issued binding. Its delivery/consumption record may still be in flight. Keep Committed.

Pre: ExactNativeAcknowledgement

### m12_t14p

Retain independently qualified E333 for this exact issued binding. Do not synthesize receipt E098 or consumption E101. Keep DispatchPending.

Pre: ExactNativeAcknowledgement

### m12_t14d

Retain independently qualified E333 for this exact issued binding. Preserve its original event identity on replay. Keep Delivered while any adoption evidence remains unresolved.

Pre: ExactNativeAcknowledgement

### m12_t15r

Read back the original Relay delivery and required E101 consumption for the pinned Relay route, separately from exact E333 and current Board scope. Commit one E075 and the original active receipt together.

Pre: AdoptionRelayCurrent

### m12_t15n

Read back the issued non-Relay binding and independently prove the exact bound E333, current native and case scopes, without a transport prerequisite. Commit one E075 and the original active receipt together.

Pre: AdoptionNativeCurrent

### m12_t15r_refused

Qualify the exact offered successor and all applicable adoption evidence before comparing the attempted case revision to the current read from the case owner. A qualified mismatch under the Board commit fence records M12-AdoptionCompareRefused once. Committed and Delivered retain their state and custody. A stale write rereads and classifies the current evidence.

Pre: AdoptionRelayCaseMismatch

### m12_t15n_refused

Compare the offered native binding under the same case-owner rule. Commit the original refusal with Committed unchanged.

Pre: AdoptionNativeCaseMismatch

### m12_t17

M12-T17 records the qualified M12-MemberActivationQualified boundary for Adopted to Active.  See the owning specification for input and effect details.

Pre: MemberActivationCurrent

### m12_t21

M12-T21 records the qualified M12-MemberActivationQualified boundary for Active to Active.  See the owning specification for input and effect details.

Pre: MemberActivationCurrent

### m12_t22

Read the exact M12-MemberSettlementQualified receipt and close just the matching member epoch. Preserve other members and all original disposition evidence.

Pre: ReturnedMemberClose

### m12_t25

M12-T25 records the qualified M12-TransferSettlement boundary for TransferPending to Superseded.  See the owning specification for input and effect details.

Pre: TransferWholeWithProjection

Post: CatalogueOutboxExact

### m12_t25_no_projection

Use the same original authoritative operation and lookup as m12_t25. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferWholeWithoutProjection

Post: CatalogueOutboxExact

### m12_t30

M12-T30 records the qualified M12-WithdrawalRequested boundary for Active to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t29c_partial_offer

Withdraw the exact offered member while retaining Committed and every surviving member and shared claim.

Pre: PartialOfferWithdrawal

### m12_t29p_partial_offer

Withdraw the exact offered member while retaining DispatchPending and every surviving member and shared claim.

Pre: PartialOfferWithdrawal

### m12_t29d_partial_offer

Withdraw the exact offered member while retaining Delivered and every surviving member and shared claim.

Pre: PartialOfferWithdrawal

### m12_t29a_partial_offer

Withdraw the exact offered member while retaining Adopted and every surviving member and shared claim.

Pre: PartialOfferWithdrawal

### m12_t30_partial_offer

Withdraw the exact offered member while retaining Active and every surviving member and shared claim.

Pre: PartialOfferWithdrawal

### m12_t32

Project the original M49 release after verifying the full closed member epoch set. No capacity fact, new claim or provider effect follows from this projection.

Pre: ReleaseCurrent

### m12_t34a

M12-T34A records the qualified E116 boundary for Adopted to Adopted.  See the owning specification for input and effect details.

Pre: NewSessionVerified

### m12_t34c

M12-T34C records the qualified E116 boundary for Active to Active.  See the owning specification for input and effect details.

Pre: NewSessionVerified

### m12_t19c

M12-T19C records the qualified M12-AppendRequested boundary for Committed to Committed.  See the owning specification for input and effect details.

Pre: AppendAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t19c_no_projection

Use the same original authoritative operation and lookup as m12_t19c. Persist the complete result and any mandatory E077; omit E074 because exact catalogue inapplicability was verified.

Pre: AppendAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t23c

M12-T23C records the qualified E076 boundary for Committed to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24c

M12-T24C records the qualified M12-TransferSettlement boundary for TransferPending to Committed.  See the owning specification for input and effect details.

Pre: TransferPartialCommittedWithProjection

Post: CatalogueOutboxExact

### m12_t24c_no_projection

Use the same original authoritative operation and lookup as m12_t24c. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferPartialCommittedWithoutProjection

Post: CatalogueOutboxExact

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

Pre: AppendAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t19p_no_projection

Use the same original authoritative operation and lookup as m12_t19p. Persist the complete result and any mandatory E077; omit E074 because exact catalogue inapplicability was verified.

Pre: AppendAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t23p

M12-T23P records the qualified E076 boundary for DispatchPending to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24p

M12-T24P records the qualified M12-TransferSettlement boundary for TransferPending to DispatchPending.  See the owning specification for input and effect details.

Pre: TransferPartialDispatchPendingWithProjection

Post: CatalogueOutboxExact

### m12_t24p_no_projection

Use the same original authoritative operation and lookup as m12_t24p. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferPartialDispatchPendingWithoutProjection

Post: CatalogueOutboxExact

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

Pre: AppendAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t19d_no_projection

Use the same original authoritative operation and lookup as m12_t19d. Persist the complete result and any mandatory E077; omit E074 because exact catalogue inapplicability was verified.

Pre: AppendAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t23d

M12-T23D records the qualified E076 boundary for Delivered to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24d

M12-T24D records the qualified M12-TransferSettlement boundary for TransferPending to Delivered.  See the owning specification for input and effect details.

Pre: TransferPartialDeliveredWithProjection

Post: CatalogueOutboxExact

### m12_t24d_no_projection

Use the same original authoritative operation and lookup as m12_t24d. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferPartialDeliveredWithoutProjection

Post: CatalogueOutboxExact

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

Pre: AppendAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t19a_no_projection

Use the same original authoritative operation and lookup as m12_t19a. Persist the complete result and any mandatory E077; omit E074 because exact catalogue inapplicability was verified.

Pre: AppendAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t23a

M12-T23A records the qualified E076 boundary for Adopted to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24a

M12-T24A records the qualified M12-TransferSettlement boundary for TransferPending to Adopted.  See the owning specification for input and effect details.

Pre: TransferPartialAdoptedWithProjection

Post: CatalogueOutboxExact

### m12_t24a_no_projection

Use the same original authoritative operation and lookup as m12_t24a. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferPartialAdoptedWithoutProjection

Post: CatalogueOutboxExact

### m12_t27a

M12-T27A records the qualified M12-TransferCancellationRequested boundary for TransferPending to Adopted.  See the owning specification for input and effect details.

Pre: RestoreAdopted

### m12_t29a

M12-T29A records the qualified M12-WithdrawalRequested boundary for Adopted to Cancelled.  See the owning specification for input and effect details.

Pre: WithdrawalCustody

### m12_t19v

M12-T19V records the qualified M12-AppendRequested boundary for Active to Active.  See the owning specification for input and effect details.

Pre: AppendAdmittedWithProjection

Post: CatalogueOutboxExact

### m12_t19v_no_projection

Use the same original authoritative operation and lookup as m12_t19v. Persist the complete result and any mandatory E077; omit E074 because exact catalogue inapplicability was verified.

Pre: AppendAdmittedWithoutProjection

Post: CatalogueOutboxExact

### m12_t23v

M12-T23V records the qualified E076 boundary for Active to TransferPending.  See the owning specification for input and effect details.

Pre: TransferFenced

### m12_t24v

M12-T24V records the qualified M12-TransferSettlement boundary for TransferPending to Active.  See the owning specification for input and effect details.

Pre: TransferPartialActiveWithProjection

Post: CatalogueOutboxExact

### m12_t24v_no_projection

Use the same original authoritative operation and lookup as m12_t24v. Persist the complete result and any mandatory E077; omit E073 because exact catalogue inapplicability was verified.

Pre: TransferPartialActiveWithoutProjection

Post: CatalogueOutboxExact

### m12_t27v

M12-T27V records the qualified M12-TransferCancellationRequested boundary for TransferPending to Active.  See the owning specification for input and effect details.

Pre: RestoreActive

## Delivery eligibility at issuance

The authoritative assignment record retains the exact eligibility readback for each plan-backed member, including evaluated case revision, plan revision, evidence cut and edge decisions. Proposed reservation and E073 issuance and E074 append verify all applicable edges before claiming or spending respectively. T24/T25 and their projection-absent arms compare each newly bound successor member's current typed eligibility decision, exact governing plan revision and evidence cut in the same protected issuance, epoch and grant commit. An open, changed or unresolved fence admits no new binding. The old assignment still reconciles its original custody and effects through its existing settlement path. A replay or native uptake reads the original binding and preserves that decision without rerunning issuance. For the E039 ticket projection, M06 independently applies G06-start. Role and task kind remain declared data; proof that the owning profile has no plan dependency is required before using that route.

## States

| State | Description |
|---|---|
| Proposed | Current declared case proposal without an ownership claim |
| Reserved | Exclusive proposal claims await exact settlement |
| Committed | A durable case assignment exists without delivery |
| DispatchPending | Exact message awaits transport evidence |
| Delivered | Transport proof exists and adoption remains to be proved |
| Adopted | Board verified current native uptake and recorded E075. The first case need not be active |
| Active | One or more member cases have activated under exact epochs |
| TransferPending | Named old epochs are fenced until verified disposition |
| Released | Member epochs and custody settled under M49 |
| Superseded | All affected member authorities replaced by verified successor epochs |
| Refused | Definitively refused proposal with no claim |
| Cancelled | Qualified withdrawal settled the assignment |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Reserved | m12_t02 | ReservationAdmittedWithProjection | |
| Proposed | Reserved | m12_t02_no_projection | ReservationAdmittedWithoutProjection | |
| Proposed | Refused | m12_t03 | ReservationDefinitivelyDenied | |
| Reserved | Committed | m12_t05 | ReservationCommitAuthorizedWithProjection | |
| Reserved | Committed | m12_t05_no_projection | ReservationCommitAuthorizedWithoutProjection | |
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
| TransferPending | TransferPending | m12_t14h | ExactHandoffOffer | |
| Committed | Committed | m12_t14c | ExactNativeAcknowledgement | |
| DispatchPending | DispatchPending | m12_t14p | ExactNativeAcknowledgement | |
| Delivered | Delivered | m12_t14d | ExactNativeAcknowledgement | |
| Delivered | Adopted | m12_t15r | AdoptionRelayCurrent | |
| Committed | Adopted | m12_t15n | AdoptionNativeCurrent | |
| Delivered | Delivered | m12_t15r_refused | AdoptionRelayCaseMismatch | |
| Committed | Committed | m12_t15n_refused | AdoptionNativeCaseMismatch | |
| Adopted | Active | m12_t17 | MemberActivationCurrent | |
| Active | Active | m12_t21 | MemberActivationCurrent | |
| Active | Active | m12_t22 | ReturnedMemberClose | |
| TransferPending | Superseded | m12_t25 | TransferWholeWithProjection | |
| TransferPending | Superseded | m12_t25_no_projection | TransferWholeWithoutProjection | |
| Active | Cancelled | m12_t30 | WithdrawalCustody | |
| Committed | Committed | m12_t29c_partial_offer | PartialOfferWithdrawal | |
| DispatchPending | DispatchPending | m12_t29p_partial_offer | PartialOfferWithdrawal | |
| Delivered | Delivered | m12_t29d_partial_offer | PartialOfferWithdrawal | |
| Adopted | Adopted | m12_t29a_partial_offer | PartialOfferWithdrawal | |
| Active | Active | m12_t30_partial_offer | PartialOfferWithdrawal | |
| Active | Released | m12_t32 | ReleaseCurrent | |
| Adopted | Adopted | m12_t34a | NewSessionVerified | |
| Active | Active | m12_t34c | NewSessionVerified | |
| Committed | Committed | m12_t19c | AppendAdmittedWithProjection | |
| Committed | Committed | m12_t19c_no_projection | AppendAdmittedWithoutProjection | |
| Committed | TransferPending | m12_t23c | TransferFenced | |
| TransferPending | Committed | m12_t24c | TransferPartialCommittedWithProjection | |
| TransferPending | Committed | m12_t24c_no_projection | TransferPartialCommittedWithoutProjection | |
| TransferPending | Committed | m12_t27c | RestoreCommitted | |
| Committed | Superseded | m12_t28c | WholeSupersession | |
| Committed | Cancelled | m12_t29c | WithdrawalCustody | |
| DispatchPending | DispatchPending | m12_t19p | AppendAdmittedWithProjection | |
| DispatchPending | DispatchPending | m12_t19p_no_projection | AppendAdmittedWithoutProjection | |
| DispatchPending | TransferPending | m12_t23p | TransferFenced | |
| TransferPending | DispatchPending | m12_t24p | TransferPartialDispatchPendingWithProjection | |
| TransferPending | DispatchPending | m12_t24p_no_projection | TransferPartialDispatchPendingWithoutProjection | |
| TransferPending | DispatchPending | m12_t27p | RestoreDispatchPending | |
| DispatchPending | Superseded | m12_t28p | WholeSupersession | |
| DispatchPending | Cancelled | m12_t29p | WithdrawalCustody | |
| Delivered | Delivered | m12_t19d | AppendAdmittedWithProjection | |
| Delivered | Delivered | m12_t19d_no_projection | AppendAdmittedWithoutProjection | |
| Delivered | TransferPending | m12_t23d | TransferFenced | |
| TransferPending | Delivered | m12_t24d | TransferPartialDeliveredWithProjection | |
| TransferPending | Delivered | m12_t24d_no_projection | TransferPartialDeliveredWithoutProjection | |
| TransferPending | Delivered | m12_t27d | RestoreDelivered | |
| Delivered | Superseded | m12_t28d | WholeSupersession | |
| Delivered | Cancelled | m12_t29d | WithdrawalCustody | |
| Adopted | Adopted | m12_t19a | AppendAdmittedWithProjection | |
| Adopted | Adopted | m12_t19a_no_projection | AppendAdmittedWithoutProjection | |
| Adopted | TransferPending | m12_t23a | TransferFenced | |
| TransferPending | Adopted | m12_t24a | TransferPartialAdoptedWithProjection | |
| TransferPending | Adopted | m12_t24a_no_projection | TransferPartialAdoptedWithoutProjection | |
| TransferPending | Adopted | m12_t27a | RestoreAdopted | |
| Adopted | Cancelled | m12_t29a | WithdrawalCustody | |
| Active | Active | m12_t19v | AppendAdmittedWithProjection | |
| Active | Active | m12_t19v_no_projection | AppendAdmittedWithoutProjection | |
| Active | TransferPending | m12_t23v | TransferFenced | |
| TransferPending | Active | m12_t24v | TransferPartialActiveWithProjection | |
| TransferPending | Active | m12_t24v_no_projection | TransferPartialActiveWithoutProjection | |
| TransferPending | Active | m12_t27v | RestoreActive | |
