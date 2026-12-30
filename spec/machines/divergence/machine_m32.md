---
id: M32
title: "M32 Divergence and reconciliation"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/subject_m32
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/dev-team/E003
  - type: consumes
    target: ix://agent-ix/dev-team/E006
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/dev-team/E084
  - type: consumes
    target: ix://agent-ix/ix-board/E085
  - type: consumes
    target: ix://agent-ix/ix-board/E086
  - type: consumes
    target: ix://agent-ix/ix-runtime/E149
  - type: consumes
    target: ix://agent-ix/ix-board/E159
  - type: consumes
    target: ix://agent-ix/dev-team/E160
  - type: consumes
    target: ix://agent-ix/ix-board/E161
  - type: consumes
    target: ix://agent-ix/ix-runtime/E162
  - type: consumes
    target: ix://agent-ix/ix-runtime/E209
  - type: consumes
    target: ix://agent-ix/ix-runtime/E210
  - type: consumes
    target: ix://agent-ix/dev-team/E211
  - type: consumes
    target: ix://agent-ix/dev-team/E392
  - type: consumes
    target: ix://agent-ix/ix-board/E394
  - type: consumes
    target: ix://agent-ix/ix-board/m32_obligation_read
  - type: consumes
    target: ix://agent-ix/ix-board/m32_read_authorization_refusal
  - type: consumes
    target: ix://agent-ix/ix-board/m32_read_observation
  - type: raises
    target: ix://agent-ix/ix-board/E393
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1593
  subject: ix://agent-ix/ix-board/subject_m32
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Detected
  terminal_states: ["Closed"]
  actors:
    - id: assigned_role
      authority: ix://agent-ix/ix-runtime/M29
    - id: board
      authority: ix://agent-ix/ix-board/FR-1593
    - id: board_action_controller
      authority: ix://agent-ix/ix-board/FR-1593
    - id: board_case_controller
      authority: ix://agent-ix/ix-board/FR-1593
    - id: board_deadline_evaluator
      authority: ix://agent-ix/ix-board/FR-1593
    - id: native_harness
      authority: ix://agent-ix/ix-board/FR-1593
    - id: native_stop_hook
      authority: ix://agent-ix/ix-runtime/M30
    - id: original_source_adapter
      authority: ix://agent-ix/ix-board/FR-1593
    - id: owning_source_adapter
      authority: ix://agent-ix/ix-board/FR-1593
    - id: provider_adapter
      authority: ix://agent-ix/ix-board/FR-1593
    - id: reconciliation_controller
      authority: ix://agent-ix/ix-board/FR-1593
    - id: runtime
      authority: ix://agent-ix/ix-board/FR-1593
    - id: runtime_after_board_decision
      authority: ix://agent-ix/ix-runtime/M30
    - id: runtime_authority
      authority: ix://agent-ix/ix-runtime/M26
    - id: source_authorization_owner
      authority: ix://agent-ix/ix-board/FR-1593
    - id: source_clock
      authority: ix://agent-ix/ix-board/FR-1593
  transitions:
    - id: m32_t26_closed_1_1
      operation: m32_t26_closed_1_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t03_detected_1_1
      operation: m32_t03_detected_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t03_detected_1_2
      operation: m32_t03_detected_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t04_detected_1_1
      operation: m32_t04_detected_1_1
      event: ix://agent-ix/ix-board/E394
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t05_detected_1_1
      operation: m32_t05_detected_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t05_detected_2_1
      operation: m32_t05_detected_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t24_detected_1_1
      operation: m32_t24_detected_1_1
      event: ix://agent-ix/ix-board/E394
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t25_closed_1_1
      operation: m32_t25_closed_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t25_closed_2_1
      operation: m32_t25_closed_2_1
      event: ix://agent-ix/ix-board/m32_obligation_read
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t06_classified_1_1
      operation: m32_t06_classified_1_1
      event: ix://agent-ix/dev-team/E392
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t06_classified_1_2
      operation: m32_t06_classified_1_2
      event: ix://agent-ix/dev-team/E392
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_classified_1_1
      operation: m32_t07_classified_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_classified_1_2
      operation: m32_t07_classified_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_contained_1_1
      operation: m32_t07_contained_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_contained_1_2
      operation: m32_t07_contained_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_reconciling_1_1
      operation: m32_t07_reconciling_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_reconciling_1_2
      operation: m32_t07_reconciling_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_awaitingevidence_1_1
      operation: m32_t07_awaitingevidence_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_awaitingevidence_1_2
      operation: m32_t07_awaitingevidence_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_routed_1_1
      operation: m32_t07_routed_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t07_routed_1_2
      operation: m32_t07_routed_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t08_contained_1_1
      operation: m32_t08_contained_1_1
      event: ix://agent-ix/ix-board/E086
      actor: board_action_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t09_reconciling_1_1
      operation: m32_t09_reconciling_1_1
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t10_reconciling_1_1
      operation: m32_t10_reconciling_1_1
      event: ix://agent-ix/ix-board/m32_read_observation
      actor: original_source_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t10_reconciling_2_1
      operation: m32_t10_reconciling_2_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-1"]
      emitted_events: []
    - id: m32_t11_awaitingevidence_1_1
      operation: m32_t11_awaitingevidence_1_1
      event: ix://agent-ix/ix-board/E086
      actor: board_action_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t12_awaitingevidence_1_1
      operation: m32_t12_awaitingevidence_1_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: ["ix://agent-ix/ix-board/E393"]
    - id: m32_t13_reconciling_1_1
      operation: m32_t13_reconciling_1_1
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t13_reconciling_2_1
      operation: m32_t13_reconciling_2_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t13_reconciling_3_1
      operation: m32_t13_reconciling_3_1
      event: ix://agent-ix/dev-team/E006
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t14_reconciling_1_1
      operation: m32_t14_reconciling_1_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: ["ix://agent-ix/ix-board/E393"]
    - id: m32_t15_reconciling_1_1
      operation: m32_t15_reconciling_1_1
      event: ix://agent-ix/ix-board/m32_read_authorization_refusal
      actor: source_authorization_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: ["ix://agent-ix/ix-board/E393"]
    - id: m32_t16_routed_1_1
      operation: m32_t16_routed_1_1
      event: ix://agent-ix/ix-board/E161
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t16_routed_2_1
      operation: m32_t16_routed_2_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-2"]
      emitted_events: []
    - id: m32_t17_routed_1_1
      operation: m32_t17_routed_1_1
      event: ix://agent-ix/ix-board/E159
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t17_routed_2_1
      operation: m32_t17_routed_2_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t18_resolved_1_1
      operation: m32_t18_resolved_1_1
      event: ix://agent-ix/ix-board/E394
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t19_resolved_1_1
      operation: m32_t19_resolved_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t19_resolved_1_2
      operation: m32_t19_resolved_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_detected_1_1
      operation: m32_t20_detected_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_detected_2_1
      operation: m32_t20_detected_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_classified_1_1
      operation: m32_t20_classified_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_classified_2_1
      operation: m32_t20_classified_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_contained_1_1
      operation: m32_t20_contained_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_contained_2_1
      operation: m32_t20_contained_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_reconciling_1_1
      operation: m32_t20_reconciling_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_reconciling_2_1
      operation: m32_t20_reconciling_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_awaitingevidence_1_1
      operation: m32_t20_awaitingevidence_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_awaitingevidence_2_1
      operation: m32_t20_awaitingevidence_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_routed_1_1
      operation: m32_t20_routed_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_routed_2_1
      operation: m32_t20_routed_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_resolved_1_1
      operation: m32_t20_resolved_1_1
      event: ix://agent-ix/ix-runtime/E209
      actor: native_stop_hook
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t20_resolved_2_1
      operation: m32_t20_resolved_2_1
      event: ix://agent-ix/ix-runtime/E210
      actor: runtime_after_board_decision
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_detected_1_1
      operation: m32_t21_detected_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_detected_1_2
      operation: m32_t21_detected_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_detected_2_1
      operation: m32_t21_detected_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_classified_1_1
      operation: m32_t21_classified_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_classified_1_2
      operation: m32_t21_classified_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_classified_2_1
      operation: m32_t21_classified_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_contained_1_1
      operation: m32_t21_contained_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_contained_1_2
      operation: m32_t21_contained_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_contained_2_1
      operation: m32_t21_contained_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_reconciling_1_1
      operation: m32_t21_reconciling_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_reconciling_1_2
      operation: m32_t21_reconciling_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_reconciling_2_1
      operation: m32_t21_reconciling_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_awaitingevidence_1_1
      operation: m32_t21_awaitingevidence_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_awaitingevidence_1_2
      operation: m32_t21_awaitingevidence_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_awaitingevidence_2_1
      operation: m32_t21_awaitingevidence_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_routed_1_1
      operation: m32_t21_routed_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_routed_1_2
      operation: m32_t21_routed_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_routed_2_1
      operation: m32_t21_routed_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_resolved_1_1
      operation: m32_t21_resolved_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_resolved_1_2
      operation: m32_t21_resolved_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t21_resolved_2_1
      operation: m32_t21_resolved_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m32_t23_detected_1_1
      operation: m32_t23_detected_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_detected_2_1
      operation: m32_t23_detected_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_detected_3_1
      operation: m32_t23_detected_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_detected_3_2
      operation: m32_t23_detected_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_classified_1_1
      operation: m32_t23_classified_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_classified_2_1
      operation: m32_t23_classified_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_classified_3_1
      operation: m32_t23_classified_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_classified_3_2
      operation: m32_t23_classified_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_contained_1_1
      operation: m32_t23_contained_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_contained_2_1
      operation: m32_t23_contained_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_contained_3_1
      operation: m32_t23_contained_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_contained_3_2
      operation: m32_t23_contained_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_reconciling_1_1
      operation: m32_t23_reconciling_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_reconciling_2_1
      operation: m32_t23_reconciling_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_reconciling_3_1
      operation: m32_t23_reconciling_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_reconciling_3_2
      operation: m32_t23_reconciling_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_awaitingevidence_1_1
      operation: m32_t23_awaitingevidence_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_awaitingevidence_2_1
      operation: m32_t23_awaitingevidence_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_awaitingevidence_3_1
      operation: m32_t23_awaitingevidence_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_awaitingevidence_3_2
      operation: m32_t23_awaitingevidence_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_routed_1_1
      operation: m32_t23_routed_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_routed_2_1
      operation: m32_t23_routed_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_routed_3_1
      operation: m32_t23_routed_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_routed_3_2
      operation: m32_t23_routed_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_resolved_1_1
      operation: m32_t23_resolved_1_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_resolved_2_1
      operation: m32_t23_resolved_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_resolved_3_1
      operation: m32_t23_resolved_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
    - id: m32_t23_resolved_3_2
      operation: m32_t23_resolved_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1593-AC-3"]
      emitted_events: []
  guards:
    - clause: retained_investigation_deadline_due_after_closure
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1574
        - fact: ix://agent-ix/ix-board/E394
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: reconcile
    - clause: all_types_reconciled_and_release_scoped
      evidence:
        - fact: ix://agent-ix/ix-board/E394
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E392
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: reconcile
    - clause: compatible_additional_type
      evidence:
        - fact: ix://agent-ix/dev-team/E211
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: corrective_duty_in_progress
      evidence:
        - fact: ix://agent-ix/ix-board/E159
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E160
          authority: ix://agent-ix/ix-runtime/M29
      on_unknown: refuse
    - clause: evidence_expired_and_investigation_duty_retained
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: exact_corrective_move_and_provider_result
      evidence:
        - fact: ix://agent-ix/ix-board/E161
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: reconcile
    - clause: exact_evidence_deadline_due
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: exact_independent_read_refused
      evidence:
        - fact: ix://agent-ix/ix-board/m32_read_authorization_refusal
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: exact_source_observation_expired
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: fence_retains_owner
      evidence:
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: fresh_verified_negative_evidence_for_exact_source
      evidence:
        - fact: ix://agent-ix/ix-board/E394
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: independent_provider_read_unreadable
      evidence:
        - fact: ix://agent-ix/ix-board/m32_read_observation
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: independent_read_claim_and_containment_ready
      evidence:
        - fact: ix://agent-ix/ix-board/E086
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E392
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: independent_read_retry_within_budget
      evidence:
        - fact: ix://agent-ix/ix-board/E086
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: inquiry_closure_authority_and_original_unsettled_duty
      evidence:
        - fact: ix://agent-ix/ix-board/E394
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E084
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: interruption_retains_owner
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: original_investigation_due_and_retained
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: outstanding_obligation_due
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: owner_interrupted
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: protected_investigation_duty_still_live_on_exact_cut
      evidence:
        - fact: ix://agent-ix/ix-runtime/E209
          authority: ix://agent-ix/ix-runtime/M30
        - fact: ix://agent-ix/dev-team/E084
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/ix-board/m32_obligation_read
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: wait-for-evidence
    - clause: provider_and_case_agree
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1593
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: reconcile
    - clause: qualified_controls_verified_or_observe_only
      evidence:
        - fact: ix://agent-ix/dev-team/E392
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: read_evidence_matches_claim_and_subject
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: read_or_claim_expired
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: recurrence_of_resolved_occurrence
      evidence:
        - fact: ix://agent-ix/dev-team/E211
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: stop_does_not_release_occurrence
      evidence:
        - fact: ix://agent-ix/ix-runtime/E209
          authority: ix://agent-ix/ix-runtime/M30
        - fact: ix://agent-ix/ix-runtime/E210
          authority: ix://agent-ix/ix-runtime/M30
      on_unknown: refuse
    - clause: verified_contradiction_with_all_supported_types
      evidence:
        - fact: ix://agent-ix/dev-team/E211
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
    - clause: verified_outcome_needs_corrective_authority
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1593
      on_unknown: refuse
  clocks:
    - id: source_investigation
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/dev-team/E084
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/FR-1593-AC-4
      cancel_on: []
