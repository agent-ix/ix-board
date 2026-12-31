---
id: M31
title: "M31 Protected effect"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/m31_reserve_cut
  - type: consumes
    target: ix://agent-ix/ix-board/m31_dispatch_claim_request
  - type: consumes
    target: ix://agent-ix/ix-board/m31_dispatch_claim_readback
  - type: raises
    target: ix://agent-ix/ix-board/E391
  - type: references
    target: ix://agent-ix/ix-board/subject_m31
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E003
  - type: consumes
    target: ix://agent-ix/dev-team/E004
  - type: consumes
    target: ix://agent-ix/dev-team/E005
  - type: consumes
    target: ix://agent-ix/dev-team/E006
  - type: consumes
    target: ix://agent-ix/dev-team/E007
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/dev-team/E084
  - type: consumes
    target: ix://agent-ix/ix-board/E085
  - type: consumes
    target: ix://agent-ix/ix-runtime/E149
  - type: consumes
    target: ix://agent-ix/ix-board/E158
  - type: consumes
    target: ix://agent-ix/ix-board/E159
  - type: consumes
    target: ix://agent-ix/dev-team/E160
  - type: consumes
    target: ix://agent-ix/ix-board/E161
  - type: consumes
    target: ix://agent-ix/ix-runtime/E162
  - type: consumes
    target: ix://agent-ix/ix-board/E185
  - type: consumes
    target: ix://agent-ix/ix-board/E187
  - type: consumes
    target: ix://agent-ix/ix-board/E191
  - type: consumes
    target: ix://agent-ix/ix-board/E200
  - type: consumes
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/dev-team/E211
  - type: consumes
    target: ix://agent-ix/ix-runtime/E384
  - type: consumes
    target: ix://agent-ix/ix-board/E391
  - type: consumes
    target: ix://agent-ix/ix-board/m31_adapter_admission
  - type: consumes
    target: ix://agent-ix/ix-board/m31_admission_decision
  - type: consumes
    target: ix://agent-ix/ix-board/m31_authorization_decision
  - type: consumes
    target: ix://agent-ix/ix-board/m31_compare_and_commit
  - type: consumes
    target: ix://agent-ix/ix-board/m31_k31_1
  - type: consumes
    target: ix://agent-ix/ix-board/m31_k31_2
  - type: consumes
    target: ix://agent-ix/ix-board/m31_reserve_decision
  - type: raises
    target: ix://agent-ix/ix-board/E161
  - type: raises
    target: ix://agent-ix/dev-team/E211
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1592
  subject: ix://agent-ix/ix-board/subject_m31
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Proposed
  terminal_states: ["Committed","Refused","Abandoned"]
  actors:
    - id: assigned_role
      authority: ix://agent-ix/ix-runtime/M29
    - id: authorized_launcher
      authority: ix://agent-ix/ix-board/FR-1592
    - id: authorized_native_dispatcher
      authority: ix://agent-ix/ix-board/FR-1592
    - id: authorized_operator
      authority: ix://agent-ix/ix-board/FR-1592
    - id: board
      authority: ix://agent-ix/ix-board/FR-1592
    - id: board_after_linear_readback
      authority: ix://agent-ix/ix-board/FR-1592
    - id: board_case_controller
      authority: ix://agent-ix/ix-board/FR-1592
    - id: board_deadline_evaluator
      authority: ix://agent-ix/ix-board/FR-1592
    - id: board_protected_clock
      authority: ix://agent-ix/ix-board/FR-1592
    - id: controller
      authority: ix://agent-ix/ix-board/FR-1592
    - id: designated_provider_adapter
      authority: ix://agent-ix/ix-board/FR-1592
    - id: git_hub_adapter
      authority: ix://agent-ix/ix-board/FR-1592
    - id: linear_adapter
      authority: ix://agent-ix/ix-board/FR-1592
    - id: native_harness
      authority: ix://agent-ix/ix-board/FR-1592
    - id: owning_source_adapter
      authority: ix://agent-ix/ix-board/FR-1592
    - id: provider_adapter
      authority: ix://agent-ix/ix-board/FR-1592
    - id: reconciliation_controller
      authority: ix://agent-ix/ix-board/FR-1592
    - id: runtime
      authority: ix://agent-ix/ix-board/FR-1592
    - id: runtime_authority
      authority: ix://agent-ix/ix-runtime/M26
  transitions:
    - id: m31_t33_reserved_1_1
      operation: m31_t33_reserved_1_1
      event: ix://agent-ix/ix-board/E391
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t34_submitted_1_1
      operation: m31_t34_submitted_1_1
      event: ix://agent-ix/dev-team/E005
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t09_dispatching_1_1
      operation: m31_t09_dispatching_1_1
      event: ix://agent-ix/ix-board/m31_k31_2
      actor: board_protected_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t35_dispatching_1_1
      operation: m31_t35_dispatching_1_1
      event: ix://agent-ix/ix-board/m31_k31_2
      actor: board_protected_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t35_reserved_1_1
      operation: m31_t35_reserved_1_1
      event: ix://agent-ix/ix-board/m31_k31_2
      actor: board_protected_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t02_proposed_1_1
      operation: m31_t02_proposed_1_1
      event: ix://agent-ix/dev-team/E004
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t03_proposed_1_1
      operation: m31_t03_proposed_1_1
      event: ix://agent-ix/ix-board/m31_authorization_decision
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t04_authorized_1_1
      operation: m31_t04_authorized_1_1
      event: ix://agent-ix/ix-board/m31_reserve_cut
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: ["ix://agent-ix/ix-board/E391"]
    - id: m31_t05_authorized_1_1
      operation: m31_t05_authorized_1_1
      event: ix://agent-ix/ix-board/m31_reserve_decision
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t06_authorized_1_1
      operation: m31_t06_authorized_1_1
      event: ix://agent-ix/ix-board/m31_k31_1
      actor: board_protected_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t07_reserved_1_1
      operation: m31_t07_reserved_1_1
      event: ix://agent-ix/ix-board/m31_adapter_admission
      actor: designated_provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-2"]
      emitted_events: []
    - id: m31_t08_reserved_1_1
      operation: m31_t08_reserved_1_1
      event: ix://agent-ix/ix-board/m31_admission_decision
      actor: board_case_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t09_reserved_1_1
      operation: m31_t09_reserved_1_1
      event: ix://agent-ix/ix-board/m31_k31_2
      actor: board_protected_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t10_dispatching_1_1
      operation: m31_t10_dispatching_1_1
      event: ix://agent-ix/ix-board/m31_dispatch_claim_request
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-2"]
      emitted_events: []
    - id: m31_t11_dispatching_1_1
      operation: m31_t11_dispatching_1_1
      event: ix://agent-ix/dev-team/E007
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-2"]
      emitted_events: []
    - id: m31_t12_dispatching_1_1
      operation: m31_t12_dispatching_1_1
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t13_dispatching_1_1
      operation: m31_t13_dispatching_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t13_dispatching_1_2
      operation: m31_t13_dispatching_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t13_submitted_1_1
      operation: m31_t13_submitted_1_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t13_submitted_1_2
      operation: m31_t13_submitted_1_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t14_submitted_1_1
      operation: m31_t14_submitted_1_1
      event: ix://agent-ix/ix-board/E191
      actor: board_after_linear_readback
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t14_submitted_2_1
      operation: m31_t14_submitted_2_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t14_submitted_3_1
      operation: m31_t14_submitted_3_1
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t14_submitted_4_1
      operation: m31_t14_submitted_4_1
      event: ix://agent-ix/ix-board/E185
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t14_submitted_5_1
      operation: m31_t14_submitted_5_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t14_submitted_6_1
      operation: m31_t14_submitted_6_1
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t15_submitted_1_1
      operation: m31_t15_submitted_1_1
      event: ix://agent-ix/dev-team/E007
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t15_submitted_2_1
      operation: m31_t15_submitted_2_1
      event: ix://agent-ix/ix-board/E200
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t16_submitted_1_1
      operation: m31_t16_submitted_1_1
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t16_readingback_1_1
      operation: m31_t16_readingback_1_1
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t17_readingback_1_1
      operation: m31_t17_readingback_1_1
      event: ix://agent-ix/dev-team/E006
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: []
    - id: m31_t18_readingback_1_1
      operation: m31_t18_readingback_1_1
      event: ix://agent-ix/dev-team/E003
      actor: controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E211"]
    - id: m31_t18_readingback_2_1
      operation: m31_t18_readingback_2_1
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E211"]
    - id: m31_t19_verified_1_1
      operation: m31_t19_verified_1_1
      event: ix://agent-ix/ix-board/m31_compare_and_commit
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-3"]
      emitted_events: ["ix://agent-ix/ix-board/E161"]
    - id: m31_t20_verified_1_1
      operation: m31_t20_verified_1_1
      event: ix://agent-ix/dev-team/E003
      actor: controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: ["ix://agent-ix/dev-team/E211"]
    - id: m31_t21_commitunknown_1_1
      operation: m31_t21_commitunknown_1_1
      event: ix://agent-ix/dev-team/E211
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t21_commitunknown_1_2
      operation: m31_t21_commitunknown_1_2
      event: ix://agent-ix/dev-team/E211
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t22_reconciling_1_1
      operation: m31_t22_reconciling_1_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t23_reconciling_1_1
      operation: m31_t23_reconciling_1_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t24_reconciling_1_1
      operation: m31_t24_reconciling_1_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t25_reconciling_1_1
      operation: m31_t25_reconciling_1_1
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t25_reconciling_2_1
      operation: m31_t25_reconciling_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t26committed_reconciling_1_1
      operation: m31_t26committed_reconciling_1_1
      event: ix://agent-ix/ix-board/E161
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t26abandoned_reconciling_1_1
      operation: m31_t26abandoned_reconciling_1_1
      event: ix://agent-ix/ix-board/E161
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t28_proposed_1_1
      operation: m31_t28_proposed_1_1
      event: ix://agent-ix/ix-board/E158
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t28_proposed_2_1
      operation: m31_t28_proposed_2_1
      event: ix://agent-ix/ix-board/E159
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t28_authorized_1_1
      operation: m31_t28_authorized_1_1
      event: ix://agent-ix/ix-board/E158
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t28_authorized_2_1
      operation: m31_t28_authorized_2_1
      event: ix://agent-ix/ix-board/E159
      actor: board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t29_reserved_1_1
      operation: m31_t29_reserved_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_dispatching_1_1
      operation: m31_t29_dispatching_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_submitted_1_1
      operation: m31_t29_submitted_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_readingback_1_1
      operation: m31_t29_readingback_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_commitunknown_1_1
      operation: m31_t29_commitunknown_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_verified_1_1
      operation: m31_t29_verified_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t29_reconciling_1_1
      operation: m31_t29_reconciling_1_1
      event: ix://agent-ix/dev-team/E160
      actor: assigned_role
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m31_t31_proposed_1_1
      operation: m31_t31_proposed_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_proposed_1_2
      operation: m31_t31_proposed_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_proposed_1_3
      operation: m31_t31_proposed_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_proposed_2_1
      operation: m31_t31_proposed_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_proposed_3_1
      operation: m31_t31_proposed_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_proposed_3_2
      operation: m31_t31_proposed_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_1_1
      operation: m31_t31_authorized_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_1_2
      operation: m31_t31_authorized_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_1_3
      operation: m31_t31_authorized_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_2_1
      operation: m31_t31_authorized_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_3_1
      operation: m31_t31_authorized_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_authorized_3_2
      operation: m31_t31_authorized_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_1_1
      operation: m31_t31_reserved_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_1_2
      operation: m31_t31_reserved_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_1_3
      operation: m31_t31_reserved_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_2_1
      operation: m31_t31_reserved_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_3_1
      operation: m31_t31_reserved_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t31_reserved_3_2
      operation: m31_t31_reserved_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-1"]
      emitted_events: []
    - id: m31_t32_dispatching_1_1
      operation: m31_t32_dispatching_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_dispatching_1_2
      operation: m31_t32_dispatching_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_dispatching_1_3
      operation: m31_t32_dispatching_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_dispatching_2_1
      operation: m31_t32_dispatching_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_dispatching_3_1
      operation: m31_t32_dispatching_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_dispatching_3_2
      operation: m31_t32_dispatching_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_1_1
      operation: m31_t32_submitted_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_1_2
      operation: m31_t32_submitted_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_1_3
      operation: m31_t32_submitted_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_2_1
      operation: m31_t32_submitted_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_3_1
      operation: m31_t32_submitted_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_submitted_3_2
      operation: m31_t32_submitted_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_1_1
      operation: m31_t32_readingback_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_1_2
      operation: m31_t32_readingback_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_1_3
      operation: m31_t32_readingback_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_2_1
      operation: m31_t32_readingback_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_3_1
      operation: m31_t32_readingback_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_readingback_3_2
      operation: m31_t32_readingback_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_1_1
      operation: m31_t32_commitunknown_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_1_2
      operation: m31_t32_commitunknown_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_1_3
      operation: m31_t32_commitunknown_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_2_1
      operation: m31_t32_commitunknown_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_3_1
      operation: m31_t32_commitunknown_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_commitunknown_3_2
      operation: m31_t32_commitunknown_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_1_1
      operation: m31_t32_verified_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_1_2
      operation: m31_t32_verified_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_1_3
      operation: m31_t32_verified_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_2_1
      operation: m31_t32_verified_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_3_1
      operation: m31_t32_verified_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_verified_3_2
      operation: m31_t32_verified_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_1_1
      operation: m31_t32_reconciling_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_1_2
      operation: m31_t32_reconciling_1_2
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_1_3
      operation: m31_t32_reconciling_1_3
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_2_1
      operation: m31_t32_reconciling_2_1
      event: ix://agent-ix/ix-runtime/E149
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_3_1
      operation: m31_t32_reconciling_3_1
      event: ix://agent-ix/ix-runtime/E162
      actor: native_harness
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
    - id: m31_t32_reconciling_3_2
      operation: m31_t32_reconciling_3_2
      event: ix://agent-ix/ix-runtime/E162
      actor: runtime
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/ix-board/FR-1592-AC-4"]
      emitted_events: []
  guards:
    - clause: exact_committed_e391_readback
      evidence:
        - fact: ix://agent-ix/ix-board/E391
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/m31_reserve_cut
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: wait-for-evidence
    - clause: original_attributable_dispatch_readback
      evidence:
        - fact: ix://agent-ix/dev-team/E005
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: expired_reservation_with_unresolved_claim
      evidence:
        - fact: ix://agent-ix/ix-board/m31_k31_2
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: acknowledgement_matches_exact_attempt
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: atomic_current_and_unused_dispatch_claim
      evidence:
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_request
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/m31_adapter_admission
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/E391
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: authorized_cancel_and_no_dispatch_claim
      evidence:
        - fact: ix://agent-ix/ix-runtime/E384
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: authorized_cancel_with_possible_dispatch
      evidence:
        - fact: ix://agent-ix/ix-runtime/E384
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: caller_grant_revision_and_guards_all_true
      evidence:
        - fact: ix://agent-ix/dev-team/E004
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/E159
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E160
          authority: ix://agent-ix/ix-runtime/M29
      on_unknown: refuse
    - clause: commit_compare_failed
      evidence:
        - fact: ix://agent-ix/dev-team/E003
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: competing_intent_shares_unresolved_key
      evidence:
        - fact: ix://agent-ix/dev-team/E160
          authority: ix://agent-ix/ix-runtime/M29
      on_unknown: refuse
    - clause: correction_proof_settles_absence_or_rollback
      evidence:
        - fact: ix://agent-ix/ix-board/E161
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: correction_settles_applied_intent
      evidence:
        - fact: ix://agent-ix/ix-board/E161
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: different_verified_outcome_needs_correction
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_applied_provider_outcome
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: exact_e391_original_e160_e004_active_grant_and_unused_admission
      evidence:
        - fact: ix://agent-ix/ix-board/m31_adapter_admission
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/E391
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E004
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E160
          authority: ix://agent-ix/ix-runtime/M29
      on_unknown: wait-for-evidence
    - clause: exact_intent_expiry_before_dispatch
      evidence:
        - fact: ix://agent-ix/ix-board/m31_k31_1
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_original_close_readback_for_claim
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_original_provider_merge_for_claim
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_reconciliation_obligation_due
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_reservation_expiry_with_no_dispatch_claim_and_seal
      evidence:
        - fact: ix://agent-ix/ix-board/m31_k31_2
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: exact_uncertain_intent_and_read_claim
      evidence:
        - fact: ix://agent-ix/dev-team/E211
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/E086
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: reconcile
    - clause: false_or_unknown_before_adapter_admission
      evidence:
        - fact: ix://agent-ix/ix-board/m31_authorization_decision
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: generation_fenced_and_no_dispatch_claim
      evidence:
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: generation_fenced_with_possible_dispatch
      evidence:
        - fact: ix://agent-ix/ix-runtime/E149
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: reconcile
    - clause: git_hub_refusal_and_verified_unchanged_target
      evidence:
        - fact: ix://agent-ix/ix-board/E200
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: interruption_and_no_dispatch_claim
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: interruption_with_possible_dispatch
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: matching_interruption_after_dispatch_possible
      evidence:
        - fact: ix://agent-ix/ix-runtime/E162
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: new_case_revision
      evidence:
        - fact: ix://agent-ix/ix-board/E158
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/ix-board/E159
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: no_dispatch_claim_for_unverified_actor
      evidence:
        - fact: ix://agent-ix/ix-board/m31_admission_decision
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: provider_outcome_still_unknown
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: provider_proves_nonoccurrence
      evidence:
        - fact: ix://agent-ix/dev-team/E007
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: provider_proves_not_sent
      evidence:
        - fact: ix://agent-ix/dev-team/E007
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: provider_readback_missing_or_exhausted
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: readback_conflicts_with_intent
      evidence:
        - fact: ix://agent-ix/dev-team/E003
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: readback_matches_exact_intent
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E005
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: receipt_matches_open_attempt
      evidence:
        - fact: ix://agent-ix/ix-board/E185
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: receipt_matches_push_attempt
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: receipt_matches_review_attempt
      evidence:
        - fact: ix://agent-ix/ix-board/E191
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: receipt_original_e160_and_reserved_case_still_current
      evidence:
        - fact: ix://agent-ix/ix-board/m31_compare_and_commit
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E160
          authority: ix://agent-ix/ix-runtime/M29
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: reservation_conflict_or_stale_case
      evidence:
        - fact: ix://agent-ix/ix-board/m31_reserve_decision
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: unresolved_outbound_response
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: unused_intent_and_no_competing_effect
      evidence:
        - fact: ix://agent-ix/ix-board/m31_reserve_cut
          authority: ix://agent-ix/ix-board/FR-1592
        - fact: ix://agent-ix/dev-team/E004
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: refuse
    - clause: verified_absence
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
  clocks:
    - id: intent
      authority: ix://agent-ix/ix-board/FR-1592
      starts_on: ix://agent-ix/dev-team/E004
      expires_as: ix://agent-ix/ix-board/m31_k31_1
      duration_rule: ix://agent-ix/ix-board/FR-1592-AC-5
      cancel_on: ["ix://agent-ix/ix-board/E391"]
    - id: reservation
      authority: ix://agent-ix/ix-board/FR-1592
      starts_on: ix://agent-ix/ix-board/E391
      expires_as: ix://agent-ix/ix-board/m31_k31_2
      duration_rule: ix://agent-ix/ix-board/FR-1592-AC-5
      cancel_on: ["ix://agent-ix/ix-board/m31_dispatch_claim_readback"]
    - id: provider_readback
      authority: ix://agent-ix/ix-board/FR-1592
      starts_on: ix://agent-ix/ix-board/m31_dispatch_claim_readback
      expires_as: ix://agent-ix/dev-team/E008
      duration_rule: ix://agent-ix/ix-board/FR-1592-AC-5
      cancel_on: ["ix://agent-ix/dev-team/E006","ix://agent-ix/dev-team/E007"]
    - id: reconciliation
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/dev-team/E084
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/FR-1592-AC-5
      cancel_on: []
