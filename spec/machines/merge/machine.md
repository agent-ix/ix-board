---
id: M47
title: "Merge authorization and execution"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E004
  - type: consumes
    target: ix://agent-ix/dev-team/E005
  - type: consumes
    target: ix://agent-ix/dev-team/E006
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/ix-board/E041
  - type: consumes
    target: ix://agent-ix/ix-board/E043
  - type: consumes
    target: ix://agent-ix/ix-build/E165
  - type: consumes
    target: ix://agent-ix/ix-board/E185
  - type: consumes
    target: ix://agent-ix/ix-board/E186
  - type: consumes
    target: ix://agent-ix/ix-board/E187
  - type: consumes
    target: ix://agent-ix/ix-board/E188
  - type: consumes
    target: ix://agent-ix/ix-board/E191
  - type: consumes
    target: ix://agent-ix/ix-board/E195
  - type: consumes
    target: ix://agent-ix/ix-board/E196
  - type: consumes
    target: ix://agent-ix/ix-board/E197
  - type: consumes
    target: ix://agent-ix/ix-board/E198
  - type: consumes
    target: ix://agent-ix/ix-board/E199
  - type: consumes
    target: ix://agent-ix/ix-board/E200
  - type: consumes
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/ix-board/E422
  - type: consumes
    target: ix://agent-ix/ix-board/E423
  - type: consumes
    target: ix://agent-ix/ix-board/E424
  - type: raises
    target: ix://agent-ix/ix-board/E197
  - type: raises
    target: ix://agent-ix/ix-board/E198
  - type: raises
    target: ix://agent-ix/ix-board/E199
  - type: raises
    target: ix://agent-ix/ix-board/E422
  - type: raises
    target: ix://agent-ix/ix-board/E423
  - type: raises
    target: ix://agent-ix/ix-board/E424
  - type: consumes
    target: ix://agent-ix/ix-board/M47-MergeSourceReadback
  - type: consumes
    target: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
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
  subject: ix://agent-ix/ix-board/M47
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Candidate
  terminal_states: [Confirmed, Refused, Superseded, Reconciled]
  actors:
    - id: request_authority
      authority: ix://agent-ix/ix-board/M47
    - id: merge_controller
      authority: ix://agent-ix/ix-board/M47
    - id: authorization_clock
      authority: ix://agent-ix/ix-board/M47
    - id: effect_store
      authority: ix://agent-ix/ix-board/M31
    - id: provider_adapter
      authority: ix://agent-ix/ix-board/M31
    - id: github_observer
      authority: ix://agent-ix/ix-board/M43
    - id: result_reconciler
      authority: ix://agent-ix/ix-board/M31
    - id: case_authority
      authority: ix://agent-ix/ix-board/M06
    - id: runtime_owner
      authority: ix://agent-ix/ix-runtime/M26
    - id: proof_owner
      authority: ix://agent-ix/quoin/M70
    - id: test_owner
      authority: ix://agent-ix/ix-build/M36
  transitions:
    - id: M47-T001
      operation: m47_t001
      event: ix://agent-ix/ix-board/E197
      actor: request_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T002
      operation: m47_t002
      event: ix://agent-ix/ix-board/E198
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-AuthorizationClockArmed, ix://agent-ix/ix-board/M47-MergeDutyArmed]
    - id: M47-T003
      operation: m47_t003
      event: ix://agent-ix/ix-board/E422
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T004
      operation: m47_t004
      event: ix://agent-ix/ix-board/E422
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T005
      operation: m47_t005
      event: ix://agent-ix/ix-board/E197
      actor: request_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T013
      operation: m47_t013
      event: ix://agent-ix/dev-team/E004
      actor: effect_store
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T016
      operation: m47_t016
      event: ix://agent-ix/ix-board/E199
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: [ix://agent-ix/ix-board/M47-ConditionalMergeEffect]
      emitted_events: []
    - id: M47-T017
      operation: m47_t017
      event: ix://agent-ix/ix-board/E199
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T018
      operation: m47_t018
      event: ix://agent-ix/dev-team/E005
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T020
      operation: m47_t020
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T021
      operation: m47_t021
      event: ix://agent-ix/dev-team/E006
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T022
      operation: m47_t022
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T024
      operation: m47_t024
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T025
      operation: m47_t025
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T026
      operation: m47_t026
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T027
      operation: m47_t027
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T028
      operation: m47_t028
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T029
      operation: m47_t029
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T030
      operation: m47_t030
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E424]
    - id: M47-T031
      operation: m47_t031
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E424]
    - id: M47-T032
      operation: m47_t032
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E424]
    - id: M47-T033
      operation: m47_t033
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E424, ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T034
      operation: m47_t034
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E424, ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T061
      operation: m47_t061
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T063
      operation: m47_t063
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T064
      operation: m47_t064
      event: ix://agent-ix/ix-build/E165
      actor: test_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T065
      operation: m47_t065
      event: ix://agent-ix/ix-board/E188
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T066
      operation: m47_t066
      event: ix://agent-ix/ix-board/E191
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T067
      operation: m47_t067
      event: ix://agent-ix/ix-board/E195
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T070
      operation: m47_t070
      event: ix://agent-ix/ix-board/E423
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T071
      operation: m47_t071
      event: ix://agent-ix/ix-board/E423
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T072
      operation: m47_t072
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T073
      operation: m47_t073
      event: ix://agent-ix/ix-board/E187
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T074
      operation: m47_t074
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T075
      operation: m47_t075
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T076
      operation: m47_t076
      event: ix://agent-ix/ix-board/E196
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T077
      operation: m47_t077
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T078
      operation: m47_t078
      event: ix://agent-ix/ix-board/E187
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T079
      operation: m47_t079
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T080
      operation: m47_t080
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T081
      operation: m47_t081
      event: ix://agent-ix/ix-board/E196
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T082
      operation: m47_t082
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T083
      operation: m47_t083
      event: ix://agent-ix/ix-board/E187
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T084
      operation: m47_t084
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T085
      operation: m47_t085
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T086
      operation: m47_t086
      event: ix://agent-ix/ix-board/E196
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T087
      operation: m47_t087
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T088
      operation: m47_t088
      event: ix://agent-ix/ix-board/E187
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T089
      operation: m47_t089
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T090
      operation: m47_t090
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T091
      operation: m47_t091
      event: ix://agent-ix/ix-board/E196
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T092
      operation: m47_t092
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T093
      operation: m47_t093
      event: ix://agent-ix/ix-board/E187
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T094
      operation: m47_t094
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T095
      operation: m47_t095
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T096
      operation: m47_t096
      event: ix://agent-ix/ix-board/E196
      actor: merge_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T097
      operation: m47_t097
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T098
      operation: m47_t098
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T099
      operation: m47_t099
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T100
      operation: m47_t100
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T101
      operation: m47_t101
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T102
      operation: m47_t102
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: case_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T103
      operation: m47_t103
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T104
      operation: m47_t104
      event: ix://agent-ix/dev-team/E006
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T105
      operation: m47_t105
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: runtime_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T106
      operation: m47_t106
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: runtime_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T107
      operation: m47_t107
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: runtime_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T108
      operation: m47_t108
      event: ix://agent-ix/ix-board/M47-MergeSourceReadback
      actor: runtime_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T130
      operation: m47_t130
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T131
      operation: m47_t131
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T132
      operation: m47_t132
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M47-T133
      operation: m47_t133
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T134
      operation: m47_t134
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T150
      operation: m47_t150
      event: ix://agent-ix/dev-team/E006
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T151
      operation: m47_t151
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T152
      operation: m47_t152
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T153
      operation: m47_t153
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T154
      operation: m47_t154
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T155
      operation: m47_t155
      event: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
      actor: authorization_clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E423, ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T156
      operation: m47_t156
      event: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
      actor: authorization_clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E423, ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T157
      operation: m47_t157
      event: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
      actor: authorization_clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T158
      operation: m47_t158
      event: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
      actor: authorization_clock
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T160
      operation: m47_t160
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T161
      operation: m47_t161
      event: ix://agent-ix/ix-board/E201
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T162
      operation: m47_t162
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T163
      operation: m47_t163
      event: ix://agent-ix/ix-board/E200
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
    - id: M47-T164
      operation: m47_t164
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T165
      operation: m47_t165
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: M47-T166
      operation: m47_t166
      event: ix://agent-ix/dev-team/E009
      actor: result_reconciler
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M47-ReconciliationArmed]
  guards:
    - clause: GateT001
      evidence:
        - fact: ix://agent-ix/ix-board/E197
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT002
      evidence:
        - fact: ix://agent-ix/ix-board/E198
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M12
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M44
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-build/M36
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/quoin/M70
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/quoin/M76
      on_unknown: wait-for-evidence
    - clause: GateT003
      evidence:
        - fact: ix://agent-ix/ix-board/E422
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT004
      evidence:
        - fact: ix://agent-ix/ix-board/E422
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT005
      evidence:
        - fact: ix://agent-ix/ix-board/E197
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT013
      evidence:
        - fact: ix://agent-ix/dev-team/E004
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT016
      evidence:
        - fact: ix://agent-ix/ix-board/E199
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M12
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M44
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-build/M36
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/quoin/M70
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/quoin/M76
        - fact: ix://agent-ix/ix-board/M47-ConditionalMergeEffect
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT017
      evidence:
        - fact: ix://agent-ix/ix-board/E199
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT018
      evidence:
        - fact: ix://agent-ix/dev-team/E005
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT020
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT021
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT022
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT024
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT025
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT026
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT027
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT028
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT029
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT030
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT031
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT032
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT033
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT034
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT061
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT063
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E045
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT064
      evidence:
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/ix-build/M36
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-build/M36
      on_unknown: wait-for-evidence
    - clause: GateT065
      evidence:
        - fact: ix://agent-ix/ix-board/E188
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT066
      evidence:
        - fact: ix://agent-ix/ix-board/E191
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT067
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT070
      evidence:
        - fact: ix://agent-ix/ix-board/E423
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT071
      evidence:
        - fact: ix://agent-ix/ix-board/E423
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT072
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT073
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT074
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT075
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT076
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT077
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT078
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT079
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT080
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT081
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT082
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT083
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT084
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT085
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT086
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT087
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT088
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT089
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT090
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT091
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT092
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT093
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT094
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT095
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT096
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M47
      on_unknown: wait-for-evidence
    - clause: GateT097
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT098
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT099
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT100
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT101
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT102
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: GateT103
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT104
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT105
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: GateT106
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: GateT107
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: GateT108
      evidence:
        - fact: ix://agent-ix/ix-board/M47-MergeSourceReadback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: GateT130
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT131
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT132
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT133
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT134
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT150
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT151
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT152
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT153
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT154
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT155
      evidence:
        - fact: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT156
      evidence:
        - fact: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT157
      evidence:
        - fact: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT158
      evidence:
        - fact: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
          authority: ix://agent-ix/ix-board/M47
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT160
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT161
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT162
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT163
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT164
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT165
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT166
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M47-MergeGuardEvidence
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
  clocks:
    - id: merge_intent_expiry
      authority: ix://agent-ix/ix-board/M47
      starts_on: ix://agent-ix/ix-board/M47-AuthorizationClockArmed
      expires_as: ix://agent-ix/ix-board/M47-IntentExpiryElapsed
      duration_rule: ix://agent-ix/ix-board/M47-MergeClockPolicy
      cancel_on: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: merge_duty_due
      authority: ix://agent-ix/ix-board/M14
      starts_on: ix://agent-ix/ix-board/M47-MergeDutyArmed
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M47-MergeClockPolicy
      cancel_on: [ix://agent-ix/ix-board/M47-MergeClockSettled]
    - id: merge_custody_due
      authority: ix://agent-ix/ix-board/M31
      starts_on: ix://agent-ix/ix-board/M47-ReconciliationArmed
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M47-MergeClockPolicy
      cancel_on: [ix://agent-ix/ix-board/M47-MergeClockSettled]
---
# [M47] Merge authorization and execution

Design ticket SWM-1613. This state machine applies FR-020 to one immutable subject. Its transitions are normalized from the corresponding source table in machines/5.6-review-merge-closure.md.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| fact_t001 | Boolean | 1..1 | |
| fact_t002 | Boolean | 1..1 | |
| fact_t003 | Boolean | 1..1 | |
| fact_t004 | Boolean | 1..1 | |
| fact_t005 | Boolean | 1..1 | |
| fact_t013 | Boolean | 1..1 | |
| fact_t016 | Boolean | 1..1 | |
| fact_t017 | Boolean | 1..1 | |
| fact_t018 | Boolean | 1..1 | |
| fact_t020 | Boolean | 1..1 | |
| fact_t021 | Boolean | 1..1 | |
| fact_t022 | Boolean | 1..1 | |
| fact_t024 | Boolean | 1..1 | |
| fact_t025 | Boolean | 1..1 | |
| fact_t026 | Boolean | 1..1 | |
| fact_t027 | Boolean | 1..1 | |
| fact_t028 | Boolean | 1..1 | |
| fact_t029 | Boolean | 1..1 | |
| fact_t030 | Boolean | 1..1 | |
| fact_t031 | Boolean | 1..1 | |
| fact_t032 | Boolean | 1..1 | |
| fact_t033 | Boolean | 1..1 | |
| fact_t034 | Boolean | 1..1 | |
| fact_t061 | Boolean | 1..1 | |
| fact_t063 | Boolean | 1..1 | |
| fact_t064 | Boolean | 1..1 | |
| fact_t065 | Boolean | 1..1 | |
| fact_t066 | Boolean | 1..1 | |
| fact_t067 | Boolean | 1..1 | |
| fact_t070 | Boolean | 1..1 | |
| fact_t071 | Boolean | 1..1 | |
| fact_t072 | Boolean | 1..1 | |
| fact_t073 | Boolean | 1..1 | |
| fact_t074 | Boolean | 1..1 | |
| fact_t075 | Boolean | 1..1 | |
| fact_t076 | Boolean | 1..1 | |
| fact_t077 | Boolean | 1..1 | |
| fact_t078 | Boolean | 1..1 | |
| fact_t079 | Boolean | 1..1 | |
| fact_t080 | Boolean | 1..1 | |
| fact_t081 | Boolean | 1..1 | |
| fact_t082 | Boolean | 1..1 | |
| fact_t083 | Boolean | 1..1 | |
| fact_t084 | Boolean | 1..1 | |
| fact_t085 | Boolean | 1..1 | |
| fact_t086 | Boolean | 1..1 | |
| fact_t087 | Boolean | 1..1 | |
| fact_t088 | Boolean | 1..1 | |
| fact_t089 | Boolean | 1..1 | |
| fact_t090 | Boolean | 1..1 | |
| fact_t091 | Boolean | 1..1 | |
| fact_t092 | Boolean | 1..1 | |
| fact_t093 | Boolean | 1..1 | |
| fact_t094 | Boolean | 1..1 | |
| fact_t095 | Boolean | 1..1 | |
| fact_t096 | Boolean | 1..1 | |
| fact_t097 | Boolean | 1..1 | |
| fact_t098 | Boolean | 1..1 | |
| fact_t099 | Boolean | 1..1 | |
| fact_t100 | Boolean | 1..1 | |
| fact_t101 | Boolean | 1..1 | |
| fact_t102 | Boolean | 1..1 | |
| fact_t103 | Boolean | 1..1 | |
| fact_t104 | Boolean | 1..1 | |
| fact_t105 | Boolean | 1..1 | |
| fact_t106 | Boolean | 1..1 | |
| fact_t107 | Boolean | 1..1 | |
| fact_t108 | Boolean | 1..1 | |
| fact_t130 | Boolean | 1..1 | |
| fact_t131 | Boolean | 1..1 | |
| fact_t132 | Boolean | 1..1 | |
| fact_t133 | Boolean | 1..1 | |
| fact_t134 | Boolean | 1..1 | |
| fact_t150 | Boolean | 1..1 | |
| fact_t151 | Boolean | 1..1 | |
| fact_t152 | Boolean | 1..1 | |
| fact_t153 | Boolean | 1..1 | |
| fact_t154 | Boolean | 1..1 | |
| fact_t155 | Boolean | 1..1 | |
| fact_t156 | Boolean | 1..1 | |
| fact_t157 | Boolean | 1..1 | |
| fact_t158 | Boolean | 1..1 | |
| fact_t160 | Boolean | 1..1 | |
| fact_t161 | Boolean | 1..1 | |
| fact_t162 | Boolean | 1..1 | |
| fact_t163 | Boolean | 1..1 | |
| fact_t164 | Boolean | 1..1 | |
| fact_t165 | Boolean | 1..1 | |
| fact_t166 | Boolean | 1..1 | |

## Invariants

### GateT001

```filament
self.fact_t001 = true
```

### GateT002

```filament
self.fact_t002 = true
```

### GateT003

```filament
self.fact_t003 = true
```

### GateT004

```filament
self.fact_t004 = true
```

### GateT005

```filament
self.fact_t005 = true
```

### GateT013

```filament
self.fact_t013 = true
```

### GateT016

```filament
self.fact_t016 = true
```

### GateT017

```filament
self.fact_t017 = true
```

### GateT018

```filament
self.fact_t018 = true
```

### GateT020

```filament
self.fact_t020 = true
```

### GateT021

```filament
self.fact_t021 = true
```

### GateT022

```filament
self.fact_t022 = true
```

### GateT024

```filament
self.fact_t024 = true
```

### GateT025

```filament
self.fact_t025 = true
```

### GateT026

```filament
self.fact_t026 = true
```

### GateT027

```filament
self.fact_t027 = true
```

### GateT028

```filament
self.fact_t028 = true
```

### GateT029

```filament
self.fact_t029 = true
```

### GateT030

```filament
self.fact_t030 = true
```

### GateT031

```filament
self.fact_t031 = true
```

### GateT032

```filament
self.fact_t032 = true
```

### GateT033

```filament
self.fact_t033 = true
```

### GateT034

```filament
self.fact_t034 = true
```

### GateT061

```filament
self.fact_t061 = true
```

### GateT063

```filament
self.fact_t063 = true
```

### GateT064

```filament
self.fact_t064 = true
```

### GateT065

```filament
self.fact_t065 = true
```

### GateT066

```filament
self.fact_t066 = true
```

### GateT067

```filament
self.fact_t067 = true
```

### GateT070

```filament
self.fact_t070 = true
```

### GateT071

```filament
self.fact_t071 = true
```

### GateT072

```filament
self.fact_t072 = true
```

### GateT073

```filament
self.fact_t073 = true
```

### GateT074

```filament
self.fact_t074 = true
```

### GateT075

```filament
self.fact_t075 = true
```

### GateT076

```filament
self.fact_t076 = true
```

### GateT077

```filament
self.fact_t077 = true
```

### GateT078

```filament
self.fact_t078 = true
```

### GateT079

```filament
self.fact_t079 = true
```

### GateT080

```filament
self.fact_t080 = true
```

### GateT081

```filament
self.fact_t081 = true
```

### GateT082

```filament
self.fact_t082 = true
```

### GateT083

```filament
self.fact_t083 = true
```

### GateT084

```filament
self.fact_t084 = true
```

### GateT085

```filament
self.fact_t085 = true
```

### GateT086

```filament
self.fact_t086 = true
```

### GateT087

```filament
self.fact_t087 = true
```

### GateT088

```filament
self.fact_t088 = true
```

### GateT089

```filament
self.fact_t089 = true
```

### GateT090

```filament
self.fact_t090 = true
```

### GateT091

```filament
self.fact_t091 = true
```

### GateT092

```filament
self.fact_t092 = true
```

### GateT093

```filament
self.fact_t093 = true
```

### GateT094

```filament
self.fact_t094 = true
```

### GateT095

```filament
self.fact_t095 = true
```

### GateT096

```filament
self.fact_t096 = true
```

### GateT097

```filament
self.fact_t097 = true
```

### GateT098

```filament
self.fact_t098 = true
```

### GateT099

```filament
self.fact_t099 = true
```

### GateT100

```filament
self.fact_t100 = true
```

### GateT101

```filament
self.fact_t101 = true
```

### GateT102

```filament
self.fact_t102 = true
```

### GateT103

```filament
self.fact_t103 = true
```

### GateT104

```filament
self.fact_t104 = true
```

### GateT105

```filament
self.fact_t105 = true
```

### GateT106

```filament
self.fact_t106 = true
```

### GateT107

```filament
self.fact_t107 = true
```

### GateT108

```filament
self.fact_t108 = true
```

### GateT130

```filament
self.fact_t130 = true
```

### GateT131

```filament
self.fact_t131 = true
```

### GateT132

```filament
self.fact_t132 = true
```

### GateT133

```filament
self.fact_t133 = true
```

### GateT134

```filament
self.fact_t134 = true
```

### GateT150

```filament
self.fact_t150 = true
```

### GateT151

```filament
self.fact_t151 = true
```

### GateT152

```filament
self.fact_t152 = true
```

### GateT153

```filament
self.fact_t153 = true
```

### GateT154

```filament
self.fact_t154 = true
```

### GateT155

```filament
self.fact_t155 = true
```

### GateT156

```filament
self.fact_t156 = true
```

### GateT157

```filament
self.fact_t157 = true
```

### GateT158

```filament
self.fact_t158 = true
```

### GateT160

```filament
self.fact_t160 = true
```

### GateT161

```filament
self.fact_t161 = true
```

### GateT162

```filament
self.fact_t162 = true
```

### GateT163

```filament
self.fact_t163 = true
```

### GateT164

```filament
self.fact_t164 = true
```

### GateT165

```filament
self.fact_t165 = true
```

### GateT166

```filament
self.fact_t166 = true
```

## Operations

### m47_t001

Pre: GateT001

Source M47-T02. Actor `request_authority`. The required fact is established only with canonical protected E197 matches exact current PR/head/target/freeze and declared capability. Capture immutable snapshot.

### m47_t002

Pre: GateT002

Source M47-T03. Actor `merge_controller`. The required fact is established only with canonical one-use original authorization, every evidence guard true and current, exact issuer expiry and no unresolved competing effect. Project original authorization.

### m47_t003

Pre: GateT003

Source M47-T04. Actor `merge_controller`. The required fact is established only with valid original hold record, guard positively false and exact existing duty and owner. Project failure and duty.

### m47_t004

Pre: GateT004

Source M47-T05. Actor `merge_controller`. The required fact is established only with valid original hold, no required guard false, at least one unknown and exact existing duty and source owner. Project unknown evidence and duty.

### m47_t005

Pre: GateT005

Source M47-T06. Actor `request_authority`. The required fact is established only with new exact scoped request under current declared capability and frozen head. Capture new immutable evidence.

### m47_t013

Pre: GateT013

Source M47-T07. Actor `effect_store`. The required fact is established only with same unspent unexpired intent, current scoped Assignment/epoch/generation, exclusive M31 reservation, no competing effect. Record original reservation coordinates.

### m47_t016

Pre: GateT016

Source M47-T09. Actor `provider_adapter`. The required fact is established only with same original reservation, exact pins, current scoped Assignment/generation and refreshed authorization, unexpired, M31 first allocation. Admit one conditional provider invocation for original attempt.

### m47_t017

Pre: GateT017

Source M47-T10. Actor `provider_adapter`. The required fact is established only with same subject with positively mismatched pin, generation or authority. Refuse before sending.

### m47_t018

Pre: GateT018

Source M47-T09. Actor `provider_adapter`. The required fact is established only with same original authorized E199, M31 intent and exact provider dispatch attempt. Project original dispatch; no new call.

### m47_t020

Pre: GateT020

Source M47-T11. Actor `github_observer`. The required fact is established only with authenticated original GitHub receipt correlates to exact original intent and attempt and proves same repository, PR, pinned merged head, target and merge commit. Record and route the original E201.

### m47_t021

Pre: GateT021

Source M47-T11. Actor `result_reconciler`. The required fact is established only with same original intent and attempt whose separate authenticated original E201 proves same repository, PR, pinned merged head, target, merge commit and provider receipt. Record and route the original E201.

### m47_t022

Pre: GateT022

Source M47-T13. Actor `provider_adapter`. The required fact is established only with same exact original attempt, outcome at effect boundary uncertain. Retain original custody and deadline.

### m47_t024

Pre: GateT024

Source M47-T14. Actor `github_observer`. The required fact is established only with authenticated original GitHub receipt correlates to exact original intent and attempt and proves same repository, PR, pinned merged head, target and merge commit. Record verified merged and route original E201.

### m47_t025

Pre: GateT025

Source M47-T15. Actor `result_reconciler`. The required fact is established only with same original intent and attempt whose separate original authenticated E201 proves same repository, PR, pinned merged head, target, merge commit and provider receipt. Record verified merged and route original E201.

### m47_t026

Pre: GateT026

Source M47-T16. Actor `result_reconciler`. The required fact is established only with exact original attempt and authoritative finalized no-effect, M31 settled and no credible conflicting merged evidence. Record verified not merged.

### m47_t027

Pre: GateT027

Source M47-T17. Actor `result_reconciler`. The required fact is established only with same original attempt, source readback incomplete, contradictory or still pending; neither final outcome proved. Retain original attempt and deadline.

### m47_t028

Pre: GateT028

Source M47-T18. Actor `github_observer`. The required fact is established only with exact affected tracked ref moved while dispatch known. Retain original pin and custody.

### m47_t029

Pre: GateT029

Source M47-T19. Actor `github_observer`. The required fact is established only with exact affected tracked ref moved and custody unresolved. Record evidence only.

### m47_t030

Pre: GateT030

Source M47-T20. Actor `github_observer`. The required fact is established only with exact verified PR head changed to a distinct known head, with no original intent or independently proved no dispatch. Supersede and revoke unused authority. The same protected compare records one E424 with original exact old and new heads.

### m47_t031

Pre: GateT031

Source M47-T20. Actor `github_observer`. The required fact is established only with exact verified PR head changed to a distinct known head, with no original intent or independently proved no dispatch. Supersede and revoke unused authority. The same protected compare records one E424 with original exact old and new heads.

### m47_t032

Pre: GateT032

Source M47-T20. Actor `github_observer`. The required fact is established only with exact verified PR head changed to a distinct known head, with no original intent or independently proved no dispatch. Supersede and revoke unused authority. The same protected compare records one E424 with original exact old and new heads.

### m47_t033

Pre: GateT033

Source M47-T20. Actor `github_observer`. The required fact is established only with exact verified PR head changed to a distinct known head, with no original intent or independently proved no dispatch. Supersede and revoke unused authority. The same protected compare records one E424 with original exact old and new heads.

### m47_t034

Pre: GateT034

Source M47-T20. Actor `github_observer`. The required fact is established only with exact verified PR head changed to a distinct known head, with no original intent or independently proved no dispatch. Supersede and revoke unused authority. The same protected compare records one E424 with original exact old and new heads.

### m47_t061

Pre: GateT061

Source M47-T06. Actor `merge_controller`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot. Compare the authenticated local readback with `original_kind=E001` and `classification=qualified_guard_change`; other classes are false for this row.

### m47_t063

Pre: GateT063

Source M47-T06. Actor `case_authority`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot. Compare the authenticated local readback with `original_kind=E045` and `classification=qualified_case_trigger`; other classes are false for this row.

### m47_t064

Pre: GateT064

Source M47-T06. Actor `test_owner`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot.

### m47_t065

Pre: GateT065

Source M47-T06. Actor `github_observer`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot.

### m47_t066

Pre: GateT066

Source M47-T06. Actor `merge_controller`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot.

### m47_t067

Pre: GateT067

Source M47-T06. Actor `merge_controller`. The required fact is established only with current qualified source readback changes an unmet or unknown guard and frozen head remains exact. Capture immutable replacement snapshot.

### m47_t070

Pre: GateT070

Source M47-T08. Actor `merge_controller`. The required fact is established only with same original current still-unused intent and durable M31 close-and-fence compare proves original dispatch never occurred and cannot subsequently occur; exact revoked/evidence_changed cause, or expired cause citing verified original elapsed arm and independent M31 final nonapplication. The original E423 is a committed business result, never raw elapsed evidence. Project one protected lapse record and retain original authority.

### m47_t071

Pre: GateT071

Source M47-T08. Actor `merge_controller`. The required fact is established only with same original current still-unused intent and durable M31 close-and-fence compare proves original dispatch never occurred and cannot subsequently occur; exact revoked/evidence_changed cause, or expired cause citing verified original elapsed arm and independent M31 final nonapplication. The original E423 is a committed business result, never raw elapsed evidence. Project one protected lapse record and retain original authority.

### m47_t072

Pre: GateT072

Source M47-T20. Actor `github_observer`. The required fact is established only with verified base-only move for single route, exact candidate head unchanged and no reduction of current configured guard evidence. Record observation, retain valid pin.

### m47_t073

Pre: GateT073

Source M47-T20. Actor `result_reconciler`. The required fact is established only with verified exact invalidation while one original allocated effect possibly dispatched remains unsettled. Retain original custody and exclusion.

### m47_t074

Pre: GateT074

Source M47-T21. Actor `github_observer`. The required fact is established only with original authenticated actual merge for exact tracked repository, PR and target with merge commit; M31 independently proves no authorized or unresolved effect, including any still-allocated Reserved attempt, could have caused it. Record outside intent, route original receipt and refer divergence to M32.

### m47_t075

Pre: GateT075

Source M47-T22. Actor `case_authority`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t076

Pre: GateT076

Source M47-T22. Actor `merge_controller`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence.

### m47_t077

Pre: GateT077

Source M47-T20. Actor `github_observer`. The required fact is established only with verified base-only move for single route, exact candidate head unchanged and no reduction of current configured guard evidence. Record observation, retain valid pin.

### m47_t078

Pre: GateT078

Source M47-T20. Actor `result_reconciler`. The required fact is established only with verified exact invalidation while one original allocated effect possibly dispatched remains unsettled. Retain original custody and exclusion.

### m47_t079

Pre: GateT079

Source M47-T21. Actor `github_observer`. The required fact is established only with original authenticated actual merge for exact tracked repository, PR and target with merge commit; M31 independently proves no authorized or unresolved effect, including any still-allocated Reserved attempt, could have caused it. Record outside intent, route original receipt and refer divergence to M32.

### m47_t080

Pre: GateT080

Source M47-T22. Actor `case_authority`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t081

Pre: GateT081

Source M47-T22. Actor `merge_controller`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence.

### m47_t082

Pre: GateT082

Source M47-T20. Actor `github_observer`. The required fact is established only with verified base-only move for single route, exact candidate head unchanged and no reduction of current configured guard evidence. Record observation, retain valid pin.

### m47_t083

Pre: GateT083

Source M47-T20. Actor `result_reconciler`. The required fact is established only with verified exact invalidation while one original allocated effect possibly dispatched remains unsettled. Retain original custody and exclusion.

### m47_t084

Pre: GateT084

Source M47-T21. Actor `github_observer`. The required fact is established only with original authenticated actual merge for exact tracked repository, PR and target with merge commit; M31 independently proves no authorized or unresolved effect, including any still-allocated Reserved attempt, could have caused it. Record outside intent, route original receipt and refer divergence to M32.

### m47_t085

Pre: GateT085

Source M47-T22. Actor `case_authority`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t086

Pre: GateT086

Source M47-T22. Actor `merge_controller`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence.

### m47_t087

Pre: GateT087

Source M47-T20. Actor `github_observer`. The required fact is established only with verified base-only move for single route, exact candidate head unchanged and no reduction of current configured guard evidence. Record observation, retain valid pin.

### m47_t088

Pre: GateT088

Source M47-T20. Actor `result_reconciler`. The required fact is established only with verified exact invalidation while one original allocated effect possibly dispatched remains unsettled. Retain original custody and exclusion.

### m47_t089

Pre: GateT089

Source M47-T21. Actor `github_observer`. The required fact is established only with original authenticated actual merge for exact tracked repository, PR and target with merge commit; M31 independently proves no authorized or unresolved effect, including any still-allocated Reserved attempt, could have caused it. Record outside intent, route original receipt and refer divergence to M32.

### m47_t090

Pre: GateT090

Source M47-T22. Actor `case_authority`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t091

Pre: GateT091

Source M47-T22. Actor `merge_controller`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence.

### m47_t092

Pre: GateT092

Source M47-T20. Actor `github_observer`. The required fact is established only with verified base-only move for single route, exact candidate head unchanged and no reduction of current configured guard evidence. Record observation, retain valid pin.

### m47_t093

Pre: GateT093

Source M47-T20. Actor `result_reconciler`. The required fact is established only with verified exact invalidation while one original allocated effect possibly dispatched remains unsettled. Retain original custody and exclusion.

### m47_t094

Pre: GateT094

Source M47-T21. Actor `github_observer`. The required fact is established only with original authenticated actual merge for exact tracked repository, PR and target with merge commit; M31 independently proves no authorized or unresolved effect, including any still-allocated Reserved attempt, could have caused it. Record outside intent, route original receipt and refer divergence to M32.

### m47_t095

Pre: GateT095

Source M47-T22. Actor `case_authority`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t096

Pre: GateT096

Source M47-T22. Actor `merge_controller`. The required fact is established only with exact case cancellation or governing assessment withdrawal, no original effect or confirmed no dispatch. Revoke unused intent with M31 and retain evidence.

### m47_t097

Pre: GateT097

Source M47-T12. Actor `github_observer`. The required fact is established only with same original GitHub attempt/intent/repository/PR/head pin/target; independent final no-effect and settled M31 custody; verify observed head if present. Record final refusal and original receipt.

### m47_t098

Pre: GateT098

Source M47-T12. Actor `github_observer`. The required fact is established only with same original attempt and attributable refusal with unresolved finality. Retain custody and original reconciliation.

### m47_t099

Pre: GateT099

Source M47-T24. Actor `case_authority`. The required fact is established only with same authorized cancellation while original possibly dispatched custody is unsettled. Record cancellation pending original settlement. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t100

Pre: GateT100

Source M47-T12. Actor `github_observer`. The required fact is established only with same original GitHub attempt/intent/repository/PR/head pin/target; independent final no-effect and settled M31 custody; verify observed head if present. Record final refusal and original receipt.

### m47_t101

Pre: GateT101

Source M47-T12. Actor `github_observer`. The required fact is established only with same original attempt and attributable refusal with unresolved finality. Retain custody and original reconciliation.

### m47_t102

Pre: GateT102

Source M47-T24. Actor `case_authority`. The required fact is established only with same authorized cancellation while original possibly dispatched custody is unsettled. Record cancellation pending original settlement. Compare the authenticated local readback with `original_kind=E048` and `classification=qualified_case_cancellation`; other classes are false for this row.

### m47_t103

Pre: GateT103

Source M47-T13. Actor `github_observer`. The required fact is established only with same original effect but mismatched or incomplete proof of authentic exact pin/correlation. Retain custody and independently reconcile.

### m47_t104

Pre: GateT104

Source M47-T13. Actor `result_reconciler`. The required fact is established only with same original effect but mismatched or incomplete proof of authentic exact pin/correlation. Retain custody and independently reconcile.

### m47_t105

Pre: GateT105

Source M47-T25. Actor `runtime_owner`. The required fact is established only with same session fenced/interrupted, exclusive reservation released before any dispatch and exact intent still fresh. Release reservation; retain original authorization. Compare the authenticated local readback with `original_kind=E149` and `classification=fresh_undispatched`; other classes are false for this row.

### m47_t106

Pre: GateT106

Source M47-T26. Actor `runtime_owner`. The required fact is established only with same session fenced/interrupted and the original allocated attempt may have dispatched. Retain original attempt and reconcile. Compare the authenticated local readback with `original_kind=E149` and `classification=original_custody_unsettled`; other classes are false for this row.

### m47_t107

Pre: GateT107

Source M47-T25. Actor `runtime_owner`. The required fact is established only with same session fenced/interrupted, exclusive reservation released before any dispatch and exact intent still fresh. Release reservation; retain original authorization. Compare the authenticated local readback with `original_kind=E162` and `classification=fresh_undispatched`; other classes are false for this row.

### m47_t108

Pre: GateT108

Source M47-T26. Actor `runtime_owner`. The required fact is established only with same session fenced/interrupted and the original allocated attempt may have dispatched. Retain original attempt and reconcile. Compare the authenticated local readback with `original_kind=E162` and `classification=original_custody_unsettled`; other classes are false for this row.

### m47_t130

Pre: GateT130

Source M47-T20. Actor `github_observer`. The required fact is established only with verified landing-group tested-base change with pinned PR head unchanged, no original intent or independently proved no dispatch. Supersede this group-scoped candidate, lapse an unused intent when present and request M44 retest; no candidate replacement head exists.

### m47_t131

Pre: GateT131

Source M47-T20. Actor `github_observer`. The required fact is established only with verified landing-group tested-base change with pinned PR head unchanged, no original intent or independently proved no dispatch. Supersede this group-scoped candidate, lapse an unused intent when present and request M44 retest; no candidate replacement head exists.

### m47_t132

Pre: GateT132

Source M47-T20. Actor `github_observer`. The required fact is established only with verified landing-group tested-base change with pinned PR head unchanged, no original intent or independently proved no dispatch. Supersede this group-scoped candidate, lapse an unused intent when present and request M44 retest; no candidate replacement head exists.

### m47_t133

Pre: GateT133

Source M47-T20. Actor `github_observer`. The required fact is established only with verified landing-group tested-base change with pinned PR head unchanged, no original intent or independently proved no dispatch. Supersede this group-scoped candidate, lapse an unused intent when present and request M44 retest; no candidate replacement head exists.

### m47_t134

Pre: GateT134

Source M47-T20. Actor `github_observer`. The required fact is established only with verified landing-group tested-base change with pinned PR head unchanged, no original intent or independently proved no dispatch. Supersede this group-scoped candidate, lapse an unused intent when present and request M44 retest; no candidate replacement head exists.

### m47_t150

Pre: GateT150

Source M47-T15. Actor `result_reconciler`. The required fact is established only with same exact original intent and attempt whose independently retrieved original authenticated E201 proves same repository, PR, pinned head, target, merge commit and provider receipt. Record verified merged and route the original E201.

### m47_t151

Pre: GateT151

Source M47-T11. Actor `result_reconciler`. The required fact is established only with same exact original intent and attempt whose separately authenticated original E201 proves same repository, PR, pinned merged head, target, merge commit and provider receipt. Record and route the original E201.

### m47_t152

Pre: GateT152

Source M47-T16. Actor `result_reconciler`. The required fact is established only with same exact original attempt and authoritative finalized no-effect, M31 settled and no credible conflicting merged evidence. Record verified not merged without another merge.

### m47_t153

Pre: GateT153

Source M47-T17. Actor `result_reconciler`. The required fact is established only with same original attempt and verified readback incomplete, unfinalized or contradictory; neither original final outcome proved. Hold original custody and deadline.

### m47_t154

Pre: GateT154

Source M47-T09. Actor `provider_adapter`. The required fact is established only with same allocated exact attempt; dispatch is attributable but its boundary or result remains uncertain before E005 projection arrives. Retain original custody and reconciliation deadline.

### m47_t155

Pre: GateT155

Actor `authorization_clock`. The original authenticated clock elapsed for this exact current intent and arm. M31 independently proves the original unused authorization is finally nonapplicable, that no allocation dispatched or can still dispatch, and wins the atomic close-and-fence compare before publishing the original E423 expired. Project Held with the committed exact lapse.

### m47_t156

Pre: GateT156

Actor `authorization_clock`. The original authenticated clock elapsed for this exact current intent and arm. M31 independently proves the original authorization is unspent, that its original allocation never dispatched and cannot subsequently dispatch, and wins the atomic close-and-fence compare before publishing original E423 expired. Project Held with the committed exact lapse.

### m47_t157

Pre: GateT157

Actor `authorization_clock`. The original authenticated clock elapsed for this exact intent. M31 has the exact allocated unsettled attempt in its positively classified active custody, including possibly dispatched or dispatched with unresolved outcome. The classification excludes a committed final nonapplication. Retain original attempt and de-duplicated reconciliation deadline; issue no E423 and do not send.

### m47_t158

Pre: GateT158

Actor `authorization_clock`. The original authenticated clock elapsed for this exact intent. M31 has the exact allocated unsettled attempt in its positively classified active custody, including possibly dispatched or dispatched with unresolved outcome. The classification excludes a committed final nonapplication. Retain original attempt and de-duplicated reconciliation deadline; issue no E423 and do not send.

### m47_t160

Pre: GateT160

Actor `github_observer`. Independent original GitHub E201 for the same allocated E199/M31 intent and attempt proves exact repository, PR, pinned merged head, target, provider receipt and commit. M31 commits final merged result despite absent E005 observation. Route the original receipt without a second call.

### m47_t161

Pre: GateT161

Actor `github_observer`. Credible source readback attaches the reported result to the original allocated attempt, but no authenticated coordinate-complete exact provider merge or terminal no-effect is established. This excludes proved outside-intent merge and independently final original evidence. Retain original M31 custody and reconciliation without another call.

### m47_t162

Pre: GateT162

Actor `github_observer`. Authenticated original GitHub refusal binds the same exact allocated E199/M31 attempt, repository, PR, pin and target. M31 and independently verified provider finality commit exact final no-effect despite absent E005 observation. Optional observed head is independently read. Preserve original refusal receipt.

### m47_t163

Pre: GateT163

Actor `github_observer`. Authentic refusal readback pertains to the same allocated original attempt, with no independently verified final no-effect. Hold original custody and case clock without another call. An unrelated refusal supplies no transition.

### m47_t164

Pre: GateT164

Actor `result_reconciler`. Same allocated E199/M31 attempt, no E005 observation required. Independently fetched authenticated original E201 exactly proves the original repository, PR, pinned merged head, target, commit and provider record; M31 commits verified original merged outcome and routes original E201.

### m47_t165

Pre: GateT165

Actor `result_reconciler`. Same allocated E199/M31 attempt, independent final no-effect readback with exact coordinates, durable M31 settlement and no conflicting qualifying merge evidence. Missing E005 is not evidence of no dispatch; retain verified original final receipt.

### m47_t166

Pre: GateT166

Actor `result_reconciler`. Same allocated E199/M31 attempt with evidence incomplete, unfinalized or contradictory. Neither exact final merged nor exact final no-effect is proved. Maintain original custody and reconciliation; no fresh call.

## States

| State | Description |
|---|---|
| Candidate | Frozen exact candidate and target |
| Checking | Scoped immutable evidence snapshot |
| Held | False or unknown guard with existing declared duty |
| Authorized | One-use intent and issuer-clock expiry |
| Reserved | M31 exclusive original reservation |
| Requested | Original provider dispatch observed |
| CommitUnknown | Original effect unsettled; no retry |
| Confirmed | Attributed exact provider merge |
| Refused | Original qualified final nonexecution |
| Superseded | Candidate known to have no unsettled effect |
| Reconciled | Verified original settlement or external merge |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Candidate | Checking | m47_t001 | GateT001 |  |
| Checking | Authorized | m47_t002 | GateT002 |  |
| Checking | Held | m47_t003 | GateT003 |  |
| Checking | Held | m47_t004 | GateT004 |  |
| Held | Checking | m47_t005 | GateT005 |  |
| Authorized | Reserved | m47_t013 | GateT013 |  |
| Reserved | Reserved | m47_t016 | GateT016 |  |
| Reserved | Reserved | m47_t017 | GateT017 |  |
| Reserved | Requested | m47_t018 | GateT018 |  |
| Requested | Confirmed | m47_t020 | GateT020 |  |
| Requested | Confirmed | m47_t021 | GateT021 |  |
| Requested | CommitUnknown | m47_t022 | GateT022 |  |
| CommitUnknown | Reconciled | m47_t024 | GateT024 |  |
| CommitUnknown | Reconciled | m47_t025 | GateT025 |  |
| CommitUnknown | Reconciled | m47_t026 | GateT026 |  |
| CommitUnknown | CommitUnknown | m47_t027 | GateT027 |  |
| Requested | Requested | m47_t028 | GateT028 |  |
| CommitUnknown | CommitUnknown | m47_t029 | GateT029 |  |
| Candidate | Superseded | m47_t030 | GateT030 |  |
| Checking | Superseded | m47_t031 | GateT031 |  |
| Held | Superseded | m47_t032 | GateT032 |  |
| Authorized | Superseded | m47_t033 | GateT033 |  |
| Reserved | Superseded | m47_t034 | GateT034 |  |
| Held | Checking | m47_t061 | GateT061 |  |
| Held | Checking | m47_t063 | GateT063 |  |
| Held | Checking | m47_t064 | GateT064 |  |
| Held | Checking | m47_t065 | GateT065 |  |
| Held | Checking | m47_t066 | GateT066 |  |
| Held | Checking | m47_t067 | GateT067 |  |
| Authorized | Held | m47_t070 | GateT070 |  |
| Reserved | Held | m47_t071 | GateT071 |  |
| Candidate | Candidate | m47_t072 | GateT072 |  |
| Candidate | CommitUnknown | m47_t073 | GateT073 |  |
| Candidate | Reconciled | m47_t074 | GateT074 |  |
| Candidate | Superseded | m47_t075 | GateT075 |  |
| Candidate | Superseded | m47_t076 | GateT076 |  |
| Checking | Checking | m47_t077 | GateT077 |  |
| Checking | CommitUnknown | m47_t078 | GateT078 |  |
| Checking | Reconciled | m47_t079 | GateT079 |  |
| Checking | Superseded | m47_t080 | GateT080 |  |
| Checking | Superseded | m47_t081 | GateT081 |  |
| Held | Held | m47_t082 | GateT082 |  |
| Held | CommitUnknown | m47_t083 | GateT083 |  |
| Held | Reconciled | m47_t084 | GateT084 |  |
| Held | Superseded | m47_t085 | GateT085 |  |
| Held | Superseded | m47_t086 | GateT086 |  |
| Authorized | Authorized | m47_t087 | GateT087 |  |
| Authorized | CommitUnknown | m47_t088 | GateT088 |  |
| Authorized | Reconciled | m47_t089 | GateT089 |  |
| Authorized | Superseded | m47_t090 | GateT090 |  |
| Authorized | Superseded | m47_t091 | GateT091 |  |
| Reserved | Reserved | m47_t092 | GateT092 |  |
| Reserved | CommitUnknown | m47_t093 | GateT093 |  |
| Reserved | Reconciled | m47_t094 | GateT094 |  |
| Reserved | Superseded | m47_t095 | GateT095 |  |
| Reserved | Superseded | m47_t096 | GateT096 |  |
| Requested | Refused | m47_t097 | GateT097 |  |
| Requested | CommitUnknown | m47_t098 | GateT098 |  |
| Requested | Requested | m47_t099 | GateT099 |  |
| CommitUnknown | Refused | m47_t100 | GateT100 |  |
| CommitUnknown | CommitUnknown | m47_t101 | GateT101 |  |
| CommitUnknown | CommitUnknown | m47_t102 | GateT102 |  |
| Requested | CommitUnknown | m47_t103 | GateT103 |  |
| Requested | CommitUnknown | m47_t104 | GateT104 |  |
| Reserved | Authorized | m47_t105 | GateT105 |  |
| Reserved | CommitUnknown | m47_t106 | GateT106 |  |
| Reserved | Authorized | m47_t107 | GateT107 |  |
| Reserved | CommitUnknown | m47_t108 | GateT108 |  |
| Candidate | Superseded | m47_t130 | GateT130 |  |
| Checking | Superseded | m47_t131 | GateT131 |  |
| Held | Superseded | m47_t132 | GateT132 |  |
| Authorized | Superseded | m47_t133 | GateT133 |  |
| Reserved | Superseded | m47_t134 | GateT134 |  |
| CommitUnknown | Reconciled | m47_t150 | GateT150 |  |
| Requested | Confirmed | m47_t151 | GateT151 |  |
| Requested | Reconciled | m47_t152 | GateT152 |  |
| Requested | CommitUnknown | m47_t153 | GateT153 |  |
| Reserved | CommitUnknown | m47_t154 | GateT154 |  |
| Authorized | Held | m47_t155 | GateT155 |  |
| Reserved | Held | m47_t156 | GateT156 |  |
| Authorized | CommitUnknown | m47_t157 | GateT157 |  |
| Reserved | CommitUnknown | m47_t158 | GateT158 |  |
| Reserved | Confirmed | m47_t160 | GateT160 |  |
| Reserved | CommitUnknown | m47_t161 | GateT161 |  |
| Reserved | Refused | m47_t162 | GateT162 |  |
| Reserved | CommitUnknown | m47_t163 | GateT163 |  |
| Reserved | Reconciled | m47_t164 | GateT164 |  |
| Reserved | Reconciled | m47_t165 | GateT165 |  |
| Reserved | CommitUnknown | m47_t166 | GateT166 |  |

## Operating Rules

### Candidate and governing guard snapshot

M06 E041/E043 admit Candidate only after exact current authenticated freeze and independent GitHub readback. E043 resolves the candidate through current case data. The immutable identity pins repository, PR/head, target, case/design revision and, for a landing group, tested base and immutable membership. An older pending effect cannot be displaced. Protected E197 requires the current declared request capability and exact candidate. Recheck the frozen evidence and source revisions at authorization and immediately before invocation.

All required guards must establish these facts together:

- An exact applicable Resolved M45 independent review or exact approved delta with its original record. Reviewer independence from author and lead is backed by qualified Assignment/generation evidence. M46 independently settles all applicable blocking findings. For a batch require M43's exact pinned member set and dispositions for each member/head. A wire anchor alone grants nothing.
- D-125 requires M70 Accepted for that subject/head and governing revision and accepted evidence for every required method. A matching Failed M76 qualification denies it. Generic E282/E283 and method presence must be joined to the exact plan, methods and authoritative M76 result. Require applicable exact M36 scoped successful tests. M42 custody, M43 batch evidence and M44 group tests are qualified only when their exact scope covers the pin.
- M04 verifies blockers and holds. GitHub verifies repository, PR/current head, intended target and mergeability. Read current scoped merge authority and declared capability, plus exact M12 Assignment/epoch and current Runtime generation for the actor. Applicable tests are declared policy values. No additional CI condition is assumed.
- M31 confirms there is no unresolved competing same-PR effect. Require exact guard snapshot revision, usable deadline and approved provider boundary. Unknown or false evidence does not authorize.

The protected Board decision creates its canonical E198 or E422 once, before projection. Its original receipts carry exact guard evidence. False and unknown guard findings are distinguished. E422 requires an existing named duty and qualified owner; unknown evidence belongs to its owning source and grants no lead duty. When no qualified owner exists, retain the guarded Checking hold and missing evidence instead of manufacturing one. E197–E199 and E422/E423/E424 are original protected local records, consumed after durable issue. A foreign owner event remains original when routed. M04 E030 and Quoin E282/E283 remain evidence. An authorized M47-MergeSourceReadback of original E001 or E045 is the local recheck trigger. M06 cancellation and Runtime fence/interruption also enter through that scoped readback after verified original source retrieval. The guard independently reads the exact original approved M04 or Quoin evidence and its current revision, subject and authority. These source observations grant no merge authority or new direct consumer binding.

### Reservation, dispatch and invalidation

M31 owns exclusion and custody. An exact E004 reserves a current unspent E198 for one declared merge capability and active Assignment/epoch/generation. E199 admits an original conditional pinned operation only with present, refreshed guard evidence and M31 first allocation. The allocated attempt and idempotency key are reused on replay. It does not establish dispatch or merge. Original E005 is provider dispatch evidence and cannot invoke the provider again. If E005 is lost after E199 was admitted, Reserved can settle from exact authenticated original allocated-attempt E201, final E200, or qualified E009. Missing E005 never proves no dispatch. Known original custody with unconfirmed or conflicting provider finality goes to CommitUnknown under the same attempt. The outside-intent E201 arm requires independent proof that no original allocated or in-flight effect caused the observed merge, and is therefore disjoint. An unpinned or stale request sends nothing. Fencing releases only independently verified undispatched custody and a still-fresh intent. Otherwise retain the original possibly dispatched attempt.

D-010 preserves single-change authorization on a base-only move with unchanged PR head. Recheck the applicable target, conflict and authority guards from current evidence. Exact PR head change invalidates an undispatched candidate. A landing-group tested-base change lapses unused authorization, requires M44 reform/retest and preserves the old evidence. E424 requires both distinct actual candidate heads; a group base-only invalidation with no new candidate head uses original M44 readback and E423 when an intent exists, and never fabricates a head. The E187 source event uses the actual moved ref and its current/prior heads. Any prior or possible dispatch is reconciled against the original attempt, regardless of later ref movement, clock expiry, cancellation or generation loss.

### Receipt outcomes and divergence

Merged outcomes require the **original authenticated GitHub E201** with exact repository, PR, pinned merged head, target and merge commit, whose provider record M31 correlates to the same original intent and attempt. E006/E009 may lead to that independently fetched original; neither generic payload can prove the merge. Missing, wrong-head or mismatched receipt stays unresolved or is recorded as divergence, with no fabricated E201 or renewed intent. All consumers receive the original provider E201 and exact committed result. An independently observed external E201 can be classified merged outside intent only when M31 proves no unresolved competing effect could have caused it. M32 owns divergence recording, and M48 uses actual delivery without inferring authorization.

Original E200 proves final refusal only when GitHub authenticates the same attempt/intent/repository/PR/pin/target, final no-effect is independently established and M31 settles. The optional observed head appears only on exact readback; its absence cannot prove outcome or ref movement. A correlated but unfinalized refusal leaves CommitUnknown. E009 final not-merged requires authoritative no-effect and closed original custody; open/unmerged by itself is insufficient. Unrelated evidence cannot settle or replace the attempt. No projection relays an invented E009 or E201.

### Clocks and T3 §9 dispositions

D-009 and M47-MergeClockPolicy define the original M47 issuer clock and 10-minute default with governing owner override. E198 commits its authenticated absolute expiry. The local M47-AuthorizationClockArmed, M47-MergeDutyArmed and M47-ReconciliationArmed projections bind distinct owner records and exact scopes. The M47-IntentExpiryElapsed observation must come from the original issuer/clock and attests elapsed time only. For Authorized or Reserved, the M31 evidence classifier selects either committed final nonapplication with an atomic close-and-fence (issue E423 expired once), or exact still-active original custody (hold in CommitUnknown without an E423), never both. Missing or disputed custody can select neither; expired authorization is unusable for new dispatch while original custody and its deadline remain intact. M14-owned merge duty and Held durations remain unset unless declared by their owners. M31 retains the exact original uncertainty clock; the M14 E085 ReconcileProviderEffect duty is found by qualified readback, without a new subscription. Only matching M47-MergeClockSettled committed outcome cancels a clock. Dispatch may settle the authorization interval without settling reconciliation, and a merge duty additionally requires its M14 disposition. Raw refusal, reconciliation, dispatch or repo observations cannot stop a clock. An armed instance that does not exist produces no projected clock event.

Keep Board review merge-ready guards and Runtime pin, generation and uncertainty contracts. Adapt the existing conditional provider merge to one protected M31 intent and original provider readback. Drop outside-direct and final-fix/rebase merge authority. D-009, D-010 and D-125 above govern, no new event wire fields. M06 owns case/freeze; M31 custody; M36 scoped tests; M42 receipt provenance; M43 batch and GitHub observation; M44 tested group; M45 review; M46 findings; M48 delivery. E211, E007, E008 remain owned by their declared issuers. SWM-1613's bounded proof covers exact pin and authority, one dispatch, expiry, uncertain and final refusal, exact provider result identity and base-only policy.

M47-ConditionalMergeEffect is the sole external write permission in this machine. Its `m47_t016` operation admits only the original M31-allocated conditional provider write and its exact attempt key. It permits no blind replay.

M47-T01 qualified ingress, T02–T26 typed transitions including typed E200, T27–T29 common classification.

### Common event classification

Verify the attributed issuer, allowed scope, original subject and version before evaluating any row. Repeated event identity with the same payload returns its durable stored result. A changed payload under that identity is a conflict. Stale revision, generation or inapplicable input leaves state unchanged and records the refusal. A missing prerequisite leaves state unchanged with the missing fact and qualified evidence owner. No row turns unknown evidence into authorization or terminal success. Where equally qualified rows compete, only the exact disjoint source condition and durable current version choose an operation. Otherwise keep custody and report ambiguity.

### Machine invariants and acceptance cases

Only a current exact assessed candidate has an authorized provider write. At most one first send is admitted for the original one-use intent, and no competing unresolved effects exist for the PR. A generic result, stale pin or unauthoritative issuer cannot settle. Unknown custody always preserves the original attempt and its deadline. Exact confirmed/merged reconciliation retains the actual provider merge commit. Outside-intent merges are recorded as divergence without granting authorization.

| Acceptance case | Expected result |
|---|---|
| Missing any current guard, matching required Failed M76, or unauthorized actor | Held and zero provider calls. |
| One-use intent replay, lost dispatch response, cancellation or expiry while possibly sent | No second provider call; continue original settlement. |
| E006/E009 without independently fetched original E201, wrong exact head, or unsupported E200 finality | No positive/final result; original effect remains unresolved. |
| Same PR head with base-only movement on single route versus group tested-base movement | Single authorization kept if still current; group authority lapses if unused and M44 retests. |

### Evidence checkpoints

FR-020 pin: `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. The catalogue input is dev-team SWM-1546 at `8d1e7717188fd2f4f0e7c76078b3a9f34790548b`. Scripted checks cover strict Quire typing, normalized graph reachability and nonterminal exits, owned logical payload schemas, and the bounded FSL manifest `../../formal/M47.run.json`. Operational behavior and independent acceptance remain separate evidence.