---
# [M32] M32 Divergence and reconciliation

Normative transition model for SWM-1593. Record one occurrence per original observation and retain every proved classification and qualified immediate control. Unreadability preserves a named investigation rather than creating a confirmed type.

The [acceptance contract](FR-1593.md) binds the scoped authority and the [protected subject](subject_m32.md) defines the instance identity. FR-020 revision `aba3ce767b18eb268c1bbbb18876d9297d0da7a9` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| condition_retained_investigation_deadline_due_after_closure | Boolean | 0..1 | |
| condition_all_types_reconciled_and_release_scoped | Boolean | 0..1 | |
| condition_compatible_additional_type | Boolean | 0..1 | |
| condition_corrective_duty_in_progress | Boolean | 0..1 | |
| condition_evidence_expired_and_investigation_duty_retained | Boolean | 0..1 | |
| condition_exact_corrective_move_and_provider_result | Boolean | 0..1 | |
| condition_exact_evidence_deadline_due | Boolean | 0..1 | |
| condition_exact_independent_read_refused | Boolean | 0..1 | |
| condition_exact_source_observation_expired | Boolean | 0..1 | |
| condition_fence_retains_owner | Boolean | 0..1 | |
| condition_fresh_verified_negative_evidence_for_exact_source | Boolean | 0..1 | |
| condition_independent_provider_read_unreadable | Boolean | 0..1 | |
| condition_independent_read_claim_and_containment_ready | Boolean | 0..1 | |
| condition_independent_read_retry_within_budget | Boolean | 0..1 | |
| condition_inquiry_closure_authority_and_original_unsettled_duty | Boolean | 0..1 | |
| condition_interruption_retains_owner | Boolean | 0..1 | |
| condition_original_investigation_due_and_retained | Boolean | 0..1 | |
| condition_outstanding_obligation_due | Boolean | 0..1 | |
| condition_owner_interrupted | Boolean | 0..1 | |
| condition_protected_investigation_duty_still_live_on_exact_cut | Boolean | 0..1 | |
| condition_provider_and_case_agree | Boolean | 0..1 | |
| condition_qualified_controls_verified_or_observe_only | Boolean | 0..1 | |
| condition_read_evidence_matches_claim_and_subject | Boolean | 0..1 | |
| condition_read_or_claim_expired | Boolean | 0..1 | |
| condition_recurrence_of_resolved_occurrence | Boolean | 0..1 | |
| condition_stop_does_not_release_occurrence | Boolean | 0..1 | |
| condition_verified_contradiction_with_all_supported_types | Boolean | 0..1 | |
| condition_verified_outcome_needs_corrective_authority | Boolean | 0..1 | |