---
# [M31] M31 Protected effect

Normative transition model for SWM-1592. Join first E160, current Board-selected transition, assigned role/grant, case revision, policy, native generation and unused contention key. Key the resulting local decisions to that exact original attempt.

The [acceptance contract](FR-1592.md) binds the scoped authority and the [protected subject](subject_m31.md) defines the instance identity. FR-020 revision `aba3ce767b18eb268c1bbbb18876d9297d0da7a9` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| condition_exact_committed_e391_readback | Boolean | 0..1 | |
| condition_original_attributable_dispatch_readback | Boolean | 0..1 | |
| condition_expired_reservation_with_unresolved_claim | Boolean | 0..1 | |
| condition_acknowledgement_matches_exact_attempt | Boolean | 0..1 | |
| condition_atomic_current_and_unused_dispatch_claim | Boolean | 0..1 | |
| condition_authorized_cancel_and_no_dispatch_claim | Boolean | 0..1 | |
| condition_authorized_cancel_with_possible_dispatch | Boolean | 0..1 | |
| condition_caller_grant_revision_and_guards_all_true | Boolean | 0..1 | |
| condition_commit_compare_failed | Boolean | 0..1 | |
| condition_competing_intent_shares_unresolved_key | Boolean | 0..1 | |
| condition_correction_proof_settles_absence_or_rollback | Boolean | 0..1 | |
| condition_correction_settles_applied_intent | Boolean | 0..1 | |
| condition_different_verified_outcome_needs_correction | Boolean | 0..1 | |
| condition_exact_applied_provider_outcome | Boolean | 0..1 | |
| condition_exact_e391_original_e160_e004_active_grant_and_unused_admission | Boolean | 0..1 | |
| condition_exact_intent_expiry_before_dispatch | Boolean | 0..1 | |
| condition_exact_original_close_readback_for_claim | Boolean | 0..1 | |
| condition_exact_original_provider_merge_for_claim | Boolean | 0..1 | |
| condition_exact_reconciliation_obligation_due | Boolean | 0..1 | |
| condition_exact_reservation_expiry_with_no_dispatch_claim_and_seal | Boolean | 0..1 | |
| condition_exact_uncertain_intent_and_read_claim | Boolean | 0..1 | |
| condition_false_or_unknown_before_adapter_admission | Boolean | 0..1 | |
| condition_generation_fenced_and_no_dispatch_claim | Boolean | 0..1 | |
| condition_generation_fenced_with_possible_dispatch | Boolean | 0..1 | |
| condition_git_hub_refusal_and_verified_unchanged_target | Boolean | 0..1 | |
| condition_interruption_and_no_dispatch_claim | Boolean | 0..1 | |
| condition_interruption_with_possible_dispatch | Boolean | 0..1 | |
| condition_matching_interruption_after_dispatch_possible | Boolean | 0..1 | |
| condition_new_case_revision | Boolean | 0..1 | |
| condition_no_dispatch_claim_for_unverified_actor | Boolean | 0..1 | |
| condition_provider_outcome_still_unknown | Boolean | 0..1 | |
| condition_provider_proves_nonoccurrence | Boolean | 0..1 | |
| condition_provider_proves_not_sent | Boolean | 0..1 | |
| condition_provider_readback_missing_or_exhausted | Boolean | 0..1 | |
| condition_readback_conflicts_with_intent | Boolean | 0..1 | |
| condition_readback_matches_exact_intent | Boolean | 0..1 | |
| condition_receipt_matches_open_attempt | Boolean | 0..1 | |
| condition_receipt_matches_push_attempt | Boolean | 0..1 | |
| condition_receipt_matches_review_attempt | Boolean | 0..1 | |
| condition_receipt_original_e160_and_reserved_case_still_current | Boolean | 0..1 | |
| condition_reservation_conflict_or_stale_case | Boolean | 0..1 | |
| condition_unresolved_outbound_response | Boolean | 0..1 | |
| condition_unused_intent_and_no_competing_effect | Boolean | 0..1 | |
| condition_verified_absence | Boolean | 0..1 | |