## Invariants

### retained_investigation_deadline_due_after_closure

The exact M14 E085 matches the live investigation duty, original clock, current case revision and continuing custody retained by the administrative E394 closure. A foreign or unreadable deadline cannot change the original hold.

```filament
self.condition_retained_investigation_deadline_due_after_closure = true
```

### all_types_reconciled_and_release_scoped

Verified condition for M32-T18. G32-5.

```filament
self.condition_all_types_reconciled_and_release_scoped = true
```

### compatible_additional_type

Verified condition for M32-T07.

```filament
self.condition_compatible_additional_type = true
```

### corrective_duty_in_progress

Verified condition for M32-T17.

```filament
self.condition_corrective_duty_in_progress = true
```

### evidence_expired_and_investigation_duty_retained

Verified condition for M32-T05. exact occurrence, read attempt and source/deadline revision.

```filament
self.condition_evidence_expired_and_investigation_duty_retained = true
```

### exact_corrective_move_and_provider_result

Verified condition for M32-T16. G32-4.

```filament
self.condition_exact_corrective_move_and_provider_result = true
```

### exact_evidence_deadline_due

Verified condition for M32-T12. Compare the exact occurrence, current M14 obligation and original deadline. The Board case controller must verify an eligible independent recipient and commit the route on that same cut. Missing recipient evidence leaves the original duty and phase active.

```filament
self.condition_exact_evidence_deadline_due = true
```

### exact_independent_read_refused

Verified condition for M32-T15. Match refusal to the same occurrence, source, original claim and absence of effect dispatch; verify the independent successor and exact original duty before committing a Board route. If the successor is unavailable, retain the original duty and phase.

```filament
self.condition_exact_independent_read_refused = true
```

### exact_source_observation_expired

Verified condition for M32-T10. exact original read/claim and source.

```filament
self.condition_exact_source_observation_expired = true
```

### fence_retains_owner

Verified condition for M32-T21.

```filament
self.condition_fence_retains_owner = true
```

### fresh_verified_negative_evidence_for_exact_source

Verified condition for M32-T04. G32-7.

```filament
self.condition_fresh_verified_negative_evidence_for_exact_source = true
```

### independent_provider_read_unreadable

Verified condition for M32-T10. exact original read/claim and source.

```filament
self.condition_independent_provider_read_unreadable = true
```

### independent_read_claim_and_containment_ready

Verified condition for M32-T08. G32-6.

```filament
self.condition_independent_read_claim_and_containment_ready = true
```

### independent_read_retry_within_budget

Verified condition for M32-T11. G32-6, budget and prior-read custody allow retry.

```filament
self.condition_independent_read_retry_within_budget = true
```

### inquiry_closure_authority_and_original_unsettled_duty

Verified condition for M32-T24. G32-8.

```filament
self.condition_inquiry_closure_authority_and_original_unsettled_duty = true
```

### interruption_retains_owner

Verified condition for M32-T21.

```filament
self.condition_interruption_retains_owner = true
```

### original_investigation_due_and_retained

Verified condition for M32-T05. exact occurrence, read attempt and source/deadline revision.

```filament
self.condition_original_investigation_due_and_retained = true
```

### outstanding_obligation_due

Verified condition for M32-T23. same occurrence and current claim.

```filament
self.condition_outstanding_obligation_due = true
```

### owner_interrupted

Verified condition for M32-T23. same occurrence and current claim.

```filament
self.condition_owner_interrupted = true
```

### protected_investigation_duty_still_live_on_exact_cut

Verified condition for M32-T25. exact case revision, epoch, sealed Stop cut and separately live investigation obligation.

```filament
self.condition_protected_investigation_duty_still_live_on_exact_cut = true
```

### provider_and_case_agree

Verified condition for M32-T13, M32-T16. G32-4.

```filament
self.condition_provider_and_case_agree = true
```

### qualified_controls_verified_or_observe_only

Verified condition for M32-T06. G32-3.

```filament
self.condition_qualified_controls_verified_or_observe_only = true
```

### read_evidence_matches_claim_and_subject

Verified condition for M32-T09. exact occurrence source, subject and independent read claim join.

```filament
self.condition_read_evidence_matches_claim_and_subject = true
```

### read_or_claim_expired

Verified condition for M32-T23. same occurrence and current claim.

```filament
self.condition_read_or_claim_expired = true
```

### recurrence_of_resolved_occurrence

Verified condition for M32-T19.

```filament
self.condition_recurrence_of_resolved_occurrence = true
```

### stop_does_not_release_occurrence

Verified condition for M32-T20.

```filament
self.condition_stop_does_not_release_occurrence = true
```

### verified_contradiction_with_all_supported_types

Verified condition for M32-T03. G32-2.

```filament
self.condition_verified_contradiction_with_all_supported_types = true
```

### verified_outcome_needs_corrective_authority

Verified condition for M32-T14. Bind the verified E009 to its original effect, independent read claim and current occurrence, and verify the designated eligible owner before committing a Board route on the same protected cut.

```filament
self.condition_verified_outcome_needs_corrective_authority = true
```

## Operations

### m32_t26_closed_1_1

M32-T26. Read the due event for the exact investigation retained after administrative closure. The inquiry stays Closed and the original claim/hold remains active. M14 owns the route and does not create another obligation.

Pre: retained_investigation_deadline_due_after_closure

### m32_t03_detected_1_1

M32-T03. Read E211 (confirmed, with every supported type). Record no further effect.

Pre: verified_contradiction_with_all_supported_types

### m32_t03_detected_1_2

M32-T03. Read E211 (confirmed, with every supported type). Record no further effect.

Pre: verified_contradiction_with_all_supported_types

### m32_t04_detected_1_1

M32-T04. Read E394 `divergence.closed` (`not_confirmed` with verified negative evidence). record exact negative evidence against the allegation; no containment is lifted

Pre: fresh_verified_negative_evidence_for_exact_source

### m32_t05_detected_1_1

M32-T05. Read E002 `evidence.expired` or E085 `intervention.due` at the persisted K32-1 deadline. retain the `InvestigateSource` duty, exact missing evidence and original deadline; M14 routes it at its due time; no closure, qualification or release

Pre: evidence_expired_and_investigation_duty_retained

### m32_t05_detected_2_1

M32-T05. Read E002 `evidence.expired` or E085 `intervention.due` at the persisted K32-1 deadline. retain the `InvestigateSource` duty, exact missing evidence and original deadline; M14 routes it at its due time; no closure, qualification or release

Pre: original_investigation_due_and_retained

### m32_t24_detected_1_1

M32-T24. Keep the exact active M14 obligation, its current case revision and custody in the same protected closure commit.

Pre: inquiry_closure_authority_and_original_unsettled_duty

### m32_t25_closed_1_1

M32-T25. Read retained duty membership from the sealed Stop cut before using its deadline.

Pre: protected_investigation_duty_still_live_on_exact_cut

### m32_t25_closed_2_1

M32-T25. Return exact active M14 membership immediately to the Board custody cut.

Pre: protected_investigation_duty_still_live_on_exact_cut

### m32_t06_classified_1_1

M32-T06. Read E392 `divergence.contained`. every qualified immediate control: fence each affected generation (E149), hold state-changing work on the case (E146)

Pre: qualified_controls_verified_or_observe_only

### m32_t06_classified_1_2

M32-T06. Read E392 `divergence.contained`. every qualified immediate control: fence each affected generation (E149), hold state-changing work on the case (E146)

Pre: qualified_controls_verified_or_observe_only