## Invariants

### exact_committed_e391_readback

The E391 identity, original E160, case revision, intent, contention key and recovery lookup agree with the protected reservation already committed by the Board.

```filament
self.condition_exact_committed_e391_readback = true
```

### original_attributable_dispatch_readback

The original adapter's E005 names the attributed dispatch of exactly the operation joined to the durable and already-spent claim.

```filament
self.condition_original_attributable_dispatch_readback = true
```

### expired_reservation_with_unresolved_claim

K31-2 is due and the exact original admission may have spent the claim, or authoritative evidence cannot prove that it remained unclaimed. Preserve original custody and never issue a new call.

```filament
self.condition_expired_reservation_with_unresolved_claim = true
```

### acknowledgement_matches_exact_attempt

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_acknowledgement_matches_exact_attempt = true
```

### atomic_current_and_unused_dispatch_claim

Verified condition for M31-T10. G31-8, including the exact M47-MergeGuardEvidence owner revision/fence comparison for a merge claim; the protected operating-record join below must resolve before this condition is true.

```filament
self.condition_atomic_current_and_unused_dispatch_claim = true
```

### authorized_cancel_and_no_dispatch_claim

Verified condition for M31-T31. complete claim store proves no adapter owns a dispatch claim; matching intent and current generation.

```filament
self.condition_authorized_cancel_and_no_dispatch_claim = true
```

### authorized_cancel_with_possible_dispatch

Verified condition for M31-T32. same intent/generation; claim may already have been spent.

```filament
self.condition_authorized_cancel_with_possible_dispatch = true
```

### caller_grant_revision_and_guards_all_true

Verified condition for M31-T02. G31-2.

```filament
self.condition_caller_grant_revision_and_guards_all_true = true
```

### commit_compare_failed

Verified condition for M31-T20. exact reserved intent/current case conflict.

```filament
self.condition_commit_compare_failed = true
```

### competing_intent_shares_unresolved_key

Verified condition for M31-T29. subject and conflict key equal; original unresolved.

```filament
self.condition_competing_intent_shares_unresolved_key = true
```

### correction_proof_settles_absence_or_rollback

Verified condition for M31-T26. exact independent proof resolves the original intent and the legal revision.

```filament
self.condition_correction_proof_settles_absence_or_rollback = true
```

### correction_settles_applied_intent

Verified condition for M31-T26. exact independent proof resolves the original intent and the legal revision.

```filament
self.condition_correction_settles_applied_intent = true
```

### different_verified_outcome_needs_correction

Verified condition for M31-T24. provider evidence.

```filament
self.condition_different_verified_outcome_needs_correction = true
```

### exact_applied_provider_outcome

Verified condition for M31-T22. provider evidence.

```filament
self.condition_exact_applied_provider_outcome = true
```

### exact_e391_original_e160_e004_active_grant_and_unused_admission

Verified condition for M31-T07. G31-4 and G31-9.

```filament
self.condition_exact_e391_original_e160_e004_active_grant_and_unused_admission = true
```

### exact_intent_expiry_before_dispatch

Verified condition for M31-T06. governing deadline and original intent match; no reservation or dispatch claim exists.

```filament
self.condition_exact_intent_expiry_before_dispatch = true
```

### exact_original_close_readback_for_claim

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_exact_original_close_readback_for_claim = true
```