### m32_t07_classified_1_1

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_classified_1_2

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_contained_1_1

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_contained_1_2

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_reconciling_1_1

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_reconciling_1_2

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_awaitingevidence_1_1

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_awaitingevidence_1_2

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_routed_1_1

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t07_routed_1_2

M32-T07. Read E211 (a further type on the same occurrence). none; the type set only grows

Pre: compatible_additional_type

### m32_t08_contained_1_1

M32-T08. Read E086 `intervention.claimed` for the independent reconciliation read. read the exact provider subject through read-only source authorization and its applicable bound

Pre: independent_read_claim_and_containment_ready

### m32_t09_reconciling_1_1

M32-T09. Read E001 `evidence.observed`. retain attributable provider evidence for classification

Pre: read_evidence_matches_claim_and_subject

### m32_t10_reconciling_1_1

M32-T10. Read attributable unreadable provider observation or E002 from the read deadline. retain all acquired controls and current read custody

Pre: independent_provider_read_unreadable

### m32_t10_reconciling_2_1

M32-T10. Read attributable unreadable provider observation or E002 from the read deadline. retain all acquired controls and current read custody

Pre: exact_source_observation_expired

### m32_t11_awaitingevidence_1_1

M32-T11. Read E086 (new eligible independent read claim). repeat only the provider read; never resubmit the original mutation

Pre: independent_read_retry_within_budget

### m32_t12_awaitingevidence_1_1

M32-T12. Read E085 only from the exact persisted M14 deadline and live condition. The Board case controller separately commits one original occurrence, retained obligation and independently qualified recipient with stable E393 outbox. If no eligible recipient is verified, keep original custody and do not publish a route.

Pre: exact_evidence_deadline_due

### m32_t13_reconciling_1_1

M32-T13. Read E001 exact source proof, or E009/E006 for the existing protected effect (verified outcome agrees with legal state). record the verified outcome against the case

Pre: provider_and_case_agree

### m32_t13_reconciling_2_1

M32-T13. Read E001 exact source proof, or E009/E006 for the existing protected effect (verified outcome agrees with legal state). record the verified outcome against the case

Pre: provider_and_case_agree

### m32_t13_reconciling_3_1

M32-T13. Read E001 exact source proof, or E009/E006 for the existing protected effect (verified outcome agrees with legal state). record the verified outcome against the case

Pre: provider_and_case_agree

### m32_t14_reconciling_1_1

M32-T14. Read exact E009 requiring a corrective move or decision. The Board case controller commits the original occurrence and outstanding obligation to the independently verified recipient before publishing one E393; unavailable owner evidence retains original custody.

Pre: verified_outcome_needs_corrective_authority

### m32_t15_reconciling_1_1

M32-T15. Retain the exact source refusal and original custody. The Board case controller alone commits any authenticated replacement route and one stable E393 outbox. A source refusal or missing recipient supplies no route.

Pre: exact_independent_read_refused

### m32_t16_routed_1_1

M32-T16. Read E161 `turn.move_recorded` (the corrective move) or E009. Record no further effect.

Pre: exact_corrective_move_and_provider_result

### m32_t16_routed_2_1

M32-T16. Read E161 `turn.move_recorded` (the corrective move) or E009. Record no further effect.

Pre: provider_and_case_agree

### m32_t17_routed_1_1

M32-T17. Read E159, E160 (the owner is working the corrective move). Record no further effect.

Pre: corrective_duty_in_progress

### m32_t17_routed_2_1

M32-T17. Read E159, E160 (the owner is working the corrective move). Record no further effect.

Pre: corrective_duty_in_progress

### m32_t18_resolved_1_1

M32-T18. Read E394 (`resolved`). lift the controls applied in T06; send required notifications

Pre: all_types_reconciled_and_release_scoped

### m32_t19_resolved_1_1

M32-T19. Read E211 (the discrepancy is observed again after resolution). Record no further effect.

Pre: recurrence_of_resolved_occurrence

### m32_t19_resolved_1_2

M32-T19. Read E211 (the discrepancy is observed again after resolution). Record no further effect.

Pre: recurrence_of_resolved_occurrence

### m32_t20_detected_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_detected_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_classified_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_classified_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_contained_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_contained_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_reconciling_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_reconciling_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_awaitingevidence_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_awaitingevidence_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_routed_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_routed_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_resolved_1_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t20_resolved_2_1

M32-T20. Read E209 `stop.requested`, E210 `stop.decided`. none (M30 reads this occurrence as an open obligation)

Pre: stop_does_not_release_occurrence

### m32_t21_detected_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_detected_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_detected_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_classified_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_classified_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_classified_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_contained_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_contained_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_contained_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_reconciling_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_reconciling_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_reconciling_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_awaitingevidence_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_awaitingevidence_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_awaitingevidence_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_routed_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_routed_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_routed_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t21_resolved_1_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_resolved_1_2

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: interruption_retains_owner

### m32_t21_resolved_2_1

M32-T21. Read E162 `turn.interrupted`, E149 `session.fenced`. none; the occurrence keeps its owner

Pre: fence_retains_owner

### m32_t23_detected_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_detected_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_detected_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_detected_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_classified_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_classified_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_classified_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_classified_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_contained_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_contained_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_contained_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_contained_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_reconciling_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_reconciling_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_reconciling_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_reconciling_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_awaitingevidence_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_awaitingevidence_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_awaitingevidence_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_awaitingevidence_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_routed_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_routed_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_routed_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_routed_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_resolved_1_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: read_or_claim_expired

### m32_t23_resolved_2_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: outstanding_obligation_due

### m32_t23_resolved_3_1

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

### m32_t23_resolved_3_2

M32-T23. Read Lost read, timeout or owner withdrawal outside a waiting-evidence step. Keep every retained type and effect hold. Expiry records and routes the one remaining obligation; no cleanup by timeout alone.

Pre: owner_interrupted

## States

| State | Description |
|---|---|
| Detected | An exact observation awaits confirmation or named investigation |
| Classified | Verified classifications retain every supported discrepancy |
| Contained | Qualified controls are recorded with independent ownership |
| Reconciling | Named independent authority reads the exact provider scope |
| AwaitingEvidence | Original containment remains while qualified evidence is unavailable |
| Routed | The governing obligation or corrective move has an owner |
| Resolved | The exact discrepancy has an independently verified disposition |
| Closed | The inquiry has an exact closure and any live duty remains separately recorded |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Closed | Closed | m32_t26_closed_1_1 | retained_investigation_deadline_due_after_closure | |
| Detected | Classified | m32_t03_detected_1_1 | verified_contradiction_with_all_supported_types | |
| Detected | Classified | m32_t03_detected_1_2 | verified_contradiction_with_all_supported_types | |
| Detected | Closed | m32_t04_detected_1_1 | fresh_verified_negative_evidence_for_exact_source | |
| Detected | Detected | m32_t05_detected_1_1 | evidence_expired_and_investigation_duty_retained | |
| Detected | Detected | m32_t05_detected_2_1 | original_investigation_due_and_retained | |
| Detected | Closed | m32_t24_detected_1_1 | inquiry_closure_authority_and_original_unsettled_duty | |
| Closed | Closed | m32_t25_closed_1_1 | protected_investigation_duty_still_live_on_exact_cut | |
| Closed | Closed | m32_t25_closed_2_1 | protected_investigation_duty_still_live_on_exact_cut | |
| Classified | Contained | m32_t06_classified_1_1 | qualified_controls_verified_or_observe_only | |
| Classified | Contained | m32_t06_classified_1_2 | qualified_controls_verified_or_observe_only | |
| Classified | Classified | m32_t07_classified_1_1 | compatible_additional_type | |
| Classified | Classified | m32_t07_classified_1_2 | compatible_additional_type | |
| Contained | Classified | m32_t07_contained_1_1 | compatible_additional_type | |
| Contained | Classified | m32_t07_contained_1_2 | compatible_additional_type | |
| Reconciling | Classified | m32_t07_reconciling_1_1 | compatible_additional_type | |
| Reconciling | Classified | m32_t07_reconciling_1_2 | compatible_additional_type | |
| AwaitingEvidence | Classified | m32_t07_awaitingevidence_1_1 | compatible_additional_type | |
| AwaitingEvidence | Classified | m32_t07_awaitingevidence_1_2 | compatible_additional_type | |
| Routed | Classified | m32_t07_routed_1_1 | compatible_additional_type | |
| Routed | Classified | m32_t07_routed_1_2 | compatible_additional_type | |
| Contained | Reconciling | m32_t08_contained_1_1 | independent_read_claim_and_containment_ready | |
| Reconciling | Reconciling | m32_t09_reconciling_1_1 | read_evidence_matches_claim_and_subject | |
| Reconciling | AwaitingEvidence | m32_t10_reconciling_1_1 | independent_provider_read_unreadable | |
| Reconciling | AwaitingEvidence | m32_t10_reconciling_2_1 | exact_source_observation_expired | |
| AwaitingEvidence | Reconciling | m32_t11_awaitingevidence_1_1 | independent_read_retry_within_budget | |
| AwaitingEvidence | Routed | m32_t12_awaitingevidence_1_1 | exact_evidence_deadline_due | |
| Reconciling | Resolved | m32_t13_reconciling_1_1 | provider_and_case_agree | |
| Reconciling | Resolved | m32_t13_reconciling_2_1 | provider_and_case_agree | |
| Reconciling | Resolved | m32_t13_reconciling_3_1 | provider_and_case_agree | |
| Reconciling | Routed | m32_t14_reconciling_1_1 | verified_outcome_needs_corrective_authority | |
| Reconciling | Routed | m32_t15_reconciling_1_1 | exact_independent_read_refused | |
| Routed | Resolved | m32_t16_routed_1_1 | exact_corrective_move_and_provider_result | |
| Routed | Resolved | m32_t16_routed_2_1 | provider_and_case_agree | |
| Routed | Routed | m32_t17_routed_1_1 | corrective_duty_in_progress | |
| Routed | Routed | m32_t17_routed_2_1 | corrective_duty_in_progress | |
| Resolved | Closed | m32_t18_resolved_1_1 | all_types_reconciled_and_release_scoped | |
| Resolved | Classified | m32_t19_resolved_1_1 | recurrence_of_resolved_occurrence | |
| Resolved | Classified | m32_t19_resolved_1_2 | recurrence_of_resolved_occurrence | |
| Detected | Detected | m32_t20_detected_1_1 | stop_does_not_release_occurrence | |
| Detected | Detected | m32_t20_detected_2_1 | stop_does_not_release_occurrence | |
| Classified | Classified | m32_t20_classified_1_1 | stop_does_not_release_occurrence | |
| Classified | Classified | m32_t20_classified_2_1 | stop_does_not_release_occurrence | |
| Contained | Contained | m32_t20_contained_1_1 | stop_does_not_release_occurrence | |
| Contained | Contained | m32_t20_contained_2_1 | stop_does_not_release_occurrence | |
| Reconciling | Reconciling | m32_t20_reconciling_1_1 | stop_does_not_release_occurrence | |
| Reconciling | Reconciling | m32_t20_reconciling_2_1 | stop_does_not_release_occurrence | |
| AwaitingEvidence | AwaitingEvidence | m32_t20_awaitingevidence_1_1 | stop_does_not_release_occurrence | |
| AwaitingEvidence | AwaitingEvidence | m32_t20_awaitingevidence_2_1 | stop_does_not_release_occurrence | |
| Routed | Routed | m32_t20_routed_1_1 | stop_does_not_release_occurrence | |
| Routed | Routed | m32_t20_routed_2_1 | stop_does_not_release_occurrence | |
| Resolved | Resolved | m32_t20_resolved_1_1 | stop_does_not_release_occurrence | |
| Resolved | Resolved | m32_t20_resolved_2_1 | stop_does_not_release_occurrence | |
| Detected | Detected | m32_t21_detected_1_1 | interruption_retains_owner | |
| Detected | Detected | m32_t21_detected_1_2 | interruption_retains_owner | |
| Detected | Detected | m32_t21_detected_2_1 | fence_retains_owner | |
| Classified | Classified | m32_t21_classified_1_1 | interruption_retains_owner | |
| Classified | Classified | m32_t21_classified_1_2 | interruption_retains_owner | |
| Classified | Classified | m32_t21_classified_2_1 | fence_retains_owner | |
| Contained | Contained | m32_t21_contained_1_1 | interruption_retains_owner | |
| Contained | Contained | m32_t21_contained_1_2 | interruption_retains_owner | |
| Contained | Contained | m32_t21_contained_2_1 | fence_retains_owner | |
| Reconciling | Reconciling | m32_t21_reconciling_1_1 | interruption_retains_owner | |
| Reconciling | Reconciling | m32_t21_reconciling_1_2 | interruption_retains_owner | |
| Reconciling | Reconciling | m32_t21_reconciling_2_1 | fence_retains_owner | |
| AwaitingEvidence | AwaitingEvidence | m32_t21_awaitingevidence_1_1 | interruption_retains_owner | |
| AwaitingEvidence | AwaitingEvidence | m32_t21_awaitingevidence_1_2 | interruption_retains_owner | |
| AwaitingEvidence | AwaitingEvidence | m32_t21_awaitingevidence_2_1 | fence_retains_owner | |
| Routed | Routed | m32_t21_routed_1_1 | interruption_retains_owner | |
| Routed | Routed | m32_t21_routed_1_2 | interruption_retains_owner | |
| Routed | Routed | m32_t21_routed_2_1 | fence_retains_owner | |
| Resolved | Resolved | m32_t21_resolved_1_1 | interruption_retains_owner | |
| Resolved | Resolved | m32_t21_resolved_1_2 | interruption_retains_owner | |
| Resolved | Resolved | m32_t21_resolved_2_1 | fence_retains_owner | |
| Detected | Detected | m32_t23_detected_1_1 | read_or_claim_expired | |
| Detected | Detected | m32_t23_detected_2_1 | outstanding_obligation_due | |
| Detected | Detected | m32_t23_detected_3_1 | owner_interrupted | |
| Detected | Detected | m32_t23_detected_3_2 | owner_interrupted | |
| Classified | Classified | m32_t23_classified_1_1 | read_or_claim_expired | |
| Classified | Classified | m32_t23_classified_2_1 | outstanding_obligation_due | |
| Classified | Classified | m32_t23_classified_3_1 | owner_interrupted | |
| Classified | Classified | m32_t23_classified_3_2 | owner_interrupted | |
| Contained | Contained | m32_t23_contained_1_1 | read_or_claim_expired | |
| Contained | Contained | m32_t23_contained_2_1 | outstanding_obligation_due | |
| Contained | Contained | m32_t23_contained_3_1 | owner_interrupted | |
| Contained | Contained | m32_t23_contained_3_2 | owner_interrupted | |
| Reconciling | Reconciling | m32_t23_reconciling_1_1 | read_or_claim_expired | |
| Reconciling | Reconciling | m32_t23_reconciling_2_1 | outstanding_obligation_due | |
| Reconciling | Reconciling | m32_t23_reconciling_3_1 | owner_interrupted | |
| Reconciling | Reconciling | m32_t23_reconciling_3_2 | owner_interrupted | |
| AwaitingEvidence | AwaitingEvidence | m32_t23_awaitingevidence_1_1 | read_or_claim_expired | |
| AwaitingEvidence | AwaitingEvidence | m32_t23_awaitingevidence_2_1 | outstanding_obligation_due | |
| AwaitingEvidence | AwaitingEvidence | m32_t23_awaitingevidence_3_1 | owner_interrupted | |
| AwaitingEvidence | AwaitingEvidence | m32_t23_awaitingevidence_3_2 | owner_interrupted | |
| Routed | Routed | m32_t23_routed_1_1 | read_or_claim_expired | |
| Routed | Routed | m32_t23_routed_2_1 | outstanding_obligation_due | |
| Routed | Routed | m32_t23_routed_3_1 | owner_interrupted | |
| Routed | Routed | m32_t23_routed_3_2 | owner_interrupted | |
| Resolved | Resolved | m32_t23_resolved_1_1 | read_or_claim_expired | |
| Resolved | Resolved | m32_t23_resolved_2_1 | outstanding_obligation_due | |
| Resolved | Resolved | m32_t23_resolved_3_1 | owner_interrupted | |
| Resolved | Resolved | m32_t23_resolved_3_2 | owner_interrupted | |