### exact_original_provider_merge_for_claim

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_exact_original_provider_merge_for_claim = true
```

### exact_reconciliation_obligation_due

Verified condition for M31-T25. exact intent or reconciliation obligation.

```filament
self.condition_exact_reconciliation_obligation_due = true
```

### exact_reservation_expiry_with_no_dispatch_claim_and_seal

Verified condition for M31-T09. exact owner deadline; compare proves no adapter dispatch claim and seals the reservation against future admission/claim.

```filament
self.condition_exact_reservation_expiry_with_no_dispatch_claim_and_seal = true
```

### exact_uncertain_intent_and_read_claim

Verified condition for M31-T21.

```filament
self.condition_exact_uncertain_intent_and_read_claim = true
```

### false_or_unknown_before_adapter_admission

Verified condition for M31-T03. exact attempt; G31-1 or G31-2 false or unknown.

```filament
self.condition_false_or_unknown_before_adapter_admission = true
```

### generation_fenced_and_no_dispatch_claim

Verified condition for M31-T31. complete claim store proves no adapter owns a dispatch claim; matching intent and current generation.

```filament
self.condition_generation_fenced_and_no_dispatch_claim = true
```

### generation_fenced_with_possible_dispatch

Verified condition for M31-T32. same intent/generation; claim may already have been spent.

```filament
self.condition_generation_fenced_with_possible_dispatch = true
```

### git_hub_refusal_and_verified_unchanged_target

Verified condition for M31-T15. G31-5.

```filament
self.condition_git_hub_refusal_and_verified_unchanged_target = true
```

### interruption_and_no_dispatch_claim

Verified condition for M31-T31. complete claim store proves no adapter owns a dispatch claim; matching intent and current generation.

```filament
self.condition_interruption_and_no_dispatch_claim = true
```

### interruption_with_possible_dispatch

Verified condition for M31-T32. same intent/generation; claim may already have been spent.

```filament
self.condition_interruption_with_possible_dispatch = true
```

### matching_interruption_after_dispatch_possible

Verified condition for M31-T13. exact current intent, generation and attempt; outbound dispatch is possible or its custody unreadable.

```filament
self.condition_matching_interruption_after_dispatch_possible = true
```

### new_case_revision

Verified condition for M31-T28. exact case and authoritative successor revision.

```filament
self.condition_new_case_revision = true
```

### no_dispatch_claim_for_unverified_actor

Verified condition for M31-T08. G31-4 false or unknown, complete claim store confirms no dispatch. An unreadable authority or legitimate grant fence is not a lifecycle/provider contradiction and cannot establish M32 divergence. If no-claim/undispatched custody is unknown, this release condition is not true.

```filament
self.condition_no_dispatch_claim_for_unverified_actor = true
```

### provider_outcome_still_unknown

Verified condition for M31-T25. exact intent or reconciliation obligation.

```filament
self.condition_provider_outcome_still_unknown = true
```

### provider_proves_nonoccurrence

Verified condition for M31-T15. G31-5.

```filament
self.condition_provider_proves_nonoccurrence = true
```

### provider_proves_not_sent

Verified condition for M31-T11. exact E391 admission and attempt; authoritative proof of no send and claim sealed on that cut.

```filament
self.condition_provider_proves_not_sent = true
```

### provider_readback_missing_or_exhausted

Verified condition for M31-T16.

```filament
self.condition_provider_readback_missing_or_exhausted = true
```

### readback_conflicts_with_intent

Verified condition for M31-T18. exact provider/intent join; observed outcome conflicts with intent.

```filament
self.condition_readback_conflicts_with_intent = true
```

### readback_matches_exact_intent

Verified condition for M31-T17. G31-6; for merge reference original GitHub adapter E201.

```filament
self.condition_readback_matches_exact_intent = true
```

### receipt_matches_open_attempt

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_receipt_matches_open_attempt = true
```