## Admission and replay

- T01 admits only an attributable original observation. T02 and T22 implement duplicate, foreign or stale input checks before transition selection.
- M14 publishes E084. M26/M27 alone publish E146/E149 for their qualified controls; M32 requests those operations and consumes their owner receipts. Read-only reconciliation needs its own M14 claim, with no M31 mutation spend.
- Administrative E394 closure keeps exact live M14 investigation membership on the current protected case revision. M30 reads that record immediately, independently of E085 or any elapsed clock.

- **M32-T01** (none). E211 `divergence.recorded` (first observation), or E003 `evidence.conflicted`, or E008 `effect.uncertain`. Board or Runtime. G32-1. Detected
- **M32-T02** (none). the same observation again (same occurrence id). any. (existing occurrence). none; not a new occurrence
- **M32-T22** any non-terminal. Exact duplicate, stale revision, wrong actor or unsupported event. Board. exact replay returns stored decision; conflict or missing guard refuses. same

## Authority and scope


For assigned activity the protected observation joins the exact original case kind and revision, role declaration and task kind, assignment epoch and applicable generation. Foreign role, kind or case evidence can support an attributable divergence finding when the expected and actual records identify the mismatch. It cannot authorize a corrective move, release or transfer. The independent reconciliation reviewer derives capabilities from the current role and task-kind declarations and exact claim and remains separate from the original actor. Non-assignment investigation records retain their explicit owner and scope without inventing a role, task kind or case.


## Guard evidence catalogue