### receipt_matches_push_attempt

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_receipt_matches_push_attempt = true
```

### receipt_matches_review_attempt

Verified condition for M31-T14. verified original attempt, provider, scope and argument join; acknowledgement cannot confirm the outcome.

```filament
self.condition_receipt_matches_review_attempt = true
```

### receipt_original_e160_and_reserved_case_still_current

Verified condition for M31-T19. G31-7.

```filament
self.condition_receipt_original_e160_and_reserved_case_still_current = true
```

### reservation_conflict_or_stale_case

Verified condition for M31-T05. protected compare finds competing unresolved conflict key or changed case revision.

```filament
self.condition_reservation_conflict_or_stale_case = true
```

### unresolved_outbound_response

Verified condition for M31-T12. exact original intent and adapter attempt; send cannot be excluded by authoritative evidence.

```filament
self.condition_unresolved_outbound_response = true
```

### unused_intent_and_no_competing_effect

Verified condition for M31-T04. G31-3.

```filament
self.condition_unused_intent_and_no_competing_effect = true
```

### verified_absence

Verified condition for M31-T23. G31-5.

```filament
self.condition_verified_absence = true
```

## Operations

### m31_t33_reserved_1_1

M31-T33. Verify E391 against the original Board commit and read back the existing reservation. Replay returns that evidence without reserving again.

Pre: exact_committed_e391_readback

### m31_t34_submitted_1_1

M31-T34. Read E005 from the owning adapter and join its attributable dispatch to the durable original one-use claim. Keep the original dispatch and outbox identities. Late receipt identity is historical evidence on the original attempt and cannot reopen a settled or transferred stage. This row and its replay authorize no provider call.

Pre: original_attributable_dispatch_readback

### m31_t09_dispatching_1_1

M31-T09. K31-2 in pre-call Dispatching releases only after the complete claim store proves the exact admission unclaimed and atomically seals it against any later claim.

Pre: exact_reservation_expiry_with_no_dispatch_claim_and_seal

### m31_t35_dispatching_1_1

M31-T35. If K31-2 arrives and the original admission might already be spent, preserve the attempt and conflict key. Recover with the original provider lookup and claim deadline when readable, even if E005 is missing.

Pre: expired_reservation_with_unresolved_claim

### m31_t35_reserved_1_1

M31-T35. The Reserved projection may lag the durable store. If K31-2 cannot prove absence of the original claim, preserve custody and reconcile by the original lookup. Do not infer absence from the projected phase.

Pre: expired_reservation_with_unresolved_claim

### m31_t02_proposed_1_1

M31-T02. Read E004 `effect.authorized`. Record no further effect.

Pre: caller_grant_revision_and_guards_all_true

### m31_t03_proposed_1_1

M31-T03. Read Board local authorization decision. write `ProtectedEffectDecision` with `guard_false` or `unknown_evidence` and every affected guard

Pre: false_or_unknown_before_adapter_admission

### m31_t04_authorized_1_1

M31-T04. Only the Board case controller compares the authorized revision and unused contention key and commits the original E160, intent, idempotency key, provider-supported recovery lookup and stable E391 outbox together. Publish E391 after that commit.

Pre: unused_intent_and_no_competing_effect

### m31_t05_authorized_1_1

M31-T05. Read Board local reserve decision. write `ProtectedEffectDecision` with `conflict_occupied` or `stale_revision`; retain any competing claim

Pre: reservation_conflict_or_stale_case

### m31_t06_authorized_1_1

M31-T06. Read original clock K31-1 expires. write `ProtectedEffectDecision` with `intent_expired`

Pre: exact_intent_expiry_before_dispatch

### m31_t07_reserved_1_1

M31-T07. Read typed `AdapterAdmission` referencing exact E391, E004 and original E160. compare-and-admit that adapter attempt exactly once before claim; record immutable arguments; this step cannot call the provider

Pre: exact_e391_original_e160_e004_active_grant_and_unused_admission

### m31_t08_reserved_1_1

M31-T08. Read the original Board local pre-admission decision informed by exact Runtime grant/fence proof. Only with a complete verified no-claim/undispatched comparison, release its reservation and retain the original `ProtectedEffectDecision` with `grant_fenced` or `authority_unverified`; permit zero provider calls and emit no E211. Unknown no-claim retains possible dispatch custody. Exact replay returns that same local decision, with no new effect. A separately authenticated contradiction routes through M32's original occurrence and G32-1/G32-2 qualification under its owning publisher; unreadability or a legitimate revocation alone is not divergence. Other qualified rows retain their existing E211 bindings.

Pre: no_dispatch_claim_for_unverified_actor

### m31_t09_reserved_1_1

M31-T09. Read original clock K31-2 expires. release reservation; write `ProtectedEffectDecision` with `reservation_expired`

Pre: exact_reservation_expiry_with_no_dispatch_claim_and_seal

### m31_t10_dispatching_1_1

M31-T10. Before any provider call, the designated adapter compares and spends the one-use claim for the original admission, native generation, epoch and unexpired authority. For merge, resolve and compare the exact M47-MergeGuardEvidence cut and qualified current owner revisions/fences through the protected operating-record join below. A failed or unknown comparison retains the original custody, names the guard/owner and permits zero fresh calls. Persist the original provider recovery lookup and spend receipt, including the compared decision/cut, before allowing one invocation. The owner emits E005 only for attributable dispatch. The durable claim starts K31-3 even when E005 is missing; lost acknowledgement, later invalidation or uncertainty holds the original claim and forbids retry.

Pre: atomic_current_and_unused_dispatch_claim

### m31_t11_dispatching_1_1

M31-T11. Read E007 (provider adapter refuses before send). release its reservation

Pre: provider_proves_not_sent

### m31_t12_dispatching_1_1

M31-T12. Read E008 `effect.uncertain` (adapter claim/invocation custody unreadable). no second call

Pre: unresolved_outbound_response

### m31_t13_dispatching_1_1

M31-T13. Read E162 `turn.interrupted`. retain original claim and ask adapter for E008 if it records uncertainty

Pre: matching_interruption_after_dispatch_possible

### m31_t13_dispatching_1_2

M31-T13. Read E162 `turn.interrupted`. retain original claim and ask adapter for E008 if it records uncertainty

Pre: matching_interruption_after_dispatch_possible

### m31_t13_submitted_1_1

M31-T13. Read E162 `turn.interrupted`. retain original claim and ask adapter for E008 if it records uncertainty

Pre: matching_interruption_after_dispatch_possible

### m31_t13_submitted_1_2

M31-T13. Read E162 `turn.interrupted`. retain original claim and ask adapter for E008 if it records uncertainty

Pre: matching_interruption_after_dispatch_possible

### m31_t14_submitted_1_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: receipt_matches_review_attempt

### m31_t14_submitted_2_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: exact_original_provider_merge_for_claim

### m31_t14_submitted_3_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: exact_original_close_readback_for_claim

### m31_t14_submitted_4_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: receipt_matches_open_attempt

### m31_t14_submitted_5_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: receipt_matches_push_attempt

### m31_t14_submitted_6_1

M31-T14. Read exact E191 Board review readback, E185/E187/E201 GitHub evidence, E205 Linear evidence, or admitted adapter's typed E001 acknowledgement. read provider evidence without another mutation

Pre: acknowledgement_matches_exact_attempt

### m31_t15_submitted_1_1

M31-T15. Read E007 or E200 `merge.refused` (provider refused after submission; readback confirms nothing changed). release the reservation

Pre: provider_proves_nonoccurrence

### m31_t15_submitted_2_1

M31-T15. Read E007 or E200 `merge.refused` (provider refused after submission; readback confirms nothing changed). release the reservation

Pre: git_hub_refusal_and_verified_unchanged_target

### m31_t16_submitted_1_1

M31-T16. Read E008 (lost response, readback failed or bound K31-3 elapsed). no second call

Pre: provider_readback_missing_or_exhausted

### m31_t16_readingback_1_1

M31-T16. Read E008 (lost response, readback failed or bound K31-3 elapsed). no second call

Pre: provider_readback_missing_or_exhausted

### m31_t17_readingback_1_1

M31-T17. Read E006 `effect.confirmed` carrying exact evidence from the operation's mapped original issuer. attach immutable original record and owning adapter receipt

Pre: readback_matches_exact_intent

### m31_t18_readingback_1_1

M31-T18. Read E003 or E001 confirms a different result than intended. Record no further effect.

Pre: readback_conflicts_with_intent

### m31_t18_readingback_2_1

M31-T18. Read E003 or E001 confirms a different result than intended. Record no further effect.

Pre: readback_conflicts_with_intent

### m31_t19_verified_1_1

M31-T19. Read Board local compare-and-commit over the selected revision and exact verified effect. commit the process move; release its claim; atomically persist E161 outbox with original first E160/intent and authenticated provider evidence reference

Pre: receipt_original_e160_and_reserved_case_still_current

### m31_t20_verified_1_1

M31-T20. Read E003 on failed commit compare (case revision moved or move no longer legal). reservation kept

Pre: commit_compare_failed

### m31_t21_commitunknown_1_1

M31-T21. Read the exact M14 E086 as owning claim evidence, together with the original E211. Verify independent principal, obligation, claim identity and epoch, ordinal, exact provider operation lookup and budget revision. M31 durably records [acceptance of that exact handoff and its custodian](m31_m14_custody_readback.md) before reading the provider or allowing M14 to account for transfer. Correlate subsequent E009 to the same claim and original effect. Missing claim or acceptance preserves the original M14 owner.

Pre: exact_uncertain_intent_and_read_claim

### m31_t21_commitunknown_1_2

M31-T21. Runtime's E211 is observation evidence. Apply the same M14 E086 scope and durable M31 custody acceptance as for the Board observation, before readback. E211 and E393 cannot supply claim or settlement authority.

Pre: exact_uncertain_intent_and_read_claim

### m31_t22_reconciling_1_1

M31-T22. Read E009 `effect.reconciled` (occurred, as intended). Record no further effect.

Pre: exact_applied_provider_outcome

### m31_t23_reconciling_1_1

M31-T23. Read E009 (absent, proven). release the reservation; a new current move and intent may be proposed expressly

Pre: verified_absence

### m31_t24_reconciling_1_1

M31-T24. Record different verified outcome and request exact M32 reconciliation or correction routing. Only the Board divergence controller publishes E393.

Pre: different_verified_outcome_needs_correction

### m31_t25_reconciling_1_1

M31-T25. Read E009 (still unknown) or E085 at the original K31-4. retain custody and link the M14 escalation instance if due

Pre: provider_outcome_still_unknown

### m31_t25_reconciling_2_1

M31-T25. Read E009 (still unknown) or E085 at the original K31-4. retain custody and link the M14 escalation instance if due

Pre: exact_reconciliation_obligation_due

### m31_t26committed_reconciling_1_1

M31-T26. Read E161 (a corrective or compensating move recorded). release the reservation; preserve the actual observed outcome and correction chain

Pre: correction_settles_applied_intent

### m31_t26abandoned_reconciling_1_1

M31-T26. Read E161 (a corrective or compensating move recorded). release the reservation; preserve the actual observed outcome and correction chain

Pre: correction_proof_settles_absence_or_rollback

### m31_t28_proposed_1_1

M31-T28. Read E158, E159 with a newer case revision. write `ProtectedEffectDecision` with `stale_revision`

Pre: new_case_revision

### m31_t28_proposed_2_1

M31-T28. Read E158, E159 with a newer case revision. write `ProtectedEffectDecision` with `stale_revision`

Pre: new_case_revision

### m31_t28_authorized_1_1

M31-T28. Read E158, E159 with a newer case revision. write `ProtectedEffectDecision` with `stale_revision`

Pre: new_case_revision

### m31_t28_authorized_2_1

M31-T28. Read E158, E159 with a newer case revision. write `ProtectedEffectDecision` with `stale_revision`

Pre: new_case_revision

### m31_t29_reserved_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_dispatching_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_submitted_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_readingback_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_commitunknown_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_verified_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t29_reconciling_1_1

M31-T29. Read Another effect request for the same conflict key. refuse competing intent; retain original claim and reason

Pre: competing_intent_shares_unresolved_key

### m31_t31_proposed_1_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_proposed_1_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_proposed_1_3

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_proposed_2_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: generation_fenced_and_no_dispatch_claim

### m31_t31_proposed_3_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t31_proposed_3_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t31_authorized_1_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_authorized_1_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_authorized_1_3

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_authorized_2_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: generation_fenced_and_no_dispatch_claim

### m31_t31_authorized_3_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t31_authorized_3_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t31_reserved_1_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_reserved_1_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_reserved_1_3

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: authorized_cancel_and_no_dispatch_claim

### m31_t31_reserved_2_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: generation_fenced_and_no_dispatch_claim

### m31_t31_reserved_3_1

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t31_reserved_3_2

M31-T31. Read Authorized cancellation, fencing or interruption before any possible dispatch. release reservation if previously held; preserve refusal receipt

Pre: interruption_and_no_dispatch_claim

### m31_t32_dispatching_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_dispatching_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_dispatching_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_dispatching_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_dispatching_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_dispatching_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_submitted_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_submitted_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_submitted_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_submitted_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_submitted_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_submitted_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_readingback_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_readingback_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_readingback_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_readingback_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_readingback_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_readingback_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_commitunknown_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_commitunknown_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_commitunknown_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_commitunknown_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_commitunknown_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_commitunknown_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_verified_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_verified_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_verified_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_verified_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_verified_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_verified_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_reconciling_1_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_reconciling_1_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_reconciling_1_3

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: authorized_cancel_with_possible_dispatch

### m31_t32_reconciling_2_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: generation_fenced_with_possible_dispatch

### m31_t32_reconciling_3_1

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

### m31_t32_reconciling_3_2

M31-T32. Read Cancellation, fencing or interruption after outbound dispatch is possible. hold original conflict key; route verified readback; never call provider again

Pre: interruption_with_possible_dispatch

## States

| State | Description |
|---|---|
| Proposed | One eligible assigned-role E160 binds the exact intent and provider attempt |
| Authorized | Board authorized the policy and one evidence cut |
| Reserved | The exact case revision and conflict key are held |
| Dispatching | The named adapter accepted one durable admission |
| Submitted | One durable claim may have dispatched the provider operation |
| ReadingBack | The owning provider's original outcome is being verified |
| CommitUnknown | Original attempt could have changed its provider state |
| Verified | Exact authoritative provider outcome is recorded |
| Reconciling | An independent owner holds original operation reconciliation |
| Committed | Exact protected case move was committed once |
| Refused | The original attempt has a recorded refusal with applicable absence proof |
| Abandoned | Original effect is proven absent or rolled back |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Proposed | Authorized | m31_t02_proposed_1_1 | caller_grant_revision_and_guards_all_true | |
| Proposed | Refused | m31_t03_proposed_1_1 | false_or_unknown_before_adapter_admission | |
| Authorized | Reserved | m31_t04_authorized_1_1 | unused_intent_and_no_competing_effect | |
| Reserved | Reserved | m31_t33_reserved_1_1 | exact_committed_e391_readback | |
| Authorized | Refused | m31_t05_authorized_1_1 | reservation_conflict_or_stale_case | |
| Authorized | Refused | m31_t06_authorized_1_1 | exact_intent_expiry_before_dispatch | |
| Reserved | Dispatching | m31_t07_reserved_1_1 | exact_e391_original_e160_e004_active_grant_and_unused_admission | |
| Reserved | Refused | m31_t08_reserved_1_1 | no_dispatch_claim_for_unverified_actor | |
| Reserved | Refused | m31_t09_reserved_1_1 | exact_reservation_expiry_with_no_dispatch_claim_and_seal | |
| Dispatching | Refused | m31_t09_dispatching_1_1 | exact_reservation_expiry_with_no_dispatch_claim_and_seal | |
| Dispatching | CommitUnknown | m31_t35_dispatching_1_1 | expired_reservation_with_unresolved_claim | |
| Reserved | CommitUnknown | m31_t35_reserved_1_1 | expired_reservation_with_unresolved_claim | |
| Dispatching | Submitted | m31_t10_dispatching_1_1 | atomic_current_and_unused_dispatch_claim | |
| Submitted | Submitted | m31_t34_submitted_1_1 | original_attributable_dispatch_readback | |
| Dispatching | Refused | m31_t11_dispatching_1_1 | provider_proves_not_sent | |
| Dispatching | CommitUnknown | m31_t12_dispatching_1_1 | unresolved_outbound_response | |
| Dispatching | CommitUnknown | m31_t13_dispatching_1_1 | matching_interruption_after_dispatch_possible | |
| Dispatching | CommitUnknown | m31_t13_dispatching_1_2 | matching_interruption_after_dispatch_possible | |
| Submitted | CommitUnknown | m31_t13_submitted_1_1 | matching_interruption_after_dispatch_possible | |
| Submitted | CommitUnknown | m31_t13_submitted_1_2 | matching_interruption_after_dispatch_possible | |
| Submitted | ReadingBack | m31_t14_submitted_1_1 | receipt_matches_review_attempt | |
| Submitted | ReadingBack | m31_t14_submitted_2_1 | exact_original_provider_merge_for_claim | |
| Submitted | ReadingBack | m31_t14_submitted_3_1 | exact_original_close_readback_for_claim | |
| Submitted | ReadingBack | m31_t14_submitted_4_1 | receipt_matches_open_attempt | |
| Submitted | ReadingBack | m31_t14_submitted_5_1 | receipt_matches_push_attempt | |
| Submitted | ReadingBack | m31_t14_submitted_6_1 | acknowledgement_matches_exact_attempt | |
| Submitted | Refused | m31_t15_submitted_1_1 | provider_proves_nonoccurrence | |
| Submitted | Refused | m31_t15_submitted_2_1 | git_hub_refusal_and_verified_unchanged_target | |
| Submitted | CommitUnknown | m31_t16_submitted_1_1 | provider_readback_missing_or_exhausted | |
| ReadingBack | CommitUnknown | m31_t16_readingback_1_1 | provider_readback_missing_or_exhausted | |
| ReadingBack | Verified | m31_t17_readingback_1_1 | readback_matches_exact_intent | |
| ReadingBack | Reconciling | m31_t18_readingback_1_1 | readback_conflicts_with_intent | |
| ReadingBack | Reconciling | m31_t18_readingback_2_1 | readback_conflicts_with_intent | |
| Verified | Committed | m31_t19_verified_1_1 | receipt_original_e160_and_reserved_case_still_current | |
| Verified | Reconciling | m31_t20_verified_1_1 | commit_compare_failed | |
| CommitUnknown | Reconciling | m31_t21_commitunknown_1_1 | exact_uncertain_intent_and_read_claim | |
| CommitUnknown | Reconciling | m31_t21_commitunknown_1_2 | exact_uncertain_intent_and_read_claim | |
| Reconciling | Verified | m31_t22_reconciling_1_1 | exact_applied_provider_outcome | |
| Reconciling | Abandoned | m31_t23_reconciling_1_1 | verified_absence | |
| Reconciling | Reconciling | m31_t24_reconciling_1_1 | different_verified_outcome_needs_correction | |
| Reconciling | Reconciling | m31_t25_reconciling_1_1 | provider_outcome_still_unknown | |
| Reconciling | Reconciling | m31_t25_reconciling_2_1 | exact_reconciliation_obligation_due | |
| Reconciling | Committed | m31_t26committed_reconciling_1_1 | correction_settles_applied_intent | |
| Reconciling | Abandoned | m31_t26abandoned_reconciling_1_1 | correction_proof_settles_absence_or_rollback | |
| Proposed | Refused | m31_t28_proposed_1_1 | new_case_revision | |
| Proposed | Refused | m31_t28_proposed_2_1 | new_case_revision | |
| Authorized | Refused | m31_t28_authorized_1_1 | new_case_revision | |
| Authorized | Refused | m31_t28_authorized_2_1 | new_case_revision | |
| Reserved | Reserved | m31_t29_reserved_1_1 | competing_intent_shares_unresolved_key | |
| Dispatching | Dispatching | m31_t29_dispatching_1_1 | competing_intent_shares_unresolved_key | |
| Submitted | Submitted | m31_t29_submitted_1_1 | competing_intent_shares_unresolved_key | |
| ReadingBack | ReadingBack | m31_t29_readingback_1_1 | competing_intent_shares_unresolved_key | |
| CommitUnknown | CommitUnknown | m31_t29_commitunknown_1_1 | competing_intent_shares_unresolved_key | |
| Verified | Verified | m31_t29_verified_1_1 | competing_intent_shares_unresolved_key | |
| Reconciling | Reconciling | m31_t29_reconciling_1_1 | competing_intent_shares_unresolved_key | |
| Proposed | Refused | m31_t31_proposed_1_1 | authorized_cancel_and_no_dispatch_claim | |
| Proposed | Refused | m31_t31_proposed_1_2 | authorized_cancel_and_no_dispatch_claim | |
| Proposed | Refused | m31_t31_proposed_1_3 | authorized_cancel_and_no_dispatch_claim | |
| Proposed | Refused | m31_t31_proposed_2_1 | generation_fenced_and_no_dispatch_claim | |
| Proposed | Refused | m31_t31_proposed_3_1 | interruption_and_no_dispatch_claim | |
| Proposed | Refused | m31_t31_proposed_3_2 | interruption_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_1_1 | authorized_cancel_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_1_2 | authorized_cancel_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_1_3 | authorized_cancel_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_2_1 | generation_fenced_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_3_1 | interruption_and_no_dispatch_claim | |
| Authorized | Refused | m31_t31_authorized_3_2 | interruption_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_1_1 | authorized_cancel_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_1_2 | authorized_cancel_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_1_3 | authorized_cancel_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_2_1 | generation_fenced_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_3_1 | interruption_and_no_dispatch_claim | |
| Reserved | Refused | m31_t31_reserved_3_2 | interruption_and_no_dispatch_claim | |
| Dispatching | Reconciling | m31_t32_dispatching_1_1 | authorized_cancel_with_possible_dispatch | |
| Dispatching | Reconciling | m31_t32_dispatching_1_2 | authorized_cancel_with_possible_dispatch | |
| Dispatching | Reconciling | m31_t32_dispatching_1_3 | authorized_cancel_with_possible_dispatch | |
| Dispatching | Reconciling | m31_t32_dispatching_2_1 | generation_fenced_with_possible_dispatch | |
| Dispatching | Reconciling | m31_t32_dispatching_3_1 | interruption_with_possible_dispatch | |
| Dispatching | Reconciling | m31_t32_dispatching_3_2 | interruption_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_1_1 | authorized_cancel_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_1_2 | authorized_cancel_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_1_3 | authorized_cancel_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_2_1 | generation_fenced_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_3_1 | interruption_with_possible_dispatch | |
| Submitted | Reconciling | m31_t32_submitted_3_2 | interruption_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_1_1 | authorized_cancel_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_1_2 | authorized_cancel_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_1_3 | authorized_cancel_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_2_1 | generation_fenced_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_3_1 | interruption_with_possible_dispatch | |
| ReadingBack | Reconciling | m31_t32_readingback_3_2 | interruption_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_1_1 | authorized_cancel_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_1_2 | authorized_cancel_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_1_3 | authorized_cancel_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_2_1 | generation_fenced_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_3_1 | interruption_with_possible_dispatch | |
| CommitUnknown | Reconciling | m31_t32_commitunknown_3_2 | interruption_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_1_1 | authorized_cancel_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_1_2 | authorized_cancel_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_1_3 | authorized_cancel_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_2_1 | generation_fenced_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_3_1 | interruption_with_possible_dispatch | |
| Verified | Reconciling | m31_t32_verified_3_2 | interruption_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_1_1 | authorized_cancel_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_1_2 | authorized_cancel_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_1_3 | authorized_cancel_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_2_1 | generation_fenced_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_3_1 | interruption_with_possible_dispatch | |
| Reconciling | Reconciling | m31_t32_reconciling_3_2 | interruption_with_possible_dispatch | |

## Admission and replay

- The first exact E160 creates Proposed. T27 is applied by idempotent ingress to any recorded state. It reads the original E160, adapter admission or claim receipt without reducing or sending. T30 creates a distinct instance only after verified absence or rollback; the abandoned original remains terminal.
- M29 T17 consumes the Board-local ProtectedEffectDecision by exact original E160 and protected case cut. E007 belongs only to the admitted provider adapter; E161 is Board's post-commit outbox event and retains the original E201 when verifying merge.

- **M31-T01** 1. (none). first E160 `turn.move_attempted` naming a selected move that has an external effect. assigned role. G31-1. Proposed. record one original E160, intent and adapter attempt identity
- **M31-T27** any recorded state. repeated E160, exact `AdapterAdmission`, or exact claim message. original assigned role or named provider adapter, according to input. equals original event identity and canonical payload or original admission/claim reference, including case cut, issuer and arguments. same. return previously recorded disposition; reuse no provider call and write no new role attempt. Same identity with changed content refuses as conflict.
- **M31-T30** Abandoned. New selected E160 with a different intent and current authority. assigned role. verified absence or rollback for original plus G31-1. Proposed (new intent; first remains Abandoned). create a new disposition record; never erase the first attempt or its outcome

## Authority and scope

An assigned caller holds the exact role and task-kind declarations named by the protected assignment, with the same case ID and revision of that task kind, assignment epoch and native generation. M29 selection, original E160, Board E004/E391, adapter admission and M31 commit all compare that same tuple. A named capability from the current lifecycle and role grant authorizes the effect, independently of role or kind names. The role/task-kind join is immutable for this attempt. A change, mismatch or unreadable authority leaves original custody in place and cannot reserve or spend another dispatch.



## Guard evidence catalogue

- **G31-1**. The first original E160 matches M29 T13 and the authorised E159 transition, issuer, exact protected case revision, turn, epoch, native generation and pinned intent. Its authorization reference supplies any coordinates not carried by the common envelope.. Board. named local refusal; only attach a ledger attempt when original identity is verified
- **G31-2**. Caller is the case's role owner on the current generation; policy revision valid; the move's guard set is true on one evidence snapshot. Board; M27. Refused with `unknown_evidence`; no effect
- **G31-3**. The intent is unused; no other effect on the same subject is Reserved to Reconciling. Board, atomic. stay Authorized until K31-1
- **G31-4**. Actor and session generation verified at the moment of dispatch; grant Active. Runtime (M27). not dispatched; T08 after bound
- **G31-5**. Provider readback proves the operation did not take effect. provider adapter. CommitUnknown (T16)
- **G31-6**. Provider readback matches the intent exactly (same subject, head, target, record). provider adapter. CommitUnknown (T16)
- **G31-7**. Case revision and selected move are still the reserved ones, and exact first E160/intent/claim and original authenticated provider evidence are attached to the compare. Board. T20
- **G31-8**. A durable compare-and-claim verifies the exact current authorization, unused attempt and provider arguments. A merge claim also resolves the original protected E199 decision and its M47-MergeGuardEvidence cut, comparing each qualified current owner revision/fence as defined below; a cached Boolean or E198 alone is insufficient. A false, unknown or changed member holds with zero fresh calls. A process or network interruption after this write never establishes that the call did or did not happen. Board ledger and owning provider adapter. no second call; preserve existing claim and reconcile
- **G31-9**. E391 is current and its designated adapter namespace, original E160/E004, attempt, conflict key and immutable argument digest match the admission; its per-reservation acceptance is unused. Board durable outbox and adapter compare. stay Reserved and return a named missing/mismatched admission finding; no claim or send

## Operating clocks

- **K31-1 intent expiry**. Board protected policy. Exact signed-intent `expires_at`; unplanned tracker close baseline is 5,000 ms (`CLOSE_WINDOW_MS` in Board). A different operation must declare its positive maximum duration at the governing revision before authorization. Missing value refuses the proposed mutation. Expiry before claim writes `expired`.
- **K31-2 reservation expiry before dispatch**. Board protected policy. No later than the original K31-1 deadline and the pinned grant expiry. Expiry releases only after the durable no-dispatch comparison.
- **K31-3 readback bound**. Owning provider adapter. Per-operation declared finite readback budget over the same provider identity. Existing unplanned tracker close uses the same 5,000 ms authorization window. Late or unreadable evidence leaves the exact intent uncertain and recoverable.
- **K31-4 reconciliation bound**. M14. Consume the persisted reconciliation obligation deadline. M14 emits E085 at the declared due time. No M31-level implicit deadline clears custody. Missing budget is a named owner obligation.

## Decision and compatibility notes



## Protected operating records

M14 owns the original K31-4 deadline, revision, owner, budget and custody. Still-unknown E009 does not cancel it. Only exact M14 settlement or an authorized verified handoff that names source release and replacement disposition can end the original deadline. The live duty remains visible to Stop on the current cut even before expiry.

For M06 managed start, the original ix-build accepted request and E163 are the authoritative provider evidence retained by the M31 E006 readback. Join exact case, task kind, worktree/source, original request and admission policy. Queue acceptance, admitted or running status all reference the same original acceptance. M06-T11-01 reads E163 and M06-CommitStart alone commits the case and journals E040. When E161 applies, the M29 Board adapter projects the same M06 commit with its original causal identity and stable E161 outbox. Generic E001, E164 and readback E161 cannot independently start or advance the case.

The contention key is the tenant, business subject, operation scope and conflicting-effect class named in the published policy revision. A protected intent binds that key, exact case and revision, role definition and task-kind declaration, assignment epoch, native generation, actor/grant, transition, provider instance, target, expected head/revision, policy revision and deadlines. Each dispatch uses one attempt ID and immutable operation arguments. Equal event ID plus equal snapshot and payload returns the original disposition. Conflicting data under the same identity is E003 and cannot spend an intent.

`AdapterAdmission` and `ProtectedEffectDecision` are protected Board/adapter records rather than new public event-catalogue items. Admission is stored in the reservation outbox as one immutable record keyed by E391 and original E160. It binds E004, intent/attempt, full protected case cut (tenant, case/revision, assignment epoch, turn/native generation, grant), conflict key, designated provider instance, target and canonical argument digest, policy revision and effective deadline. The durable T07 admission and T10 one-use claim compare these references against the original intent and current authority. Replaying a message returns the existing record; losing the T10 writer cannot make its possibly-spent admission usable again. The Board decision binds the same original E160/intent/attempt and relevant revision, named guard findings, issuer, and its no-dispatch proof or unresolved ownership. A missing decision leaves the original custody unsettled.

For a merge, these existing references carry the one [M47-MergeGuardEvidence](../merge/M47-MergeGuardEvidence.md) cut without adding a public payload field. The authenticated adapter admission's `authority_ref` and `owner_revision` resolve its actual owning record; `authorization_ref` resolves the exact original E004, whose intent resolves the original M47 E198 authorization and protected E199 decision. The admission's `evidence_refs` resolve that E199 decision and its `M47-ConditionalMergeEffect.qualified_guard_snapshot`, not a caller-supplied substitute. Compare the same intent, first E160, E391 reservation, original attempt, case/Assignment/generation, target and argument digest along the entire chain. E199's existing `intent` and envelope remain unchanged; the protected owner record retains the resolvable decision/cut and its full source revision/fence map.

The T10 `m31_dispatch_claim_request.adapter_admission_ref` resolves that immutable admission. Its `authority_ref`/`owner_revision` establish the authenticated claim owner and original record revision, and `claim_store_revision` selects the expected protected claim-store cut. Before spending, the owner independently reads every required source and obtains the qualified owner revision or invalidation fence named by the cut. The protected comparison must compare those exact current revisions/fences and serialize relevant invalidation with the first claim. If withdrawal wins after the read but before claim, the revision/fence compare fails and no call is allowed. If the first claim wins, its original spend receipt retains the compared decision/cut and custody even if withdrawal follows. This is a required owner interface, not an assumption that remote reads are atomic: an unsupported, unreadable or unqualified fence is unknown and holds. Production qualification of the owner readback/fence path remains an implementation obligation.

`m31_dispatch_claim_readback.spend_receipt_ref` resolves the same durable spend with its admission, original decision/cut, provider recovery lookup and attempt. Duplicate E199, admission, claim or lost-reply recovery reads that original result; it cannot acquire another claim. A changed current readback needs a separately qualified M47 decision while the original intent is still unused, and never edits the old cut in place. Failed or unknown comparisons retain the named guard findings and original custody; after possible dispatch, invalidation cannot establish final nonapplication or release authority for retry.

D-067 closes the operation list above. Pure reads belong to their existing evidence boundaries. D-086 assigns mutation readback to M31, with T1 M50–M53 providing provider admission, cache and request accounting. M32 routes unresolved custody and never makes competing operation truth. The proof needs exact provider receipts, bounded retries for reads and a serializable effect reservation on the conflict key; it does not assume all providers are idempotent.

`EffectIntent` is a reference to the Board intent record defined above. The provider adapter binds the effect receipt to `intent_id`, `attempt_id`, exact provider instance, resource and observed result. A receipt preserves its authoritative timestamp and source revision. An E008 `boundary` names claim-written/no-response, provider-acknowledgement-missing, readback-unavailable, interrupted or budget-exhausted. `last_known_result` is reused only when observed; it cannot substitute for operation readback. E009 verifies one outcome variant (occurred-exact, absent-proved, occurred-different or still-unknown); it retains provider evidence reference(s) for non-unknown outcomes. E391 settles the exact lease against the contention key; every release performs compare-and-set against its own revision. Reads can carry EvidenceRef without an effect intent.

## Actor authority

- **assigned_role** Assigned role. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_launcher** Authorized launcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_native_dispatcher** Authorized native dispatcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_operator** Authorized operator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board** Board. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_after_linear_readback** Board after Linear readback. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_case_controller** Board case controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_deadline_evaluator** Board deadline evaluator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_protected_clock** Board protected clock. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **controller** Controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **designated_provider_adapter** Designated provider adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **git_hub_adapter** GitHub adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **linear_adapter** Linear adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_harness** Native harness. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **owning_source_adapter** Owning source adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **provider_adapter** Provider adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **reconciliation_controller** Reconciliation controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime** Runtime. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_authority** Runtime authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.

## Qualification and migration

- **ix-board review post, merge-ready, approval, gate, protected provider**. Kept as adapters and evidence checks behind T10 to T17
- **ix-board plan controller close states `tracker-close-authorized/-unconfirmed/-reconciled`**. Replaced by Authorized, CommitUnknown, Committed of this machine for the close effect (with M48)
- **ix-board managed Assigned build-start binding (#437)**. Kept as the exact request binding for the `start` effect
- **ix-runtime protected review and merge predicates, `proofs/merge.fsl`, `merge-boundary.fsl`**. Kept as reusable predicates inside G31-2 for the merge effect (with M47). The simulated provider stays qualification-only
- **ix-runtime effect gate (`GatePhase`)**. Kept as the Runtime side of G31-4
- **ix-runtime HA service checkpoints**. Kept as durable storage of intents and reservations
- **ix-runtime `guard.rs` uncertain-effect invariant**. Kept (invariant 1)
- **Code-lead skill `gh pr merge --admin` and manual Done**. The command stays; it runs only as T10 under a reserved intent
- **Two roles concurrently ask to merge the same head**. One intent gets the claim, the other receives the original unresolved intent or a named refusal.
- **Provider applies merge and response is lost**. Keep custody through CommitUnknown. Prove exact landed head/target before committing. A duplicate request spends no call.
- **Provider succeeds with the wrong head or revised case**. Route to M32 with original intent. Only independently reconciled evidence may move the case.
- **Readback proves nonoccurrence at the named provider**. Abandon the first intent only after retaining the exact receipt. A new selected intent uses a new claim and attempt.
- **Timeout, restart or lost acknowledgement with no absence proof**. Clock reports uncertainty. Neither compensation, case commit nor a fresh provider call is allowed.
- **M29 issues one exact first E160, Board reserves, delivery repeats E160 before provider claim and later duplicates admission/claim**. Replays return the recorded proposal/admission/claim. Only the distinct T07/T10 exact inputs advance, with one provider call.
- **An adapter admission or provider E201 is authentic but bound to a different revision, intent, provider, PR or head**. No call from that admission and no E161 on that evidence. Proof of an unrelated merge remains attributable to its own source.
- **Board local false, unknown or no-claim expiry occurs before provider admission or claim**. M29 T17 can recheck from the exact protected decision; no provider E007 is fabricated.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/role-turn-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. The [projection-order proof](formal/projection-order/prove.json) separates committed reservation, adapter claim, invocation, original E005 readback and M14 settlement. Provider and native qualification require independent evidence.

## T32 reconciliation versus confirmed discrepancy

Every T32 variant (six original custody states times the six authenticated E384/E149/E162 principal bindings) retains its existing ordinary guard, original conflict key/intent/attempt/generation, Reconciling move, independently verified readback and no-second-provider-call effect. A cancellation request, legitimate generation fence, interruption, possibly spent claim or unreadable outcome alone creates no E211. Do not require a confirmed discrepancy before ordinary reconciliation; unknown remains a named source diagnostic/hold with original custody.

A separately qualified [original Board/Runtime FR-019 observation/publication](m31_original_divergence_observation.md) may publish E211 only after independently authenticated expected/observed original intent/provider/case records establish the supported classified discrepancy, with the immutable evidence, exact scope and stable original occurrence. The actual Board/Runtime owner and FR-019/M32 G32-1/G32-2 supply that comparison and original record/outbox publication, not an unconditional T32 output or a new divergence taxonomy. Exact replay returns the same occurrence/outbox without another event, intent or provider call. This does not prohibit Board/Runtime publication: a confirmed original provider effect without its applicable recorded move still qualifies effect divergence, with any other independently supported types. T18's known conflicting receipt and T20's known failed exact compare remain unchanged.