- **G32-1**. The observation names the case revision, a stable event or artifact identity and the affected obligation. observation record. not recorded as an occurrence
- **G32-2**. A provider observation contradicts the recorded lifecycle state, moves or required evidence. An unreadable source alone is not a divergence (FR-019). provider adapters; Board. stay Detected (T05)
- **G32-3**. For each type, the exact producer, evidence format, implementation build and policy revision are qualified for that control, and each applied control has a receipt. An empty control set is valid only when the retained types are explicitly observe-only. M76 qualification record; M26/M27 and Board control receipts. no new control from that type; keep any controls already applied
- **G32-4**. Provider readback and the case record agree for the exact occurrence and all facts being settled, or the separately authorized corrective move has an exact verified outcome. provider adapter; Board, with M31 receipt when a mutation was required. stay
- **G32-5**. Every retained type has its required reconciliation done and no other occurrence still owns a control targeted for release. Board compare and commit over occurrence, case and control references. stay Resolved
- **G32-6**. A named independent principal has a current claim tied to this occurrence, separate from the original mutator, with authority to read the exact provider scope. Every qualified immediate control has verified readback, or none were applicable. Board and M14 claim record; provider read authority. hold with a missing-claim/containment reason; no provider side effect
- **G32-7**. An attributable fresh read against the exact affected source, immutable subject and expected case revision proves the alleged discrepancy absent. Silence, unreadability and an observation from another source or revision are not negative evidence.. owning provider readback and exact Board case compare. remain Detected
- **G32-8**. The Board case controller compares an explicit independent inquiry-closure authorization with occurrence, originating observation, case revision/epoch and continuing obligation. A protected Board record in that same cut names the `InvestigateSource` ID, owner, exact missing evidence, deadline and unsettled Stop hold. No retained controls or unresolved original mutation can be retired by this row.. authorized case/custody disposition; M14 duty receipt; protected Board membership readback. remain Detected; preserve original unresolved duty or hold

## Operating clocks

- **K32-1 awaiting-evidence bound**. M14. Exact persisted `due_at` from the applicable intervention declaration. No global guessed duration; the named M14 owner must supply any missing finite bound and intervention budget before automatic action. Expiry routes E393/E090 without lifting existing containment.

## Decision and compatibility notes



## Protected operating records

M14 reads the original committed E393 route and E394 closure as evidence, pinned to the exact occurrence, obligation, recipient and disposition. Replay returns the original evidence. Neither event creates an E086 claim, creates a second obligation or settles terminal accounting. Administrative E394 or a still-unknown E009 leaves the persisted M14 deadline and active Stop hold intact. Only M14's scoped settlement, or its verified authorised transfer with a successor and original disposition, can end the original clock.

One occurrence keeps every type it supports. The routing label is the first in this order; it erases none.

For Detected, the deadline yields T05 with the same investigation duty; for AwaitingEvidence it yields T12 and retains current custody. An administrative T24 publication never settles the M14 duty. Its E394 disposition references the separately authorized closure receipt with exact occurrence and protected duty IDs, while `controls_lifted` is empty. Before committing T24, Board compares and durably retains that duty on the current case revision as active custody. Its protected record binds exact M14 obligation ID, originating observation and occurrence, case ID/current revision and assignment epoch, active custody state and owner, missing source/revision evidence, and separately the owner's future deadline. The sealed M30 cut reads that exact record immediately on the closing revision, independent of any future E085. Unreadable membership remains a named custody/evidence hold. M30 applies its independent release rules, including any exact authorized adoption, without treating the closed inquiry as settlement.

D-068 leaves activation of each enforcement row with the qualification authority. Without that record the machine operates in observe-only mode for that type, including authority and effect. The recommended first candidates are authority and effect. This conservative configuration does not weaken controls already owned by another machine or decline a mandatory M31 uncertainty hold. D-085 makes the occurrence the sole operator view of rejected M55 inputs. First classification honors the strongest same-occurrence routing order, preserving all material controls and evidence even when the routing label later changes.

## Actor authority

- **assigned_role** Assigned role. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board** Board. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_action_controller** Board action controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_case_controller** Board case controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_deadline_evaluator** Board deadline evaluator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_harness** Native harness. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_stop_hook** Native Stop hook. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **original_source_adapter** Original source adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **owning_source_adapter** Owning source adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **provider_adapter** Provider adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **reconciliation_controller** Reconciliation controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime** Runtime. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_after_board_decision** Runtime after Board decision. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_authority** Runtime authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **source_authorization_owner** Source authorization owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **source_clock** Source clock. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.

## Qualification and migration

- **ix-board `reconcile`**. Consolidated here
- **dev-team FR-019 “Divergence” section**. Keep role-facing type names and routing concepts. Board publishes the normative operating table and qualified controller, and dev-team consumes the published version.
- **ix-runtime order recovery**. Production operations bind to T08 to T16 and to M14, M24
- **ix-runtime tracing, `policy-check`, `policy-sentinel`, `guarded-*`**. Kept as producers of E211 and of the controls in T06
- **ix-runtime `stop-decision` question `stop_divergence`**. Diagnostic only; may produce an observation (T01), never a control
- **ix-board stalls, logjam**. Timing observations feed T01; improvement measurement stays in M66
- **Unreadable provider, no contradictory evidence, and original M14 deadline expires**. T05 keeps the source unknown and the named `InvestigateSource` duty pending. No new qualified containment from unknown evidence.
- **Authorized administrative closure while source is still unreadable**. T24 requires the exact protected continuing duty and separate closure authorization. T25 presents original source, owner, deadline and disposition to Stop; the duty remains unsettled until proper readback.
- **Fresh read proves absence of exact alleged discrepancy**. T04 may close based on the matched negative evidence.
- **Authority plus scope plus effect mismatch**. Preserve all three classifications. Apply only qualified immediate controls before independent readback.
- **Same occurrence replicated or delivered twice**. One occurrence, one set of claims and no repeated control.
- **Independent read shows unknown mutation outcome**. Keep original M31 custody and escalate only via the recorded obligation.
- **Distinct divergence owns the same hold**. Resolving this occurrence cannot release the other control.
- **Corrective operation is needed**. Board selects an explicit move and M31 reserves a new authorized intent only if the original effect permits it.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/unknown-closure-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. Provider and native qualification require independent evidence.
