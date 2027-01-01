---
id: M06
title: "M06 Change"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E158
  - type: raises
    target: ix://agent-ix/ix-board/E040
  - type: raises
    target: ix://agent-ix/ix-board/E161
  - type: references
    target: ix://agent-ix/ix-board/M06-ManagedSubmit
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/ix-board/E012
  - type: consumes
    target: ix://agent-ix/quoin/E018
  - type: consumes
    target: ix://agent-ix/ix-board/E029
  - type: consumes
    target: ix://agent-ix/ix-board/E030
  - type: consumes
    target: ix://agent-ix/ix-board/E033
  - type: consumes
    target: ix://agent-ix/ix-board/E038
  - type: consumes
    target: ix://agent-ix/ix-board/E039
  - type: consumes
    target: ix://agent-ix/ix-board/E040
  - type: consumes
    target: ix://agent-ix/ix-board/E041
  - type: consumes
    target: ix://agent-ix/ix-board/E042
  - type: consumes
    target: ix://agent-ix/ix-board/E043
  - type: consumes
    target: ix://agent-ix/ix-board/E044
  - type: consumes
    target: ix://agent-ix/ix-board/E045
  - type: consumes
    target: ix://agent-ix/ix-board/E046
  - type: consumes
    target: ix://agent-ix/ix-board/E047
  - type: consumes
    target: ix://agent-ix/ix-board/E048
  - type: consumes
    target: ix://agent-ix/ix-board/E049
  - type: consumes
    target: ix://agent-ix/ix-board/E076
  - type: consumes
    target: ix://agent-ix/ix-board/E077
  - type: consumes
    target: ix://agent-ix/ix-board/E078
  - type: consumes
    target: ix://agent-ix/ix-board/E085
  - type: consumes
    target: ix://agent-ix/ix-build/E163
  - type: consumes
    target: ix://agent-ix/ix-build/E164
  - type: consumes
    target: ix://agent-ix/dev-team/E184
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
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/ix-board/E329
  - type: consumes
    target: ix://agent-ix/ix-board/E330
operating_contract:
  owner: ix://agent-ix/ix-board/board-case-controller
  subject: ix://agent-ix/ix-board/case-identity
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Planned
  terminal_states: [Closed, Cancelled]
  actors:
    - id: managed_build_submitter
      authority: ix://agent-ix/ix-board/FR-057
    - id: board_planning_controller
      authority: ix://agent-ix/ix-board/M06-board-planning-controller
    - id: planner
      authority: ix://agent-ix/ix-board/M06-planner
    - id: authorized_design_owner
      authority: ix://agent-ix/ix-board/M06-authorized-design-owner
    - id: planner_or_authorized_controller
      authority: ix://agent-ix/ix-board/M06-planner-or-authorized-controller
    - id: linear_adapter
      authority: ix://agent-ix/ix-board/M06-linear-adapter
    - id: board_assignment_controller
      authority: ix://agent-ix/ix-board/M06-board-assignment-controller
    - id: board_projection_reader
      authority: ix://agent-ix/ix-board/M06-board-projection-reader
    - id: code_lead_through_board
      authority: ix://agent-ix/ix-board/M06-code-lead-through-board
    - id: build_queue_acceptance_authority
      authority: ix://agent-ix/ix-board/M06-build-queue-acceptance-authority
    - id: build_local_scheduler
      authority: ix://agent-ix/ix-board/M06-build-local-scheduler
    - id: worktree_controller
      authority: ix://agent-ix/ix-board/M06-worktree-controller
    - id: github_adapter
      authority: ix://agent-ix/ix-board/M06-github-adapter
    - id: board_after_linear_readback
      authority: ix://agent-ix/ix-board/M06-board-after-linear-readback
    - id: board_review_authority
      authority: ix://agent-ix/ix-board/M06-board-review-authority
    - id: authorized_independent_reviewer
      authority: ix://agent-ix/ix-board/M06-authorized-independent-reviewer
    - id: board_clock
      authority: ix://agent-ix/ix-board/M06-board-clock
    - id: authorized_case_owner
      authority: ix://agent-ix/ix-board/M06-authorized-case-owner
    - id: board_after_verified_trigger
      authority: ix://agent-ix/ix-board/M06-board-after-verified-trigger
    - id: authorized_lead
      authority: ix://agent-ix/ix-board/M06-authorized-lead
    - id: board
      authority: ix://agent-ix/ix-board/M06-board
    - id: board_for_the_owner
      authority: ix://agent-ix/ix-board/M06-board-for-the-owner
    - id: coordinator
      authority: ix://agent-ix/ix-board/M06-coordinator
    - id: board_after_fencing
      authority: ix://agent-ix/ix-board/M06-board-after-fencing
    - id: planner_or_owner
      authority: ix://agent-ix/ix-board/M06-planner-or-owner
  transitions:
    - id: M06-SubmitManagedBuilding
      operation: m06_submit_managed_building
      guard_mode: clause
      event: ix://agent-ix/ix-board/E158
      actor: managed_build_submitter
      permitted_effects: [ix://agent-ix/ix-board/M06-ManagedSubmit]
      emitted_events: [ix://agent-ix/ix-board/E040, ix://agent-ix/ix-board/E161]
    - id: M06-SubmitManagedFixing
      operation: m06_submit_managed_fixing
      guard_mode: clause
      event: ix://agent-ix/ix-board/E158
      actor: managed_build_submitter
      permitted_effects: [ix://agent-ix/ix-board/M06-ManagedSubmit]
      emitted_events: [ix://agent-ix/ix-board/E040, ix://agent-ix/ix-board/E161]
    - id: M06-T02
      operation: m06_t02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E038
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-01
      operation: m06_t03_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E012
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-02
      operation: m06_t03_02
      guard_mode: clause
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-03
      operation: m06_t03_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E033
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-04
      operation: m06_t03_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E029
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-05
      operation: m06_t03_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E030
      actor: planner_or_authorized_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T03-06
      operation: m06_t03_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T04
      operation: m06_t04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E329
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T05
      operation: m06_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E039
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T07
      operation: m06_t07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E040
      actor: board_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M06-T08
      operation: m06_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E040
      actor: board_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M06-T09
      operation: m06_t09
      guard_mode: clause
      event: ix://agent-ix/ix-board/E041
      actor: code_lead_through_board
      permitted_effects: []
      emitted_events: []
    - id: M06-T11-01
      operation: m06_t11_01
      guard_mode: clause
      event: ix://agent-ix/ix-build/E163
      actor: build_queue_acceptance_authority
      permitted_effects: []
      emitted_events: []
    - id: M06-T11-02
      operation: m06_t11_02
      guard_mode: clause
      event: ix://agent-ix/ix-build/E164
      actor: build_local_scheduler
      permitted_effects: []
      emitted_events: []
    - id: M06-T11-03
      operation: m06_t11_03
      guard_mode: clause
      event: ix://agent-ix/dev-team/E184
      actor: worktree_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T12-01
      operation: m06_t12_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E049
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T12-02
      operation: m06_t12_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E078
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T13
      operation: m06_t13
      guard_mode: clause
      event: ix://agent-ix/ix-board/E041
      actor: code_lead_through_board
      permitted_effects: []
      emitted_events: []
    - id: M06-T15-01
      operation: m06_t15_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E185
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T15-02
      operation: m06_t15_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E186
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T15-03
      operation: m06_t15_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E187
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T15-04
      operation: m06_t15_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E188
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T16
      operation: m06_t16
      guard_mode: clause
      event: ix://agent-ix/ix-board/E191
      actor: board_after_linear_readback
      permitted_effects: []
      emitted_events: []
    - id: M06-T17
      operation: m06_t17
      guard_mode: clause
      event: ix://agent-ix/ix-board/E042
      actor: board_review_authority
      permitted_effects: []
      emitted_events: []
    - id: M06-T18
      operation: m06_t18
      guard_mode: clause
      event: ix://agent-ix/ix-board/E187
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T19
      operation: m06_t19
      guard_mode: clause
      event: ix://agent-ix/ix-board/E195
      actor: authorized_independent_reviewer
      permitted_effects: []
      emitted_events: []
    - id: M06-T20
      operation: m06_t20
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T21
      operation: m06_t21
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T22
      operation: m06_t22
      guard_mode: clause
      event: ix://agent-ix/ix-board/E195
      actor: authorized_independent_reviewer
      permitted_effects: []
      emitted_events: []
    - id: M06-T23
      operation: m06_t23
      guard_mode: clause
      event: ix://agent-ix/ix-board/E043
      actor: code_lead_through_board
      permitted_effects: []
      emitted_events: []
    - id: M06-T24
      operation: m06_t24
      guard_mode: clause
      event: ix://agent-ix/ix-board/E043
      actor: code_lead_through_board
      permitted_effects: []
      emitted_events: []
    - id: M06-T26
      operation: m06_t26
      guard_mode: clause
      event: ix://agent-ix/ix-board/E187
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-01
      operation: m06_t27_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-02
      operation: m06_t27_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-03
      operation: m06_t27_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-04
      operation: m06_t27_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-05
      operation: m06_t27_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-06
      operation: m06_t27_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-07
      operation: m06_t27_07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-08
      operation: m06_t27_08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-09
      operation: m06_t27_09
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T27-10
      operation: m06_t27_10
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T28-01
      operation: m06_t28_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T28-02
      operation: m06_t28_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E201
      actor: github_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T29
      operation: m06_t29
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T30
      operation: m06_t30
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-01
      operation: m06_t31_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-02
      operation: m06_t31_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-03
      operation: m06_t31_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-04
      operation: m06_t31_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-05
      operation: m06_t31_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-06
      operation: m06_t31_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-07
      operation: m06_t31_07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T31-08
      operation: m06_t31_08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
    - id: M06-T32
      operation: m06_t32
      guard_mode: clause
      event: ix://agent-ix/ix-board/E085
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M06-T33-01
      operation: m06_t33_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T33-02
      operation: m06_t33_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T33-03
      operation: m06_t33_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T33-04
      operation: m06_t33_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T35-01
      operation: m06_t35_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E045
      actor: board_after_verified_trigger
      permitted_effects: []
      emitted_events: []
    - id: M06-T35-02
      operation: m06_t35_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E045
      actor: board_after_verified_trigger
      permitted_effects: []
      emitted_events: []
    - id: M06-T35-03
      operation: m06_t35_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E045
      actor: board_after_verified_trigger
      permitted_effects: []
      emitted_events: []
    - id: M06-T35-04
      operation: m06_t35_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E045
      actor: board_after_verified_trigger
      permitted_effects: []
      emitted_events: []
    - id: M06-T37
      operation: m06_t37
      guard_mode: clause
      event: ix://agent-ix/ix-board/E085
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M06-T38-01
      operation: m06_t38_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E046
      actor: authorized_lead
      permitted_effects: []
      emitted_events: []
    - id: M06-T38-02
      operation: m06_t38_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E046
      actor: authorized_lead
      permitted_effects: []
      emitted_events: []
    - id: M06-T38-03
      operation: m06_t38_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E046
      actor: authorized_lead
      permitted_effects: []
      emitted_events: []
    - id: M06-T38-04
      operation: m06_t38_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E046
      actor: authorized_lead
      permitted_effects: []
      emitted_events: []
    - id: M06-T39
      operation: m06_t39
      guard_mode: clause
      event: ix://agent-ix/ix-board/E046
      actor: authorized_lead
      permitted_effects: []
      emitted_events: []
    - id: M06-T40-01
      operation: m06_t40_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E047
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M06-T40-02
      operation: m06_t40_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E047
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M06-T40-03
      operation: m06_t40_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E047
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M06-T40-04
      operation: m06_t40_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E047
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M06-T41
      operation: m06_t41
      guard_mode: clause
      event: ix://agent-ix/ix-board/E047
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M06-T42
      operation: m06_t42
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: board_for_the_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T43
      operation: m06_t43
      guard_mode: clause
      event: ix://agent-ix/ix-board/E085
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-01
      operation: m06_t44_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-02
      operation: m06_t44_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-03
      operation: m06_t44_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-04
      operation: m06_t44_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-05
      operation: m06_t44_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T44-06
      operation: m06_t44_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E076
      actor: coordinator
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-01
      operation: m06_t45_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-02
      operation: m06_t45_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-03
      operation: m06_t45_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-04
      operation: m06_t45_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-05
      operation: m06_t45_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T45-06
      operation: m06_t45_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E077
      actor: board_after_fencing
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-01
      operation: m06_t46_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E049
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-02
      operation: m06_t46_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E078
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-03
      operation: m06_t46_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E049
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-04
      operation: m06_t46_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E078
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-05
      operation: m06_t46_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E049
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-06
      operation: m06_t46_06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E078
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-07
      operation: m06_t46_07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E049
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T46-08
      operation: m06_t46_08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E078
      actor: board_assignment_controller
      permitted_effects: []
      emitted_events: []
    - id: M06-T48-01
      operation: m06_t48_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: planner_or_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T48-02
      operation: m06_t48_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: planner_or_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T49-01
      operation: m06_t49_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T49-02
      operation: m06_t49_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T49-03
      operation: m06_t49_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T49-04
      operation: m06_t49_04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T49-05
      operation: m06_t49_05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: []
    - id: M06-T52
      operation: m06_t52
      guard_mode: clause
      event: ix://agent-ix/dev-team/E001
      actor: linear_adapter
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: M06ManagedSubmitBuilding
      evidence:
        - fact: ix://agent-ix/ix-board/AssignmentCaseBinding
          authority: ix://agent-ix/ix-board/M12
        - fact: ix://agent-ix/ix-runtime/M27
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-board/FR-057
          authority: ix://agent-ix/ix-board/FR-057
        - fact: ix://agent-ix/ix-board/FR-098
          authority: ix://agent-ix/ix-board/board-case-controller
      on_unknown: wait-for-evidence
    - clause: M06ManagedSubmitFixing
      evidence:
        - fact: ix://agent-ix/ix-board/AssignmentCaseBinding
          authority: ix://agent-ix/ix-board/M12
        - fact: ix://agent-ix/ix-runtime/M27
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-board/FR-057
          authority: ix://agent-ix/ix-board/FR-057
        - fact: ix://agent-ix/ix-board/FR-098
          authority: ix://agent-ix/ix-board/board-case-controller
      on_unknown: wait-for-evidence
    - clause: M06Guard02
      evidence:
        - fact: ix://agent-ix/ix-board/E038
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M04
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M06
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E012
          authority: ix://agent-ix/ix-board/M06-planner
          freshness_rule: ix://agent-ix/ix-board/M06-T03-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch2
      evidence:
        - fact: ix://agent-ix/quoin/E018
          authority: ix://agent-ix/ix-board/M06-authorized-design-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T03-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E033
          authority: ix://agent-ix/ix-board/M06-planner
          freshness_rule: ix://agent-ix/ix-board/M06-T03-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E029
          authority: ix://agent-ix/ix-board/M06-board-planning-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T03-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E030
          authority: ix://agent-ix/ix-board/M06-planner-or-authorized-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T03-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard03Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T03-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard04
      evidence:
        - fact: ix://agent-ix/ix-board/E329
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M04
          authority: ix://agent-ix/ix-board/M04
        - fact: ix://agent-ix/ix-board/M06
          authority: ix://agent-ix/ix-board/M06
      on_unknown: wait-for-evidence
    - clause: M06Guard05
      evidence:
        - fact: ix://agent-ix/ix-board/E039
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard07
      evidence:
        - fact: ix://agent-ix/ix-board/E040
          authority: ix://agent-ix/ix-board/M06-board-after-verified-coder-or-managed-submission
          freshness_rule: ix://agent-ix/ix-board/M06-T07-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard08
      evidence:
        - fact: ix://agent-ix/ix-board/E040
          authority: ix://agent-ix/ix-board/M06-board-after-verified-coder-or-managed-submission
          freshness_rule: ix://agent-ix/ix-board/M06-T08-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard09
      evidence:
        - fact: ix://agent-ix/ix-board/E041
          authority: ix://agent-ix/ix-board/M06-code-lead-through-board
          freshness_rule: ix://agent-ix/ix-board/M06-T09-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard11Branch1
      evidence:
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/ix-board/M06-build-queue-acceptance-authority
          freshness_rule: ix://agent-ix/ix-board/M06-T11-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard11Branch2
      evidence:
        - fact: ix://agent-ix/ix-build/E164
          authority: ix://agent-ix/ix-board/M06-build-local-scheduler
          freshness_rule: ix://agent-ix/ix-board/M06-T11-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard11Branch3
      evidence:
        - fact: ix://agent-ix/dev-team/E184
          authority: ix://agent-ix/ix-board/M06-worktree-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T11-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard12Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E049
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T12-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard12Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T12-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard13
      evidence:
        - fact: ix://agent-ix/ix-board/E041
          authority: ix://agent-ix/ix-board/M06-code-lead-through-board
          freshness_rule: ix://agent-ix/ix-board/M06-T13-evidence
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/ix-build/M36
          freshness_rule: ix://agent-ix/ix-board/M06-T13-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard15Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E185
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T15-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard15Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E186
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T15-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard15Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T15-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard15Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E188
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T15-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard16
      evidence:
        - fact: ix://agent-ix/ix-board/E191
          authority: ix://agent-ix/ix-board/M06-board-after-linear-readback
          freshness_rule: ix://agent-ix/ix-board/M06-T16-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard17
      evidence:
        - fact: ix://agent-ix/ix-board/E042
          authority: ix://agent-ix/ix-board/M06-board-review-authority
          freshness_rule: ix://agent-ix/ix-board/M06-T17-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard18
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T18-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard19
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M06-authorized-independent-reviewer
          freshness_rule: ix://agent-ix/ix-board/M06-T19-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard20
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T20-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard21
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T21-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard22
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M06-authorized-independent-reviewer
          freshness_rule: ix://agent-ix/ix-board/M06-T22-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard23
      evidence:
        - fact: ix://agent-ix/ix-board/E043
          authority: ix://agent-ix/ix-board/M06-code-lead-through-board
          freshness_rule: ix://agent-ix/ix-board/M06-T23-evidence
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/ix-build/M36
          freshness_rule: ix://agent-ix/ix-board/M06-T23-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard24
      evidence:
        - fact: ix://agent-ix/ix-board/E043
          authority: ix://agent-ix/ix-board/M06-code-lead-through-board
          freshness_rule: ix://agent-ix/ix-board/M06-T24-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard26
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T26-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch7
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-07-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch8
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-08-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch9
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-09-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard27Branch10
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T27-10-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard28Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T28-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard28Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/M06-github-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T28-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard29
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T29-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard30
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T30-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch7
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-07-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard31Branch8
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T31-08-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard32
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/M06-board-clock
          freshness_rule: ix://agent-ix/ix-board/M06-T32-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard33Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E044
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T33-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard33Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E044
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T33-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard33Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E044
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T33-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard33Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E044
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T33-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard35Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E045
          authority: ix://agent-ix/ix-board/M06-board-after-verified-trigger
          freshness_rule: ix://agent-ix/ix-board/M06-T35-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard35Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E045
          authority: ix://agent-ix/ix-board/M06-board-after-verified-trigger
          freshness_rule: ix://agent-ix/ix-board/M06-T35-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard35Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E045
          authority: ix://agent-ix/ix-board/M06-board-after-verified-trigger
          freshness_rule: ix://agent-ix/ix-board/M06-T35-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard35Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E045
          authority: ix://agent-ix/ix-board/M06-board-after-verified-trigger
          freshness_rule: ix://agent-ix/ix-board/M06-T35-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard37
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/M06-board-clock
          freshness_rule: ix://agent-ix/ix-board/M06-T37-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard38Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E046
          authority: ix://agent-ix/ix-board/M06-authorized-lead
          freshness_rule: ix://agent-ix/ix-board/M06-T38-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard38Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E046
          authority: ix://agent-ix/ix-board/M06-authorized-lead
          freshness_rule: ix://agent-ix/ix-board/M06-T38-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard38Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E046
          authority: ix://agent-ix/ix-board/M06-authorized-lead
          freshness_rule: ix://agent-ix/ix-board/M06-T38-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard38Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E046
          authority: ix://agent-ix/ix-board/M06-authorized-lead
          freshness_rule: ix://agent-ix/ix-board/M06-T38-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard39
      evidence:
        - fact: ix://agent-ix/ix-board/E046
          authority: ix://agent-ix/ix-board/M06-authorized-lead
          freshness_rule: ix://agent-ix/ix-board/M06-T39-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard40Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E047
          authority: ix://agent-ix/ix-board/M06-board
          freshness_rule: ix://agent-ix/ix-board/M06-T40-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard40Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E047
          authority: ix://agent-ix/ix-board/M06-board
          freshness_rule: ix://agent-ix/ix-board/M06-T40-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard40Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E047
          authority: ix://agent-ix/ix-board/M06-board
          freshness_rule: ix://agent-ix/ix-board/M06-T40-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard40Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E047
          authority: ix://agent-ix/ix-board/M06-board
          freshness_rule: ix://agent-ix/ix-board/M06-T40-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard41
      evidence:
        - fact: ix://agent-ix/ix-board/E047
          authority: ix://agent-ix/ix-board/M06-board
          freshness_rule: ix://agent-ix/ix-board/M06-T41-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard42
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-board-for-the-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T42-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard43
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/M06-board-clock
          freshness_rule: ix://agent-ix/ix-board/M06-T43-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard44Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/M06-coordinator
          freshness_rule: ix://agent-ix/ix-board/M06-T44-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard45Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/M06-board-after-fencing
          freshness_rule: ix://agent-ix/ix-board/M06-T45-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E049
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E049
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E049
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch6
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-06-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch7
      evidence:
        - fact: ix://agent-ix/ix-board/E049
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-07-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard46Branch8
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/M06-board-assignment-controller
          freshness_rule: ix://agent-ix/ix-board/M06-T46-08-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard48Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-planner-or-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T48-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard48Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-planner-or-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T48-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard49Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T49-01-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard49Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T49-02-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard49Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T49-03-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard49Branch4
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T49-04-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard49Branch5
      evidence:
        - fact: ix://agent-ix/ix-board/E048
          authority: ix://agent-ix/ix-board/M06-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M06-T49-05-evidence
      on_unknown: wait-for-evidence
    - clause: M06Guard52
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/M06-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M06-T52-evidence
      on_unknown: wait-for-evidence
  clocks:
    - id: change_inactivity
      authority: ix://agent-ix/ix-board/M06-deadline-owner
      starts_on: ix://agent-ix/ix-board/E040
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M06-clock-change-inactivity
      cancel_on: [ix://agent-ix/ix-board/E205]
    - id: block_due
      authority: ix://agent-ix/ix-board/M06-deadline-owner
      starts_on: ix://agent-ix/ix-board/E044
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M06-clock-block-due
      cancel_on: [ix://agent-ix/ix-board/E045]
    - id: decision_due
      authority: ix://agent-ix/ix-board/M06-deadline-owner
      starts_on: ix://agent-ix/ix-board/E046
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M06-clock-decision-due
      cancel_on: [ix://agent-ix/ix-board/E047]
    - id: closure_due
      authority: ix://agent-ix/ix-board/M06-deadline-owner
      starts_on: ix://agent-ix/ix-board/E201
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M06-clock-closure-due
      cancel_on: [ix://agent-ix/ix-board/E205]
---
# [M06] Change

Design ticket SWM-1559. Board owner `board-case-controller` governs `case-identity`.
The operating contract for this machine is pinned to FR-020 at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. Numbered event references follow the FR-1546 canonical owner index. Event resolution requires the owning repository's typed event definition. Owner codec bindings remain required before enforcement. Neither this candidate nor tracker prose is a live rule source.

## Responsibility and boundaries

The owner verifies exact subject, revision, event, actor and receipts before selecting and committing a transition. Adjacent responsibilities belong to M02, M04, M05, M12, M21, M23, M24, M26, M31, M35, M36, M43–M49. Keep producer facts, Board decisions, protected intent, provider readback and durable process moves distinct. The owner records a verified provider effect even when case authority cannot be established. No action is authorized by deduplication, deadline passage, ticket prose, a conflicting observation or a guard lookup failure.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Planned: verified creation
    Planned --> Ready: E038
    Ready --> Planned: E329
    Ready --> Assigned: E039
    Assigned --> Building: E040
    Assigned --> Fixing: E040
    Assigned --> InReview: E041
    Assigned --> Ready: E049
    Assigned --> Ready: E078
    Building --> InReview: E041
    InReview --> Fixing: E042
    InReview --> Fixing: E187
    InReview --> Merged: E201
    Fixing --> InReview: E043
    Building --> Merged: E201
    Fixing --> Merged: E201
    Assigned --> Merged: E201
    Blocked --> Merged: E201
    Escalated --> Merged: E201
    Merged --> Closed: E205
    Assigned --> Blocked: E044
    Building --> Blocked: E044
    InReview --> Blocked: E044
    Fixing --> Blocked: E044
    Blocked --> Assigned: E045
    Blocked --> Building: E045
    Blocked --> InReview: E045
    Blocked --> Fixing: E045
    Assigned --> Escalated: E046
    Building --> Escalated: E046
    InReview --> Escalated: E046
    Fixing --> Escalated: E046
    Blocked --> Escalated: E046
    Escalated --> Assigned: E047
    Escalated --> Building: E047
    Escalated --> InReview: E047
    Escalated --> Fixing: E047
    Escalated --> Blocked: E047
    Escalated --> Cancelled: E048
    Building --> Ready: E049
    Building --> Ready: E078
    InReview --> Ready: E049
    InReview --> Ready: E078
    Fixing --> Ready: E049
    Fixing --> Ready: E078
    Blocked --> Ready: E049
    Blocked --> Ready: E078
    Planned --> Cancelled: E048
    Ready --> Cancelled: E048
    Assigned --> Cancelled: E048
    Building --> Cancelled: E048
    InReview --> Cancelled: E048
    Fixing --> Cancelled: E048
    Blocked --> Cancelled: E048
    Closed --> [*]
    Cancelled --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| subject_revision | Integer | 1..1 | min: 0 |
| managed_submit_current_cut_verified | Boolean | 0..1 | |
| managed_submit_building_target_verified | Boolean | 0..1 | |
| managed_submit_fixing_target_verified | Boolean | 0..1 | |
| readiness_original_m04_receipt_verified | Boolean | 0..1 |  |
| readiness_current_m06_subject_verified | Boolean | 0..1 |  |
| m06_t02_verified | Boolean | 0..1 |  |
| m06_t03_01_verified | Boolean | 0..1 |  |
| m06_t03_02_verified | Boolean | 0..1 |  |
| m06_t03_03_verified | Boolean | 0..1 |  |
| m06_t03_04_verified | Boolean | 0..1 |  |
| m06_t03_05_verified | Boolean | 0..1 |  |
| m06_t03_06_verified | Boolean | 0..1 |  |
| m06_t04_verified | Boolean | 0..1 |  |
| m06_t04_cancellation_source | Boolean | 0..1 |  |
| m06_t04_t18_outbox_verified | Boolean | 0..1 |  |
| m06_t04_t18_current_coverage_lost | Boolean | 0..1 |  |
| m06_t05_verified | Boolean | 0..1 |  |
| m06_t07_verified | Boolean | 0..1 |  |
| m06_t08_verified | Boolean | 0..1 |  |
| m06_t09_verified | Boolean | 0..1 |  |
| m06_t11_01_verified | Boolean | 0..1 |  |
| m06_t11_02_verified | Boolean | 0..1 |  |
| m06_t11_03_verified | Boolean | 0..1 |  |
| m06_t12_01_verified | Boolean | 0..1 |  |
| m06_t12_02_verified | Boolean | 0..1 |  |
| m06_t13_verified | Boolean | 0..1 |  |
| m06_t15_01_verified | Boolean | 0..1 |  |
| m06_t15_02_verified | Boolean | 0..1 |  |
| m06_t15_03_verified | Boolean | 0..1 |  |
| m06_t15_04_verified | Boolean | 0..1 |  |
| m06_t16_verified | Boolean | 0..1 |  |
| m06_t17_verified | Boolean | 0..1 |  |
| m06_t18_verified | Boolean | 0..1 |  |
| m06_t19_verified | Boolean | 0..1 |  |
| m06_t20_verified | Boolean | 0..1 |  |
| m06_t21_verified | Boolean | 0..1 |  |
| m06_t22_verified | Boolean | 0..1 |  |
| m06_t23_verified | Boolean | 0..1 |  |
| m06_t24_verified | Boolean | 0..1 |  |
| m06_t26_verified | Boolean | 0..1 |  |
| m06_t27_01_verified | Boolean | 0..1 |  |
| m06_t27_02_verified | Boolean | 0..1 |  |
| m06_t27_03_verified | Boolean | 0..1 |  |
| m06_t27_04_verified | Boolean | 0..1 |  |
| m06_t27_05_verified | Boolean | 0..1 |  |
| m06_t27_06_verified | Boolean | 0..1 |  |
| m06_t27_07_verified | Boolean | 0..1 |  |
| m06_t27_08_verified | Boolean | 0..1 |  |
| m06_t27_09_verified | Boolean | 0..1 |  |
| m06_t27_10_verified | Boolean | 0..1 |  |
| m06_t28_01_verified | Boolean | 0..1 |  |
| m06_t28_02_verified | Boolean | 0..1 |  |
| m06_t29_verified | Boolean | 0..1 |  |
| m06_t30_verified | Boolean | 0..1 |  |
| m06_t31_01_verified | Boolean | 0..1 |  |
| m06_t31_02_verified | Boolean | 0..1 |  |
| m06_t31_03_verified | Boolean | 0..1 |  |
| m06_t31_04_verified | Boolean | 0..1 |  |
| m06_t31_05_verified | Boolean | 0..1 |  |
| m06_t31_06_verified | Boolean | 0..1 |  |
| m06_t31_07_verified | Boolean | 0..1 |  |
| m06_t31_08_verified | Boolean | 0..1 |  |
| m06_t32_verified | Boolean | 0..1 |  |
| m06_t33_01_verified | Boolean | 0..1 |  |
| m06_t33_02_verified | Boolean | 0..1 |  |
| m06_t33_03_verified | Boolean | 0..1 |  |
| m06_t33_04_verified | Boolean | 0..1 |  |
| m06_t35_01_verified | Boolean | 0..1 |  |
| m06_t35_02_verified | Boolean | 0..1 |  |
| m06_t35_03_verified | Boolean | 0..1 |  |
| m06_t35_04_verified | Boolean | 0..1 |  |
| m06_t37_verified | Boolean | 0..1 |  |
| m06_t38_01_verified | Boolean | 0..1 |  |
| m06_t38_02_verified | Boolean | 0..1 |  |
| m06_t38_03_verified | Boolean | 0..1 |  |
| m06_t38_04_verified | Boolean | 0..1 |  |
| m06_t39_verified | Boolean | 0..1 |  |
| m06_t40_01_verified | Boolean | 0..1 |  |
| m06_t40_02_verified | Boolean | 0..1 |  |
| m06_t40_03_verified | Boolean | 0..1 |  |
| m06_t40_04_verified | Boolean | 0..1 |  |
| m06_t41_verified | Boolean | 0..1 |  |
| m06_t42_verified | Boolean | 0..1 |  |
| m06_t43_verified | Boolean | 0..1 |  |
| m06_t44_01_verified | Boolean | 0..1 |  |
| m06_t44_02_verified | Boolean | 0..1 |  |
| m06_t44_03_verified | Boolean | 0..1 |  |
| m06_t44_04_verified | Boolean | 0..1 |  |
| m06_t44_05_verified | Boolean | 0..1 |  |
| m06_t44_06_verified | Boolean | 0..1 |  |
| m06_t45_01_verified | Boolean | 0..1 |  |
| m06_t45_02_verified | Boolean | 0..1 |  |
| m06_t45_03_verified | Boolean | 0..1 |  |
| m06_t45_04_verified | Boolean | 0..1 |  |
| m06_t45_05_verified | Boolean | 0..1 |  |
| m06_t45_06_verified | Boolean | 0..1 |  |
| m06_t46_01_verified | Boolean | 0..1 |  |
| m06_t46_02_verified | Boolean | 0..1 |  |
| m06_t46_03_verified | Boolean | 0..1 |  |
| m06_t46_04_verified | Boolean | 0..1 |  |
| m06_t46_05_verified | Boolean | 0..1 |  |
| m06_t46_06_verified | Boolean | 0..1 |  |
| m06_t46_07_verified | Boolean | 0..1 |  |
| m06_t46_08_verified | Boolean | 0..1 |  |
| m06_t48_01_verified | Boolean | 0..1 |  |
| m06_t48_02_verified | Boolean | 0..1 |  |
| m06_t49_01_verified | Boolean | 0..1 |  |
| m06_t49_02_verified | Boolean | 0..1 |  |
| m06_t49_03_verified | Boolean | 0..1 |  |
| m06_t49_04_verified | Boolean | 0..1 |  |
| m06_t49_05_verified | Boolean | 0..1 |  |
| m06_t52_verified | Boolean | 0..1 |  |

An optional projected guard field is present only after the named owner has normalized the entire branch condition against one exact immutable evidence snapshot. Verified false and absence remain distinct. A field is never a caller-supplied permission. If required evidence is missing, stale or contradictory, the FR-020 selector evaluates the guard as unknown before checking its Boolean projection.

## Invariants

### M06ManagedSubmitBuilding

The qualified Board adapter verifies FR-057-AC-29's declared managed-submit capability on the exact current supported role/task-kind/model and adopted M06 Assigned case. Before selection, Board records the original E158 for that exact current revision and the authenticated native managed-submit input/arguments in its immutable evidence cut. A case read without that actual input cannot propose a submission. On this same cut, join active original E075, current same-case assignment/epoch/holder, current native generation/Active grant, exact source/worktree/command/provider arguments, scoped approval and FR-098 governing plan/dependency fence. The current owning case and declaration establish Building as the intended target and prove this is not a qualified Fixing resume. Missing or contradictory target/owner evidence is unknown. Selection/proposal makes no case write or provider call; actual invocation and sole completion follow [M06-ManagedSubmit](managed-submit-operation.md). Future E160, admission/claim success, E163, E040 and provider-issued receipt IDs are not selection facts.

```filament
self.managed_submit_current_cut_verified = true and self.managed_submit_building_target_verified = true and self.managed_submit_fixing_target_verified = false
```

### M06ManagedSubmitFixing

The same actually recorded preselection E158/native input and complete current authority cut as M06ManagedSubmitBuilding are required. The current protected case's retained resume point and applicable declaration independently establish the qualified Fixing resume and prove the Building alternative inapplicable. This is not inferred from a role label or a future receipt. Unknown/contradictory resume evidence is unknown and permits no submission. The selected target remains Fixing throughout the original attempt and the later M06-CommitStart compare; it cannot be changed to Building on readback.

```filament
self.managed_submit_current_cut_verified = true and self.managed_submit_fixing_target_verified = true and self.managed_submit_building_target_verified = false
```

### M06Guard02

Qualify the original M04 committed readiness receipt by exact lookup. Match the original E038 journal identity, cause, case identity and revision to the receipt and the current authoritative M06 Planned case. For E038 also match the recorded eligibility decision and approval evidence. A different receipt, a historical case revision or generic start evidence does not qualify this original event for the current case. On the same current evidence cut, independently re-evaluate all applicable G06-start rules (T3 section 7.1 items 1 to 9 and 12).

```filament
self.readiness_original_m04_receipt_verified = true and self.readiness_current_m06_subject_verified = true and self.m06_t02_verified = true
```

### M06Guard03Branch1

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_01_verified = true
```

### M06Guard03Branch2

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_02_verified = true
```

### M06Guard03Branch3

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_03_verified = true
```

### M06Guard03Branch4

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_04_verified = true
```

### M06Guard03Branch5

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_05_verified = true
```

### M06Guard03Branch6

The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite.

```filament
self.m06_t03_06_verified = true
```

### M06Guard04

Qualify the original E329 by exact M04 receipt lookup. Match its journal identity, cause, case identity and revision, and named false prerequisite to the original protected disposition and the current authoritative M06 Ready case. Independently verify the named G06-start rule is still false on that same current cut.

Classify the source from the qualified M04 receipt. A verified ordinary readiness disposition sets `m06_t04_cancellation_source` to false and both T18-only proof fields to false as inapplicable. A verified T18 source sets it to true. For T18, `m06_t04_t18_outbox_verified` requires the exact committed cancellation, its predecessor that governed at the original compare and its per-case outbox binding to this E329. Independently, `m06_t04_t18_current_coverage_lost` requires current governing readback proving loss for the same case and that no successor covers it. A verified current successor covering the case makes this field false. An unresolved source, missing required readback or unreadable coverage leaves the applicable proof unknown. Neither a stale predecessor nor a generic false prerequisite supplies the T18-specific evidence.

```filament
self.readiness_original_m04_receipt_verified = true and self.readiness_current_m06_subject_verified = true and self.m06_t04_verified = true and (self.m06_t04_cancellation_source = false or (self.m06_t04_cancellation_source = true and self.m06_t04_t18_outbox_verified = true and self.m06_t04_t18_current_coverage_lost = true))
```

### M06Guard05

G06-start still true, G06-lane, G06-grant-claimed, G06-no-competing.

```filament
self.m06_t05_verified = true
```

### M06Guard07

Read the Board-issued E040 and its exact durable original M06-CommitStart receipt. Verify event identity, case, source revision, recorded target revision, assignment epoch and accepted request or worktree binding from that receipt. Its recorded source state was Assigned and its recorded target was Building. Missing or conflicting commit evidence leaves the projection unknown.

```filament
self.m06_t07_verified = true
```

### M06Guard08

Read the Board-issued E040 and its exact durable original M06-CommitStart receipt. Verify event identity, case, source revision, recorded target revision, assignment epoch and accepted request or worktree binding from that receipt. Its recorded source state was Assigned and its recorded target was Fixing. Missing or conflicting commit evidence leaves the projection unknown.

```filament
self.m06_t08_verified = true
```

### M06Guard09

G06-adopted, G06-epoch, `resume_point` is InReview, G06-candidate for the preserved head.

```filament
self.m06_t09_verified = true
```

### M06Guard11Branch1

Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Authenticate original accepted nonterminal managed request. A changed or ambiguous binding holds. The event is input evidence, not a case move.

```filament
self.m06_t11_01_verified = true
```

### M06Guard11Branch2

Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Keep host placement and admission lease as independent scheduler evidence. Admission alone cannot authorize the Board transition.

```filament
self.m06_t11_02_verified = true
```

### M06Guard11Branch3

Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Verify exact authorized worktree binding for this ticket and epoch.

```filament
self.m06_t11_03_verified = true
```

### M06Guard12Branch1

G06-custody-disposed.

```filament
self.m06_t12_01_verified = true
```

### M06Guard12Branch2

G06-custody-disposed.

```filament
self.m06_t12_02_verified = true
```

### M06Guard13

G06-epoch, G06-candidate, G06-tests.

```filament
self.m06_t13_verified = true
```

### M06Guard15Branch1

Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope.

```filament
self.m06_t15_01_verified = true
```

### M06Guard15Branch2

Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope.

```filament
self.m06_t15_02_verified = true
```

### M06Guard15Branch3

Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope.

```filament
self.m06_t15_03_verified = true
```

### M06Guard15Branch4

Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope.

```filament
self.m06_t15_04_verified = true
```

### M06Guard16

G06-review-head.

```filament
self.m06_t16_verified = true
```

### M06Guard17

G06-review-head, at least one open finding.

```filament
self.m06_t17_verified = true
```

### M06Guard18

new head differs from the frozen head.

```filament
self.m06_t18_verified = true
```

### M06Guard19

Authorized independent reviewer and exact candidate/finding scope; record evidence only.

```filament
self.m06_t19_verified = true
```

### M06Guard20

Verified provider merge exact required repository/head and M47 authorization; required repository set still incomplete.

```filament
self.m06_t20_verified = true
```

### M06Guard21

Verified current M47 authorization and provider receipts for all required repository candidates, including this one.

```filament
self.m06_t21_verified = true
```

### M06Guard22

Authorized independent reviewer and exact candidate/finding scope.

```filament
self.m06_t22_verified = true
```

### M06Guard23

G06-epoch, G06-candidate for the new head, G06-findings-answered, G06-tests.

```filament
self.m06_t23_verified = true
```

### M06Guard24

G06-epoch, head unchanged, G06-findings-terminal (every finding Rejected, Deferred or AcceptedNoChange by the reviewer). This route records no new test-success credit and cannot replace G06-tests or M47's fresh test qualification.

```filament
self.m06_t24_verified = true
```

### M06Guard26

Attributed exact GitHub push belongs to the candidate and scope; record evidence only.

```filament
self.m06_t26_verified = true
```

### M06Guard27Branch1

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t27_01_verified = true
```

### M06Guard27Branch2

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t27_02_verified = true
```

### M06Guard27Branch3

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t27_03_verified = true
```

### M06Guard27Branch4

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t27_04_verified = true
```

### M06Guard27Branch5

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t27_05_verified = true
```

### M06Guard27Branch6

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t27_06_verified = true
```

### M06Guard27Branch7

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t27_07_verified = true
```

### M06Guard27Branch8

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t27_08_verified = true
```

### M06Guard27Branch9

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t27_09_verified = true
```

### M06Guard27Branch10

Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t27_10_verified = true
```

### M06Guard28Branch1

Verified exact provider merge and affirmative negative M47 authorization evidence; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates.

```filament
self.m06_t28_01_verified = true
```

### M06Guard28Branch2

Verified exact provider merge and affirmative negative M47 authorization evidence; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt.

```filament
self.m06_t28_02_verified = true
```

### M06Guard29

G06-delivered, G06-close-authorized.

```filament
self.m06_t29_verified = true
```

### M06Guard30

Exact scoped closure and independently verified false delivery or close-authorization guard.

```filament
self.m06_t30_verified = true
```

### M06Guard31Branch1

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_01_verified = true
```

### M06Guard31Branch2

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_02_verified = true
```

### M06Guard31Branch3

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_03_verified = true
```

### M06Guard31Branch4

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_04_verified = true
```

### M06Guard31Branch5

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_05_verified = true
```

### M06Guard31Branch6

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_06_verified = true
```

### M06Guard31Branch7

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_07_verified = true
```

### M06Guard31Branch8

Exact scoped tracker closure recorded before any verified complete provider merge.

```filament
self.m06_t31_08_verified = true
```

### M06Guard32

E085 binds the current exact closure deadline from the M48 obligation.

```filament
self.m06_t32_verified = true
```

### M06Guard33Branch1

G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored.

```filament
self.m06_t33_01_verified = true
```

### M06Guard33Branch2

G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored.

```filament
self.m06_t33_02_verified = true
```

### M06Guard33Branch3

G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored.

```filament
self.m06_t33_03_verified = true
```

### M06Guard33Branch4

G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored.

```filament
self.m06_t33_04_verified = true
```

### M06Guard35Branch1

Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Assigned.

```filament
self.m06_t35_01_verified = true
```

### M06Guard35Branch2

Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Building.

```filament
self.m06_t35_02_verified = true
```

### M06Guard35Branch3

Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is InReview.

```filament
self.m06_t35_03_verified = true
```

### M06Guard35Branch4

Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Fixing.

```filament
self.m06_t35_04_verified = true
```

### M06Guard37

E085 binds the current exact block deadline.

```filament
self.m06_t37_verified = true
```

### M06Guard38Branch1

G06-epoch, G06-decision-filed and exact named decision owner.

```filament
self.m06_t38_01_verified = true
```

### M06Guard38Branch2

G06-epoch, G06-decision-filed and exact named decision owner.

```filament
self.m06_t38_02_verified = true
```

### M06Guard38Branch3

G06-epoch, G06-decision-filed and exact named decision owner.

```filament
self.m06_t38_03_verified = true
```

### M06Guard38Branch4

G06-epoch, G06-decision-filed and exact named decision owner.

```filament
self.m06_t38_04_verified = true
```

### M06Guard39

G06-decision-filed with verified retained prior state and case identity.

```filament
self.m06_t39_verified = true
```

### M06Guard40Branch1

G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Assigned.

```filament
self.m06_t40_01_verified = true
```

### M06Guard40Branch2

G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Building.

```filament
self.m06_t40_02_verified = true
```

### M06Guard40Branch3

G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is InReview.

```filament
self.m06_t40_03_verified = true
```

### M06Guard40Branch4

G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Fixing.

```filament
self.m06_t40_04_verified = true
```

### M06Guard41

G06-decision-resolved, discriminator still_blocked, G06-block-owner and exact current G06-resume-registered.

```filament
self.m06_t41_verified = true
```

### M06Guard42

G06-decision-resolved with exact cancellation authority and G06-not-merged.

```filament
self.m06_t42_verified = true
```

### M06Guard43

E085 binds the current entered Escalated state and exact decision-owned deadline.

```filament
self.m06_t43_verified = true
```

### M06Guard44Branch1

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_01_verified = true
```

### M06Guard44Branch2

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_02_verified = true
```

### M06Guard44Branch3

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_03_verified = true
```

### M06Guard44Branch4

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_04_verified = true
```

### M06Guard44Branch5

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_05_verified = true
```

### M06Guard44Branch6

Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer.

```filament
self.m06_t44_06_verified = true
```

### M06Guard45Branch1

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_01_verified = true
```

### M06Guard45Branch2

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_02_verified = true
```

### M06Guard45Branch3

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_03_verified = true
```

### M06Guard45Branch4

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_04_verified = true
```

### M06Guard45Branch5

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_05_verified = true
```

### M06Guard45Branch6

G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence.

```filament
self.m06_t45_06_verified = true
```

### M06Guard46Branch1

G06-custody-disposed.

```filament
self.m06_t46_01_verified = true
```

### M06Guard46Branch2

G06-custody-disposed.

```filament
self.m06_t46_02_verified = true
```

### M06Guard46Branch3

G06-custody-disposed.

```filament
self.m06_t46_03_verified = true
```

### M06Guard46Branch4

G06-custody-disposed.

```filament
self.m06_t46_04_verified = true
```

### M06Guard46Branch5

G06-custody-disposed.

```filament
self.m06_t46_05_verified = true
```

### M06Guard46Branch6

G06-custody-disposed.

```filament
self.m06_t46_06_verified = true
```

### M06Guard46Branch7

G06-custody-disposed.

```filament
self.m06_t46_07_verified = true
```

### M06Guard46Branch8

G06-custody-disposed.

```filament
self.m06_t46_08_verified = true
```

### M06Guard48Branch1

Verified cancellation authority and reason retained against exact case revision.

```filament
self.m06_t48_01_verified = true
```

### M06Guard48Branch2

Verified cancellation authority and reason retained against exact case revision.

```filament
self.m06_t48_02_verified = true
```

### M06Guard49Branch1

reason recorded, G06-not-merged.

```filament
self.m06_t49_01_verified = true
```

### M06Guard49Branch2

reason recorded, G06-not-merged.

```filament
self.m06_t49_02_verified = true
```

### M06Guard49Branch3

reason recorded, G06-not-merged.

```filament
self.m06_t49_03_verified = true
```

### M06Guard49Branch4

reason recorded, G06-not-merged.

```filament
self.m06_t49_04_verified = true
```

### M06Guard49Branch5

reason recorded, G06-not-merged.

```filament
self.m06_t49_05_verified = true
```

### M06Guard52

Exact E001 read observation of tracker reopening for the already Closed original.

```filament
self.m06_t52_verified = true
```

## Operations

### m06_submit_managed_building

M06-SubmitManagedBuilding proposes the declared protected managed submission from the original recorded E158/native input and current pre-provider cut. The selected intended final target is Building. Selection and E160/M31 proposal do not write the case. Only the existing M06-CommitStart can complete this selected row after actual qualified provider acceptance and current recheck, using one case CAS and original E040 plus the applicable original E161 projection. Completion must equal Building. The row is not remapped from legacy `start_build` or a receipt-consuming row. [M06-ManagedSubmit](managed-submit-operation.md) owns the exact stages and joins.

Pre: M06ManagedSubmitBuilding

### m06_submit_managed_fixing

M06-SubmitManagedFixing requires the independently qualified current Fixing resume and selects Fixing as its intended final target. Selection and E160/M31 proposal make no case write. The sole existing M06-CommitStart must complete that exact target after real acceptance/current recheck, retaining original E040 and applicable E161. Another target or unavailable proof cannot commit or cause another submission.

Pre: M06ManagedSubmitFixing

### m06_t02

M06-T02 reads the original M04 Board planning-controller E038 and its exact readiness disposition for this case and revision. Recheck G06-start before recording Ready.

Pre: M06Guard02

### m06_t03_01

M06-T03-01 consumes E012 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch1

### m06_t03_02

M06-T03-02 consumes E018 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch2

### m06_t03_03

M06-T03-03 consumes E033 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch3

### m06_t03_04

M06-T03-04 consumes E029 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch4

### m06_t03_05

M06-T03-05 consumes E030 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch5

### m06_t03_06

M06-T03-06 consumes E205 and conditionally records Planned under the declared Board authority.

Pre: M06Guard03Branch6

### m06_t04

M06-T04 reads the original M04 Board planning-controller E329 and its exact readiness disposition for this case and revision. Recheck the cited named false G06-start rule before recording Planned. For a governing-cancellation disposition, verify the original protected M04 cancellation and its per-case outbox identity, and independently verify current loss of governing coverage. An unreadable governing record or a successor now covering the case cannot establish that loss.

Pre: M06Guard04

### m06_t05

M06-T05 consumes E039 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard05

### m06_t07

M06-T07 reads the original E040-bound transition that already committed Building. Project its recorded outcome without executing a provider operation, committing case state, or issuing another event.

Pre: M06Guard07

### m06_t08

M06-T08 reads the original E040-bound transition that already committed Fixing. Project its recorded outcome without executing a provider operation, committing case state, or issuing another event.

Pre: M06Guard08

### m06_t09

M06-T09 consumes E041 and conditionally records InReview under the declared Board authority.

Pre: M06Guard09

### m06_t11_01

M06-T11-01 consumes E163 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard11Branch1

### m06_t11_02

M06-T11-02 consumes E164 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard11Branch2

### m06_t11_03

M06-T11-03 consumes E184 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard11Branch3

### m06_t12_01

M06-T12-01 consumes E049 and conditionally records Ready under the declared Board authority.

Pre: M06Guard12Branch1

### m06_t12_02

M06-T12-02 consumes E078 and conditionally records Ready under the declared Board authority.

Pre: M06Guard12Branch2

### m06_t13

M06-T13 consumes E041 and conditionally records InReview under the declared Board authority. G06-tests independently qualifies the original successful policy-required M36 results and outputs for this exact candidate before freeze; terminal receipt presence alone is insufficient.

Pre: M06Guard13

### m06_t15_01

M06-T15-01 consumes E185 and conditionally records Building under the declared Board authority.

Pre: M06Guard15Branch1

### m06_t15_02

M06-T15-02 consumes E186 and conditionally records Building under the declared Board authority.

Pre: M06Guard15Branch2

### m06_t15_03

M06-T15-03 consumes E187 and conditionally records Building under the declared Board authority.

Pre: M06Guard15Branch3

### m06_t15_04

M06-T15-04 consumes E188 and conditionally records Building under the declared Board authority.

Pre: M06Guard15Branch4

### m06_t16

M06-T16 consumes E191 and conditionally records InReview under the declared Board authority.

Pre: M06Guard16

### m06_t17

M06-T17 consumes E042 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard17

### m06_t18

M06-T18 consumes E187 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard18

### m06_t19

M06-T19 consumes E195 and conditionally records InReview under the declared Board authority.

Pre: M06Guard19

### m06_t20

M06-T20 consumes E201 and conditionally records InReview under the declared Board authority.

Pre: M06Guard20

### m06_t21

M06-T21 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard21

### m06_t22

M06-T22 consumes E195 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard22

### m06_t23

M06-T23 consumes E043 and conditionally records InReview under the declared Board authority. The changed-head refreeze uses the same G06-tests qualification as T13 for the new exact candidate; old-head results supply no credit.

Pre: M06Guard23

### m06_t24

M06-T24 consumes E043 and conditionally records InReview under the declared Board authority. The candidate head is unchanged and every finding has its required terminal reviewer disposition. Preserve existing test facts without awarding new success or manufacturing a push; M47 still requires fresh exact test qualification before a protected merge.

Pre: M06Guard24

### m06_t26

M06-T26 consumes E187 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard26

### m06_t27_01

M06-T27-01 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard27Branch1

### m06_t27_02

M06-T27-02 consumes E201 and conditionally records Building under the declared Board authority.

Pre: M06Guard27Branch2

### m06_t27_03

M06-T27-03 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard27Branch3

### m06_t27_04

M06-T27-04 consumes E201 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard27Branch4

### m06_t27_05

M06-T27-05 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard27Branch5

### m06_t27_06

M06-T27-06 consumes E201 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard27Branch6

### m06_t27_07

M06-T27-07 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard27Branch7

### m06_t27_08

M06-T27-08 consumes E201 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard27Branch8

### m06_t27_09

M06-T27-09 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard27Branch9

### m06_t27_10

M06-T27-10 consumes E201 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard27Branch10

### m06_t28_01

M06-T28-01 consumes E201 and conditionally records Merged under the declared Board authority.

Pre: M06Guard28Branch1

### m06_t28_02

M06-T28-02 consumes E201 and conditionally records InReview under the declared Board authority.

Pre: M06Guard28Branch2

### m06_t29

M06-T29 consumes E205 and conditionally records Closed under the declared Board authority.

Pre: M06Guard29

### m06_t30

M06-T30 consumes E205 and conditionally records Merged under the declared Board authority.

Pre: M06Guard30

### m06_t31_01

M06-T31-01 consumes E205 and conditionally records Planned under the declared Board authority.

Pre: M06Guard31Branch1

### m06_t31_02

M06-T31-02 consumes E205 and conditionally records Ready under the declared Board authority.

Pre: M06Guard31Branch2

### m06_t31_03

M06-T31-03 consumes E205 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard31Branch3

### m06_t31_04

M06-T31-04 consumes E205 and conditionally records Building under the declared Board authority.

Pre: M06Guard31Branch4

### m06_t31_05

M06-T31-05 consumes E205 and conditionally records InReview under the declared Board authority.

Pre: M06Guard31Branch5

### m06_t31_06

M06-T31-06 consumes E205 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard31Branch6

### m06_t31_07

M06-T31-07 consumes E205 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard31Branch7

### m06_t31_08

M06-T31-08 consumes E205 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard31Branch8

### m06_t32

M06-T32 consumes E085 and conditionally records Merged under the declared Board authority.

Pre: M06Guard32

### m06_t33_01

M06-T33-01 consumes E044 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard33Branch1

### m06_t33_02

M06-T33-02 consumes E044 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard33Branch2

### m06_t33_03

M06-T33-03 consumes E044 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard33Branch3

### m06_t33_04

M06-T33-04 consumes E044 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard33Branch4

### m06_t35_01

M06-T35-01 consumes E045 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard35Branch1

### m06_t35_02

M06-T35-02 consumes E045 and conditionally records Building under the declared Board authority.

Pre: M06Guard35Branch2

### m06_t35_03

M06-T35-03 consumes E045 and conditionally records InReview under the declared Board authority.

Pre: M06Guard35Branch3

### m06_t35_04

M06-T35-04 consumes E045 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard35Branch4

### m06_t37

M06-T37 consumes E085 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard37

### m06_t38_01

M06-T38-01 consumes E046 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard38Branch1

### m06_t38_02

M06-T38-02 consumes E046 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard38Branch2

### m06_t38_03

M06-T38-03 consumes E046 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard38Branch3

### m06_t38_04

M06-T38-04 consumes E046 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard38Branch4

### m06_t39

M06-T39 consumes E046 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard39

### m06_t40_01

M06-T40-01 consumes E047 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard40Branch1

### m06_t40_02

M06-T40-02 consumes E047 and conditionally records Building under the declared Board authority.

Pre: M06Guard40Branch2

### m06_t40_03

M06-T40-03 consumes E047 and conditionally records InReview under the declared Board authority.

Pre: M06Guard40Branch3

### m06_t40_04

M06-T40-04 consumes E047 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard40Branch4

### m06_t41

M06-T41 consumes E047 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard41

### m06_t42

M06-T42 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard42

### m06_t43

M06-T43 consumes E085 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard43

### m06_t44_01

M06-T44-01 consumes E076 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard44Branch1

### m06_t44_02

M06-T44-02 consumes E076 and conditionally records Building under the declared Board authority.

Pre: M06Guard44Branch2

### m06_t44_03

M06-T44-03 consumes E076 and conditionally records InReview under the declared Board authority.

Pre: M06Guard44Branch3

### m06_t44_04

M06-T44-04 consumes E076 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard44Branch4

### m06_t44_05

M06-T44-05 consumes E076 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard44Branch5

### m06_t44_06

M06-T44-06 consumes E076 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard44Branch6

### m06_t45_01

M06-T45-01 consumes E077 and conditionally records Assigned under the declared Board authority.

Pre: M06Guard45Branch1

### m06_t45_02

M06-T45-02 consumes E077 and conditionally records Building under the declared Board authority.

Pre: M06Guard45Branch2

### m06_t45_03

M06-T45-03 consumes E077 and conditionally records InReview under the declared Board authority.

Pre: M06Guard45Branch3

### m06_t45_04

M06-T45-04 consumes E077 and conditionally records Fixing under the declared Board authority.

Pre: M06Guard45Branch4

### m06_t45_05

M06-T45-05 consumes E077 and conditionally records Blocked under the declared Board authority.

Pre: M06Guard45Branch5

### m06_t45_06

M06-T45-06 consumes E077 and conditionally records Escalated under the declared Board authority.

Pre: M06Guard45Branch6

### m06_t46_01

M06-T46-01 consumes E049 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch1

### m06_t46_02

M06-T46-02 consumes E078 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch2

### m06_t46_03

M06-T46-03 consumes E049 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch3

### m06_t46_04

M06-T46-04 consumes E078 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch4

### m06_t46_05

M06-T46-05 consumes E049 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch5

### m06_t46_06

M06-T46-06 consumes E078 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch6

### m06_t46_07

M06-T46-07 consumes E049 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch7

### m06_t46_08

M06-T46-08 consumes E078 and conditionally records Ready under the declared Board authority.

Pre: M06Guard46Branch8

### m06_t48_01

M06-T48-01 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard48Branch1

### m06_t48_02

M06-T48-02 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard48Branch2

### m06_t49_01

M06-T49-01 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard49Branch1

### m06_t49_02

M06-T49-02 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard49Branch2

### m06_t49_03

M06-T49-03 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard49Branch3

### m06_t49_04

M06-T49-04 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard49Branch4

### m06_t49_05

M06-T49-05 consumes E048 and conditionally records Cancelled under the declared Board authority.

Pre: M06Guard49Branch5

### m06_t52

M06-T52 consumes E001 and conditionally records Closed under the declared Board authority.

Pre: M06Guard52

## States

| State | Description |
| --- | --- |
| Planned | A stable case identity is bound to a tracker ticket and plan membership. |
| Ready | Current evidence establishes authenticated start eligibility. |
| Assigned | One exact assignment epoch owns the case. |
| Building | Work has started through Board's verified case transition. |
| InReview | A pinned candidate is frozen for independent assessment. |
| Fixing | Current or replacement candidate needs disposition of findings or head change. |
| Merged | All required provider merge facts are established, including observed unauthorized merges with a distinct divergence disposition. |
| Closed | Exact delivery and close authorization are verified against tracker readback. |
| Blocked | A named blocker and registered resume retain the previous state. |
| Escalated | A distinct operator decision has been requested for the preserved case. |
| Cancelled | A verified cancellation has a disposition for remaining custody. |

## Transitions

| From | To | Trigger | Guard | Emits |
| --- | --- | --- | --- | --- |
| Assigned | Building | m06_submit_managed_building | M06ManagedSubmitBuilding |  |
| Assigned | Fixing | m06_submit_managed_fixing | M06ManagedSubmitFixing |  |
| Planned | Ready | m06_t02 | M06Guard02 |  |
| Planned | Planned | m06_t03_01 | M06Guard03Branch1 |  |
| Planned | Planned | m06_t03_02 | M06Guard03Branch2 |  |
| Planned | Planned | m06_t03_03 | M06Guard03Branch3 |  |
| Planned | Planned | m06_t03_04 | M06Guard03Branch4 |  |
| Planned | Planned | m06_t03_05 | M06Guard03Branch5 |  |
| Planned | Planned | m06_t03_06 | M06Guard03Branch6 |  |
| Ready | Planned | m06_t04 | M06Guard04 |  |
| Ready | Assigned | m06_t05 | M06Guard05 |  |
| Assigned | Building | m06_t07 | M06Guard07 |  |
| Assigned | Fixing | m06_t08 | M06Guard08 |  |
| Assigned | InReview | m06_t09 | M06Guard09 |  |
| Assigned | Assigned | m06_t11_01 | M06Guard11Branch1 |  |
| Assigned | Assigned | m06_t11_02 | M06Guard11Branch2 |  |
| Assigned | Assigned | m06_t11_03 | M06Guard11Branch3 |  |
| Assigned | Ready | m06_t12_01 | M06Guard12Branch1 |  |
| Assigned | Ready | m06_t12_02 | M06Guard12Branch2 |  |
| Building | InReview | m06_t13 | M06Guard13 |  |
| Building | Building | m06_t15_01 | M06Guard15Branch1 |  |
| Building | Building | m06_t15_02 | M06Guard15Branch2 |  |
| Building | Building | m06_t15_03 | M06Guard15Branch3 |  |
| Building | Building | m06_t15_04 | M06Guard15Branch4 |  |
| InReview | InReview | m06_t16 | M06Guard16 |  |
| InReview | Fixing | m06_t17 | M06Guard17 |  |
| InReview | Fixing | m06_t18 | M06Guard18 |  |
| InReview | InReview | m06_t19 | M06Guard19 |  |
| InReview | InReview | m06_t20 | M06Guard20 |  |
| InReview | Merged | m06_t21 | M06Guard21 |  |
| Fixing | Fixing | m06_t22 | M06Guard22 |  |
| Fixing | InReview | m06_t23 | M06Guard23 |  |
| Fixing | InReview | m06_t24 | M06Guard24 |  |
| Fixing | Fixing | m06_t26 | M06Guard26 |  |
| Building | Merged | m06_t27_01 | M06Guard27Branch1 |  |
| Building | Building | m06_t27_02 | M06Guard27Branch2 |  |
| Fixing | Merged | m06_t27_03 | M06Guard27Branch3 |  |
| Fixing | Fixing | m06_t27_04 | M06Guard27Branch4 |  |
| Assigned | Merged | m06_t27_05 | M06Guard27Branch5 |  |
| Assigned | Assigned | m06_t27_06 | M06Guard27Branch6 |  |
| Blocked | Merged | m06_t27_07 | M06Guard27Branch7 |  |
| Blocked | Blocked | m06_t27_08 | M06Guard27Branch8 |  |
| Escalated | Merged | m06_t27_09 | M06Guard27Branch9 |  |
| Escalated | Escalated | m06_t27_10 | M06Guard27Branch10 |  |
| InReview | Merged | m06_t28_01 | M06Guard28Branch1 |  |
| InReview | InReview | m06_t28_02 | M06Guard28Branch2 |  |
| Merged | Closed | m06_t29 | M06Guard29 |  |
| Merged | Merged | m06_t30 | M06Guard30 |  |
| Planned | Planned | m06_t31_01 | M06Guard31Branch1 |  |
| Ready | Ready | m06_t31_02 | M06Guard31Branch2 |  |
| Assigned | Assigned | m06_t31_03 | M06Guard31Branch3 |  |
| Building | Building | m06_t31_04 | M06Guard31Branch4 |  |
| InReview | InReview | m06_t31_05 | M06Guard31Branch5 |  |
| Fixing | Fixing | m06_t31_06 | M06Guard31Branch6 |  |
| Blocked | Blocked | m06_t31_07 | M06Guard31Branch7 |  |
| Escalated | Escalated | m06_t31_08 | M06Guard31Branch8 |  |
| Merged | Merged | m06_t32 | M06Guard32 |  |
| Assigned | Blocked | m06_t33_01 | M06Guard33Branch1 |  |
| Building | Blocked | m06_t33_02 | M06Guard33Branch2 |  |
| InReview | Blocked | m06_t33_03 | M06Guard33Branch3 |  |
| Fixing | Blocked | m06_t33_04 | M06Guard33Branch4 |  |
| Blocked | Assigned | m06_t35_01 | M06Guard35Branch1 |  |
| Blocked | Building | m06_t35_02 | M06Guard35Branch2 |  |
| Blocked | InReview | m06_t35_03 | M06Guard35Branch3 |  |
| Blocked | Fixing | m06_t35_04 | M06Guard35Branch4 |  |
| Blocked | Blocked | m06_t37 | M06Guard37 |  |
| Assigned | Escalated | m06_t38_01 | M06Guard38Branch1 |  |
| Building | Escalated | m06_t38_02 | M06Guard38Branch2 |  |
| InReview | Escalated | m06_t38_03 | M06Guard38Branch3 |  |
| Fixing | Escalated | m06_t38_04 | M06Guard38Branch4 |  |
| Blocked | Escalated | m06_t39 | M06Guard39 |  |
| Escalated | Assigned | m06_t40_01 | M06Guard40Branch1 |  |
| Escalated | Building | m06_t40_02 | M06Guard40Branch2 |  |
| Escalated | InReview | m06_t40_03 | M06Guard40Branch3 |  |
| Escalated | Fixing | m06_t40_04 | M06Guard40Branch4 |  |
| Escalated | Blocked | m06_t41 | M06Guard41 |  |
| Escalated | Cancelled | m06_t42 | M06Guard42 |  |
| Escalated | Escalated | m06_t43 | M06Guard43 |  |
| Assigned | Assigned | m06_t44_01 | M06Guard44Branch1 |  |
| Building | Building | m06_t44_02 | M06Guard44Branch2 |  |
| InReview | InReview | m06_t44_03 | M06Guard44Branch3 |  |
| Fixing | Fixing | m06_t44_04 | M06Guard44Branch4 |  |
| Blocked | Blocked | m06_t44_05 | M06Guard44Branch5 |  |
| Escalated | Escalated | m06_t44_06 | M06Guard44Branch6 |  |
| Assigned | Assigned | m06_t45_01 | M06Guard45Branch1 |  |
| Building | Building | m06_t45_02 | M06Guard45Branch2 |  |
| InReview | InReview | m06_t45_03 | M06Guard45Branch3 |  |
| Fixing | Fixing | m06_t45_04 | M06Guard45Branch4 |  |
| Blocked | Blocked | m06_t45_05 | M06Guard45Branch5 |  |
| Escalated | Escalated | m06_t45_06 | M06Guard45Branch6 |  |
| Building | Ready | m06_t46_01 | M06Guard46Branch1 |  |
| Building | Ready | m06_t46_02 | M06Guard46Branch2 |  |
| InReview | Ready | m06_t46_03 | M06Guard46Branch3 |  |
| InReview | Ready | m06_t46_04 | M06Guard46Branch4 |  |
| Fixing | Ready | m06_t46_05 | M06Guard46Branch5 |  |
| Fixing | Ready | m06_t46_06 | M06Guard46Branch6 |  |
| Blocked | Ready | m06_t46_07 | M06Guard46Branch7 |  |
| Blocked | Ready | m06_t46_08 | M06Guard46Branch8 |  |
| Planned | Cancelled | m06_t48_01 | M06Guard48Branch1 |  |
| Ready | Cancelled | m06_t48_02 | M06Guard48Branch2 |  |
| Assigned | Cancelled | m06_t49_01 | M06Guard49Branch1 |  |
| Building | Cancelled | m06_t49_02 | M06Guard49Branch2 |  |
| InReview | Cancelled | m06_t49_03 | M06Guard49Branch3 |  |
| Fixing | Cancelled | m06_t49_04 | M06Guard49Branch4 |  |
| Blocked | Cancelled | m06_t49_05 | M06Guard49Branch5 |  |
| Closed | Closed | m06_t52 | M06Guard52 |  |

## Operating row ledger

For E205, T03 observes only a named predecessor's tracker closure and still requires authoritative predecessor completion before readiness. T29, T30 and T31 observe only this case's exact ticket. Same-event eligibility and premature-closure routes therefore do not compete for the same subject. Before all required merge receipts exist, do not project an unauthorized partial merge as a complete delivery or a selected authorized merge.

| Row | From | Recorded event | Actor role | Guard and qualified evidence | To | Permitted effect or recorded observation | Event disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M06-SubmitManagedBuilding | Assigned | Original recorded E158 with the authenticated native managed-submit input in its immutable cut | Current capability-qualified managed submitter through Board | M06ManagedSubmitBuilding; no future E160/provider fact in the selection guard | Building | Propose M06-ManagedSubmit through M31; the existing M06-CommitStart alone completes the exact selected target after real receipt/current checks | Original E040 and applicable sole M29 E161 at the same successful owning commit; none at selection/proposal |
| M06-SubmitManagedFixing | Assigned | Original recorded E158 with the authenticated native managed-submit input in its immutable cut | Current capability-qualified managed submitter through Board | M06ManagedSubmitFixing; independently qualified exclusive current Fixing resume | Fixing | Same protected proposal; the existing M06-CommitStart alone completes the exact selected Fixing target | Original E040 and applicable sole M29 E161 at that same successful owning commit; none before completion |
| M06-T02 | Planned | E038 `change.ready` | Board planning controller | `M06Guard02`. Exact original M04 receipt, current M06 case identity and revision, and independently verified G06-start | Ready | none | None. |
| M06-T03-01 | Planned | E012 `work.accepted` | Planner | `M06Guard03Branch1`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T03-02 | Planned | E018 `design.approved` | Authorized design owner | `M06Guard03Branch2`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T03-03 | Planned | E033 `grant.approved` | Planner | `M06Guard03Branch3`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T03-04 | Planned | E029 `plan.committed` | Board planning controller | `M06Guard03Branch4`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T03-05 | Planned | E030 `plan.hold_changed` | Planner or authorized controller | `M06Guard03Branch5`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T03-06 | Planned | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard03Branch6`. The source event is attributed, concerns this planned case or named predecessor, and may change an exact current start prerequisite | Planned | re-evaluate G06-start | Route the original cause and affected case to the M04 planning controller's owning readiness decision. M06 does not emit E038. |
| M06-T04 | Ready | E329 `change.unready` | Board planning controller | `M06Guard04`. Exact original M04 receipt, current M06 case identity and revision, and the named G06-start rule verified false. A T18 cause additionally requires its exact cancellation outbox and proved current loss without a covering successor. | Planned | none | None. |
| M06-T05 | Ready | E039 `change.assigned` | Board assignment controller | `M06Guard05`. G06-start still true, G06-lane, G06-grant-claimed, G06-no-competing | Assigned | set `assignment_epoch` | None. |
| M06-T07 | Assigned | E040 `change.started` | Board projection reader | `M06Guard07`. Exact committed E040 for Assigned to Building, verified against the original receipt | Building | Project the committed Building revision. Do not commit, execute or publish. | None. |
| M06-T08 | Assigned | E040 `change.started` | Board projection reader | `M06Guard08`. Exact committed E040 for Assigned to Fixing, verified against the original receipt | Fixing | Project the committed Fixing revision. Do not commit, execute or publish. | None. |
| M06-T09 | Assigned | E041 `change.frozen` | Code lead through Board | `M06Guard09`. G06-adopted, G06-epoch, `resume_point` is InReview, G06-candidate for the preserved head | InReview | clear `resume_point` | Route attributable evidence or the declared handoff under the owning producer: E189 only if no live review covers the head. |
| M06-T11-01 | Assigned | E163 `build.queued` | ix-build queue acceptance authority | `M06Guard11Branch1`. Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Authenticate original accepted nonterminal managed request. A changed or ambiguous binding holds. The event is input evidence, not a case move. | Assigned | Record admissible evidence only. E163 receipt can qualify Board E040 after the protected recheck; E164 admission alone supplies a distinct scheduler fact; E184 confirms the worktree branch. | Only Board publishes E040 after committing the verified guarded move. E163, E164 and E184 retain their original issuers and IDs. |
| M06-T11-02 | Assigned | E164 `build.admitted` | ix-build local scheduler | `M06Guard11Branch2`. Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Keep host placement and admission lease as independent scheduler evidence. Admission alone cannot authorize the Board transition. | Assigned | Record admissible evidence only. E163 receipt can qualify Board E040 after the protected recheck; E164 admission alone supplies a distinct scheduler fact; E184 confirms the worktree branch. | Only Board publishes E040 after committing the verified guarded move. E163, E164 and E184 retain their original issuers and IDs. |
| M06-T11-03 | Assigned | E184 `worktree.bound` | Worktree controller | `M06Guard11Branch3`. Exact authoritative provider evidence linked to this case, revision and epoch; compare source, worktree, request and provider identity where applicable Verify exact authorized worktree binding for this ticket and epoch. | Assigned | Record admissible evidence only. E163 receipt can qualify Board E040 after the protected recheck; E164 admission alone supplies a distinct scheduler fact; E184 confirms the worktree branch. | Only Board publishes E040 after committing the verified guarded move. E163, E164 and E184 retain their original issuers and IDs. |
| M06-T12-01 | Assigned | E049 `change.returned` | Board assignment controller | `M06Guard12Branch1`. G06-custody-disposed | Ready | clear `assignment_epoch`; `resume_point` unchanged | Readiness is rechecked before the next assignment; no replay of the earlier E038. |
| M06-T12-02 | Assigned | E078 `assignment.withdrawn` | Board assignment controller | `M06Guard12Branch2`. G06-custody-disposed | Ready | clear `assignment_epoch`; `resume_point` unchanged | Readiness is rechecked before the next assignment; no replay of the earlier E038. |
| M06-T13 | Building | E041 `change.frozen` | Code lead through Board | `M06Guard13`. G06-epoch, G06-candidate, G06-tests | InReview | request the independent review | Route attributable evidence or the declared handoff under the owning producer: E189. |
| M06-T15-01 | Building | E185 `repo.pull_opened` | GitHub adapter | `M06Guard15Branch1`. Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope | Building | update `candidate` evidence only | None. |
| M06-T15-02 | Building | E186 `repo.draft_changed` | GitHub adapter | `M06Guard15Branch2`. Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope | Building | update `candidate` evidence only | None. |
| M06-T15-03 | Building | E187 `repo.pushed` | GitHub adapter | `M06Guard15Branch3`. Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope | Building | update `candidate` evidence only | None. |
| M06-T15-04 | Building | E188 `repo.status_changed` | GitHub adapter | `M06Guard15Branch4`. Attributed GitHub evidence belongs to the exact current candidate repository and ticket scope | Building | update `candidate` evidence only | None. |
| M06-T16 | InReview | E191 `review.recorded` | Board after Linear readback | `M06Guard16`. G06-review-head | InReview | evaluate merge authorization (M47) | E198 belongs to the M47 authority and must follow its own positive candidate checks. |
| M06-T17 | InReview | E042 `change.findings_recorded` | Board review authority | `M06Guard17`. G06-review-head, at least one open finding | Fixing | none | None. |
| M06-T18 | InReview | E187 `repo.pushed` | GitHub adapter | `M06Guard18`. new head differs from the frozen head | Fixing | the frozen candidate is void; reviews of the old head are superseded unless a correction record covers the delta (T3 section 7.7) | E196 follows from the authorized finding/review reconciliation owner on changed-head evidence. |
| M06-T19 | InReview | E195 `finding.disposed` | Authorized independent reviewer | `M06Guard19`. Authorized independent reviewer and exact candidate/finding scope; record evidence only | InReview | re-evaluate merge authorization | E198 belongs to the M47 authority. |
| M06-T20 | InReview | E201 `repo.pull_merged` | GitHub adapter | `M06Guard20`. Verified provider merge exact required repository/head and M47 authorization; required repository set still incomplete | InReview | Add exact receipt to partial merges without duplicate addition. | None. |
| M06-T21 | InReview | E201 `repo.pull_merged` | GitHub adapter | `M06Guard21`. Verified current M47 authorization and provider receipts for all required repository candidates, including this one | Merged | start delivery check (M48) | M48 handles verified delivery; its E202 is separate. |
| M06-T22 | Fixing | E195 `finding.disposed` | Authorized independent reviewer | `M06Guard22`. Authorized independent reviewer and exact candidate/finding scope | Fixing | record; evaluate whether every finding is terminal | None. |
| M06-T23 | Fixing | E043 `change.refrozen` | Code lead through Board | `M06Guard23`. G06-epoch, G06-candidate for the new head, G06-findings-answered, G06-tests | InReview | request verification of the corrections | E194 is issued by the review/correction authority for named exact findings. |
| M06-T24 | Fixing | E043 `change.refrozen` | Code lead through Board | `M06Guard24`. G06-epoch, head unchanged, G06-findings-terminal (every finding Rejected, Deferred or AcceptedNoChange by the reviewer) | InReview | re-evaluate merge authorization; no push is manufactured | E197 follows only from its own review or merge authority; do not synthesize a push. |
| M06-T26 | Fixing | E187 `repo.pushed` | GitHub adapter | `M06Guard26`. Attributed exact GitHub push belongs to the candidate and scope; record evidence only | Fixing | update `candidate` evidence | None. |
| M06-T27-01 | Building | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch1`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-02 | Building | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch2`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | Building | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-03 | Fixing | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch3`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-04 | Fixing | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch4`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | Fixing | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-05 | Assigned | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch5`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-06 | Assigned | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch6`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | Assigned | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-07 | Blocked | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch7`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-08 | Blocked | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch8`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | Blocked | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-09 | Escalated | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch9`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T27-10 | Escalated | E201 `repo.pull_merged` | GitHub adapter | `M06Guard27Branch10`. Verified exact provider merge in a state with no matching authorized merge route; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | Escalated | Record physically established provider outcomes as observations without honoring them as merge permission. Add named divergence classification authority/effect. | E211 is issued by the authorized divergence source. |
| M06-T28-01 | InReview | E201 `repo.pull_merged` | GitHub adapter | `M06Guard28Branch1`. Verified exact provider merge and affirmative negative M47 authorization evidence; distinguish incomplete provider set from all required provider receipts Verified receipts cover all required provider candidates. | Merged | Retain physical proof and scoped divergence without granting permission. Unknown authorization leaves protected branch selection unknown. | E211 is issued by the authorized divergence source. |
| M06-T28-02 | InReview | E201 `repo.pull_merged` | GitHub adapter | `M06Guard28Branch2`. Verified exact provider merge and affirmative negative M47 authorization evidence; distinguish incomplete provider set from all required provider receipts At least one required provider candidate has no verified receipt. | InReview | Retain physical proof and scoped divergence without granting permission. Unknown authorization leaves protected branch selection unknown. | E211 is issued by the authorized divergence source. |
| M06-T29 | Merged | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard29`. G06-delivered, G06-close-authorized | Closed | release evaluation starts (M49) | Route attributable evidence or the declared handoff under the owning producer: E208 follows from M49. |
| M06-T30 | Merged | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard30`. Exact scoped closure and independently verified false delivery or close-authorization guard | Merged | record a premature closure | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-01 | Planned | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch1`. Exact scoped tracker closure recorded before any verified complete provider merge | Planned | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-02 | Ready | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch2`. Exact scoped tracker closure recorded before any verified complete provider merge | Ready | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-03 | Assigned | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch3`. Exact scoped tracker closure recorded before any verified complete provider merge | Assigned | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-04 | Building | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch4`. Exact scoped tracker closure recorded before any verified complete provider merge | Building | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-05 | InReview | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch5`. Exact scoped tracker closure recorded before any verified complete provider merge | InReview | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-06 | Fixing | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch6`. Exact scoped tracker closure recorded before any verified complete provider merge | Fixing | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-07 | Blocked | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch7`. Exact scoped tracker closure recorded before any verified complete provider merge | Blocked | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T31-08 | Escalated | E205 `tracker.ticket_closed` | Linear adapter | `M06Guard31Branch8`. Exact scoped tracker closure recorded before any verified complete provider merge | Escalated | record a premature closure; the case does not close | Route authority/effect divergence E211 and exact M14 reconciliation observation. |
| M06-T32 | Merged | E085 `intervention.due` | Board clock | `M06Guard32`. E085 binds the current exact closure deadline from the M48 obligation | Merged | Record the due obligation without altering case state or re-emitting the expiry. | Route attributable evidence or the declared handoff under the owning producer: E085. |
| M06-T33-01 | Assigned | E044 `change.blocked` | Authorized case owner | `M06Guard33Branch1`. G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored | Blocked | set `resumes_to` to the state left | None. |
| M06-T33-02 | Building | E044 `change.blocked` | Authorized case owner | `M06Guard33Branch2`. G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored | Blocked | set `resumes_to` to the state left | None. |
| M06-T33-03 | InReview | E044 `change.blocked` | Authorized case owner | `M06Guard33Branch3`. G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored | Blocked | set `resumes_to` to the state left | None. |
| M06-T33-04 | Fixing | E044 `change.blocked` | Authorized case owner | `M06Guard33Branch4`. G06-epoch, G06-block-cause, G06-block-owner and G06-resume-registered; exact block and deadline authored | Blocked | set `resumes_to` to the state left | None. |
| M06-T35-01 | Blocked | E045 `change.unblocked` | Board after verified trigger | `M06Guard35Branch1`. Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Assigned. | Assigned | clear `resumes_to` | None. |
| M06-T35-02 | Blocked | E045 `change.unblocked` | Board after verified trigger | `M06Guard35Branch2`. Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Building. | Building | clear `resumes_to` | None. |
| M06-T35-03 | Blocked | E045 `change.unblocked` | Board after verified trigger | `M06Guard35Branch3`. Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is InReview. | InReview | clear `resumes_to` | None. |
| M06-T35-04 | Blocked | E045 `change.unblocked` | Board after verified trigger | `M06Guard35Branch4`. Verified named block trigger and exact saved state in resumes_to; current custody permits returning to that named state The recorded resumes_to value is Fixing. | Fixing | clear `resumes_to` | None. |
| M06-T37 | Blocked | E085 `intervention.due` | Board clock | `M06Guard37`. E085 binds the current exact block deadline | Blocked | Record due obligation without altering or removing the block. | Route attributable evidence or the declared handoff under the owning producer: E085. |
| M06-T38-01 | Assigned | E046 `change.escalated` | Authorized lead | `M06Guard38Branch1`. G06-epoch, G06-decision-filed and exact named decision owner | Escalated | set `resumes_to` to the state left | None. |
| M06-T38-02 | Building | E046 `change.escalated` | Authorized lead | `M06Guard38Branch2`. G06-epoch, G06-decision-filed and exact named decision owner | Escalated | set `resumes_to` to the state left | None. |
| M06-T38-03 | InReview | E046 `change.escalated` | Authorized lead | `M06Guard38Branch3`. G06-epoch, G06-decision-filed and exact named decision owner | Escalated | set `resumes_to` to the state left | None. |
| M06-T38-04 | Fixing | E046 `change.escalated` | Authorized lead | `M06Guard38Branch4`. G06-epoch, G06-decision-filed and exact named decision owner | Escalated | set `resumes_to` to the state left | None. |
| M06-T39 | Blocked | E046 `change.escalated` | Authorized lead | `M06Guard39`. G06-decision-filed with verified retained prior state and case identity | Escalated | `resumes_to` unchanged (still the state left before the block) | None. |
| M06-T40-01 | Escalated | E047 `change.decision_applied` | Board | `M06Guard40Branch1`. G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Assigned. | Assigned | clear `resumes_to`; apply the decision's named move if it names one | None. |
| M06-T40-02 | Escalated | E047 `change.decision_applied` | Board | `M06Guard40Branch2`. G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Building. | Building | clear `resumes_to`; apply the decision's named move if it names one | None. |
| M06-T40-03 | Escalated | E047 `change.decision_applied` | Board | `M06Guard40Branch3`. G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is InReview. | InReview | clear `resumes_to`; apply the decision's named move if it names one | None. |
| M06-T40-04 | Escalated | E047 `change.decision_applied` | Board | `M06Guard40Branch4`. G06-decision-resolved, discriminator continue and exact prior state; any named effect still needs its separate guarded transition The recorded resumes_to value is Fixing. | Fixing | clear `resumes_to`; apply the decision's named move if it names one | None. |
| M06-T41 | Escalated | E047 `change.decision_applied` | Board | `M06Guard41`. G06-decision-resolved, discriminator still_blocked, G06-block-owner and exact current G06-resume-registered | Blocked | `resumes_to` unchanged | None. |
| M06-T42 | Escalated | E048 `change.cancelled` | Board for the owner | `M06Guard42`. G06-decision-resolved with exact cancellation authority and G06-not-merged | Cancelled | Record cancellation and retained custody obligations through M49. | None. |
| M06-T43 | Escalated | E085 `intervention.due` | Board clock | `M06Guard43`. E085 binds the current entered Escalated state and exact decision-owned deadline | Escalated | Open an independent reminder obligation through M14; leave the decision with its owner. | Route attributable evidence or the declared handoff under the owning producer: E085. |
| M06-T44-01 | Assigned | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch1`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | Assigned | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T44-02 | Building | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch2`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | Building | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T44-03 | InReview | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch3`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | InReview | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T44-04 | Fixing | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch4`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | Fixing | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T44-05 | Blocked | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch5`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | Blocked | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T44-06 | Escalated | E076 `assignment.transfer_requested` | Coordinator | `M06Guard44Branch6`. Attributable authorized coordinator transfer intent, exact original case/epoch and no competing transfer | Escalated | Mark transfer pending; do not grant the proposed replacement work rights. | None. |
| M06-T45-01 | Assigned | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch1`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | Assigned | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T45-02 | Building | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch2`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | Building | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T45-03 | InReview | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch3`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | InReview | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T45-04 | Fixing | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch4`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | Fixing | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T45-05 | Blocked | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch5`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | Blocked | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T45-06 | Escalated | E077 `assignment.transferred` | Board after fencing | `M06Guard45Branch6`. G06-old-fenced and verified fresh owner/epoch advance; retain progress and bound evidence | Escalated | progress is kept: candidate, review records, findings, `resumes_to` | None. |
| M06-T46-01 | Building | E049 `change.returned` | Board assignment controller | `M06Guard46Branch1`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-02 | Building | E078 `assignment.withdrawn` | Board assignment controller | `M06Guard46Branch2`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-03 | InReview | E049 `change.returned` | Board assignment controller | `M06Guard46Branch3`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-04 | InReview | E078 `assignment.withdrawn` | Board assignment controller | `M06Guard46Branch4`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-05 | Fixing | E049 `change.returned` | Board assignment controller | `M06Guard46Branch5`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-06 | Fixing | E078 `assignment.withdrawn` | Board assignment controller | `M06Guard46Branch6`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-07 | Blocked | E049 `change.returned` | Board assignment controller | `M06Guard46Branch7`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T46-08 | Blocked | E078 `assignment.withdrawn` | Board assignment controller | `M06Guard46Branch8`. G06-custody-disposed | Ready | set `resume_point` to the state left (for Blocked: its `resumes_to`); keep candidate, reviews and findings; clear `assignment_epoch` and `resumes_to` | Only independently established unready evidence can trigger the later E329. |
| M06-T48-01 | Planned | E048 `change.cancelled` | Planner or owner | `M06Guard48Branch1`. Verified cancellation authority and reason retained against exact case revision | Cancelled | none | None. |
| M06-T48-02 | Ready | E048 `change.cancelled` | Planner or owner | `M06Guard48Branch2`. Verified cancellation authority and reason retained against exact case revision | Cancelled | none | None. |
| M06-T49-01 | Assigned | E048 `change.cancelled` | Authorized case owner | `M06Guard49Branch1`. reason recorded, G06-not-merged | Cancelled | remaining custody (worktree, open pull request, live builds, children) becomes obligations in M49 | E206 from the release authority as separately recorded custody obligations. |
| M06-T49-02 | Building | E048 `change.cancelled` | Authorized case owner | `M06Guard49Branch2`. reason recorded, G06-not-merged | Cancelled | remaining custody (worktree, open pull request, live builds, children) becomes obligations in M49 | E206 from the release authority as separately recorded custody obligations. |
| M06-T49-03 | InReview | E048 `change.cancelled` | Authorized case owner | `M06Guard49Branch3`. reason recorded, G06-not-merged | Cancelled | remaining custody (worktree, open pull request, live builds, children) becomes obligations in M49 | E206 from the release authority as separately recorded custody obligations. |
| M06-T49-04 | Fixing | E048 `change.cancelled` | Authorized case owner | `M06Guard49Branch4`. reason recorded, G06-not-merged | Cancelled | remaining custody (worktree, open pull request, live builds, children) becomes obligations in M49 | E206 from the release authority as separately recorded custody obligations. |
| M06-T49-05 | Blocked | E048 `change.cancelled` | Authorized case owner | `M06Guard49Branch5`. reason recorded, G06-not-merged | Cancelled | remaining custody (worktree, open pull request, live builds, children) becomes obligations in M49 | E206 from the release authority as separately recorded custody obligations. |
| M06-T52 | Closed | E001 `evidence.observed` | Linear adapter | `M06Guard52`. Exact E001 read observation of tracker reopening for the already Closed original | Closed | the case stays Closed; reopening is M48 Reopened and new work is a new intake (M01) | Reconciliation routes E211 and any new proposal via E010 through their owning authorities. Original closure is immutable. |

Provider operations listed here are routed through the exact owning adapter. An operation that needs protected authority reserves it, dispatches once or reconciles the original, and verifies the provider readback before committing; the row description never bypasses that check. For a source row with several alternatives, the named event discriminator and verified current predicates identify one branch. Resolve bare event names to their issuer-qualified catalogue identities before comparison.

## Creation, refusal and recovery

| Draft row | Boundary | Basis |
| --- | --- | --- |
| M06-T01 | Creation or pre-creation refusal | Only a Board-issued E330 binding the exact current Linear ticket readback and a verified origin may establish Planned. Intake origin cites E012. Plan origin cites E026 and carries the matching plan item under that immutable revision. Compare-and-set one case identity per ticket. If E330 records intake origin before plan membership, the case cannot reach Ready until G06-start verifies committed membership. |

| Diagnostic row | State | Input | Disposition |
| --- | --- | --- | --- |
| M06-T06 | Ready | E039 | Prove which assignment guard is false and direct original claim disposition to M05. The case stays Ready. An unknown input never grants or releases pending custody. |
| M06-T10 | Assigned | E040 | A verified missing adoption refuses exact start. Unknown adoption is a separate no-effect hold. |
| M06-T14 | Building | E041 | A verified false candidate/test gate refuses freeze. Missing evidence remains unknown. |
| M06-T25 | Fixing | E043 | A verified false disposition prerequisite refuses refreeze. |
| M06-T34 | Assigned, Building, InReview, Fixing | E044 | A verified false typed block prerequisite refuses the block. |
| M06-T36 | Blocked | E045 | A verified false resume trigger refuses unblock. |
| M06-T47 | Escalated | E049 or E078 | A live unresolved decision rules out return of the case; use the authorized transfer path if scope permits. |
| M06-T50 | Assigned, Building, InReview, Fixing, Blocked | E048 | A verified prior partial merge refuses cancellation. Retain existing physical outcomes and route escalation. |
| M06-T51 | Merged | E048 | Cancellation of a merged case is refused. Delivery reconciliation stays with M48. |
| M06-T90 | Any recorded state | replayed issuer-qualified event | The same recorded result is returned. Replays carry the original event identity and never repeat a provider action. |
| M06-T91 | Any recorded state | event scoped to a stale revision or generation | Refuse this move with current evidence identity. Retain state, custody and original receipts. |
| M06-T92 | Any applicable candidate | guard input unavailable, stale, contradictory or wrong authority | Return unknown naming the missing or conflicting facts. Publish a diagnostic record only; a separate authorized move can later route an obligation. |

A verified impossible alternative is a diagnostic outcome. An unknown prerequisite stays unknown. Exact ineffective readback, lost receipts, crash, stale lease, cancelled requests and competing claims are reconciled against the original attempt via M31 and the subject owner. An event without a declared applicable row gives a no-effect refusal. No terminal state admits a new protected execution move; a terminal diagnostic can still retain separately attributed evidence.

## Guard evidence register

| Guard input | Verified condition | Evidence and authority | Unknown or refusal disposition in source |
| --- | --- | --- | --- |
| G06-ticket | The exact tracker ticket is independently verified and bound to an authorized intake or plan origin. Committed plan membership is separately required for Ready | Tracker readback, M01 or M04 as applicable | no move |
| G06-one-case | No other case exists for the ticket | Case store, conditional write | refuse |
| G06-start | T3 section 7.1: in current scope; sufficiently specified; governing design revision Approved (M02); planner authorization (M05 grant Approved or later, unspent for this ticket); project active; applicable FR-098 dependency edges are met at this exact governing revision and cut; in the current eligible layer of the governing plan (M04 Committed, not Held for this member); tracker status permits a start; no competing assignment, worktree, active pull request or ownership claim; no hold or pause forbids it | M02, M03, M04, M05, tracker and GitHub readings, M12 | result Unverified with the missing facts named; no move |
| G06-lane | The lane is compatible and has capacity (section 7.1 items 10 and 11) | M09, M13 | no move |
| G06-grant-claimed | The grant claim for this ticket is outstanding and matches | M05 | refuse |
| G06-no-competing | No other current assignment holds the ticket | M12, conditional write | refuse |
| G06-adopted | The assignment was adopted by the intended recipient generation (E075) | M12, M21 | no move |
| G06-epoch | The event's assignment epoch equals the case's | Event envelope | refuse `stale_epoch` |
| G06-binding | An independently verified E184 exact worktree binding or the same protected E163 accepted nonterminal request receipt for this case revision and epoch. Provider observation must show queued, admitted or running. E164 alone cannot qualify the request | M35, ix-build queue and protected Board receipt | unknown |
| G06-candidate | A pull request exists, is not a draft, and the named head is its current head | GitHub reading | no move |
| G06-tests | Every test required by the declared policy independently qualifies under the successful-original-result rule below for the exact candidate/head and prescribed environment | ix-build results (M36) | no move; named false or unknown test/output evidence |
| G06-review-head | The review record names the case's frozen head | M45 record | refuse |
| G06-findings-answered | Every open finding has a proposed disposition | M46 | false |
| G06-findings-terminal | Every finding is in a terminal M46 state, set by the reviewer | M46 | no move |
| G06-merge-authorized | M47 authorized the exact original execution attempt for this head, target and case revision, with valid provider receipt binding | M47 protected intent and exact provider readback | Unknown. Retain the independent observed provider fact without authorizing the merge or treating the authority as verified false |
| G06-delivered | M48 is Delivered: every required part of the ticket is on its target | M48 | no move |
| G06-close-authorized | M48 issued close authorization (E203) | M48 | no move |
| G06-block-cause | The block names a cause from a closed probe result | Exception record | false |
| G06-block-owner | A responsible person or ticket is named and is itself open | Tracker reading, identity | no move |
| G06-resume-registered | A wait with a verified resume is registered for this case and epoch (M24) | M24 | false |
| G06-trigger-verified | The block's named resume trigger was observed | The trigger's own authority | no move |
| G06-decision-filed | An operator decision is Waiting or Investigating for this case (E108) | M23 | no move |
| G06-decision-resolved | That decision is Resolved (E110) and its answer is attached | M23 | no move |
| G06-old-fenced | The previous epoch's session is fenced or released and its custody is disposed | M12, M26, M49 | no move |
| G06-custody-disposed | The withdrawing lane's children, effects and waits are settled or handed to named owners | M49 | no move |
| G06-not-merged | No merge is confirmed for the case | GitHub reading | no move |
| G06-start-authority | The approved current design, exact assignment-bound grant receipt and current protected start operation are verified. Revoked authority cannot establish a new start. | M02, M03, M05, M12, M21, case controller and pinned provider | unknown |


G06-tests has one successful-original-result rule for both T13 freeze and T23 changed-head refreeze. Independently read the governing policy and its complete applicable test/output requirements for the exact candidate/head and prescribed environment. For every required test, retrieve the original authenticated M36 terminal result and each required output; verify successful outcome and the original request, source, operation and applicable placement/attempt identities. A failed run, cancellation even with exit zero, unknown outcome, foreign attempt or placement, wrong head/environment, missing required output or a receipt that merely exists earns no passing credit. A missing policy or unknown requirement applicability holds. An independently verified policy requiring no tests is the only empty-set success. M35 T10/T11 continue recording all terminal outcomes as facts; recording them does not qualify G06-tests. T24 retains the unchanged candidate and existing facts, adds no success credit and cannot bypass M47's current test guard. This rule adds no diagnostic InReview route.

The source descriptions of false or refusal apply only when the named authority verifies the negative. A missing fact remains unknown and returns its expected source and owner. Current subject revision, actor binding, event producer and receipt identity apply to all conditions.

The focused [review-entry outcome proof](../../formal/Evidence-M47-review-entry-checks.md) covers both G06-tests uses, cancellation with exit zero, original binding/output failures, known-empty versus missing policy and unchanged-head/no-new-credit T24. It supplies bounded specification evidence only.

## Clock ownership

| Clock | Start | Expiry | Cancellation anchor | Operating rule and status |
| --- | --- | --- | --- | --- |
| change_inactivity | E040 | E085 | E205 | Thirty elapsed minutes from the latest qualifying delivery progress on the exact case and the known clock domain; supported by T2/T3. Accepted qualifying activity resets only this timer. E085 names AdvanceStalledArtifact and cannot prove abandonment. |
| block_due | E044 | E085 | E045 | D-028 declares `block_due` without a default. An authorized block supplies its own explicit due timestamp and named resume trigger. Board's authoritative deadline evaluator verifies the current case revision and block ID. No automatic unblock or reassignment follows expiry. |
| decision_due | E046 | E085 | E047 | D-028 declares `decision_due` with no value or default. Once the owner sets it before implementation, measure it from verified filing with the decision owner and bind the exact decision record and current revision. Expiry requests IssueReminder through M14 without making the decision. |
| closure_due | E201 | E085 | E205 | D-028 declares `closure_due` with no value or default. Measure it from verified full provider merge only with a qualified value. M48 owns the closure obligation and deadline, and the Board deadline evaluator publishes E085. Timeout requests CompleteClosure. It cannot imply delivery or a closed tracker ticket. |

## Payload and producer bindings

| Draft event reference | Publisher | Subject | Envelope coordinates | Logical payload fields (draft schema) |
| --- | --- | --- | --- | --- |
| E001 `evidence.observed` | Owning source adapter | `fact_key` | — | `fact_key:FactKey`, `value:FactValue`, `revision:Revision`, `coverage:Coverage` |
| E012 `work.accepted` | Planner | `work_request` | — | `request:WorkRequest`, `ticket:Ticket?`, `acceptance:DecisionRef`. A ticket reference requires verified readback. |
| E018 `design.approved` | Authorized design owner | `specification` | — | `revision:SpecRevision`, `acceptance_evidence:EvidenceRef[]` |
| E029 `plan.committed` | Board planning controller | `plan` | — | `validated_revision:PlanRevision`, `plan:Plan`, `graph:DependencyGraphRef` |
| E030 `plan.hold_changed` | Planner or authorized controller | `plan` | — | `hold:HoldRef`, `cause:Reason`, `affected_subjects:SubjectRef[]`, `release_condition:TriggerRef` |
| E033 `grant.approved` | Planner | `approval` | P | `grant:Approval`, `scope_revision:ProgramRevision`, `approval_evidence:EvidenceRef[]` |
| E038 `change.ready` | Board planning controller | `case` | P? C A? | `case:Case`, `eligibility:DecisionRef`, `approval_evidence:EvidenceRef[]` |
| E039 `change.assigned` | Board assignment controller | `case` | P? C A | `case:Case`, `lane:LaneAddress`, `assignment_epoch:AssignmentEpoch` |
| E040 `change.started` | Board after verified coder or managed submission | `case` | P? C A? | `case:Case`, `binding:Choice(worktree:Worktree,request:BuildRequest)` |
| E041 `change.frozen` | Code lead through Board | `case` | P? C A? | `case:Case`, `pr:RepositoryCandidate`, `head:GitCommit`, `evidence:EvidenceRef[]` |
| E042 `change.findings_recorded` | Board review authority | `case` | P? C A? | `case:Case`, `review:Review`, `finding_ids:Finding[]` |
| E043 `change.refrozen` | Code lead through Board | `case` | P? C A? | `case:Case`, `head:GitCommit`, `disposition_evidence:EvidenceRef[]` |
| E044 `change.blocked` | Authorized case owner | `case` | P? C A? | `case:Case`, `cause:Reason`, `responsible_party:Principal`, `resume_trigger:TriggerRef` |
| E045 `change.unblocked` | Board after verified trigger | `case` | P? C A? | `case:Case`, `prior_state:StateId`, `evidence:EvidenceRef[]` |
| E046 `change.escalated` | Authorized lead | `case` | P? C A? | `case:Case`, `decision_request:Escalation` |
| E047 `change.decision_applied` | Board | `case` | P? C A? | `case:Case`, `operator_decision:DecisionRef`, `resulting_move:TransitionId` |
| E048 `change.cancelled` | Authorized case owner | `case` | P? C A? | `case:Case`, `reason:Reason`, `remaining_custody:CustodyRef[]` |
| E049 `change.returned` | Board assignment controller | `case` | P? C A? | `case:Case`, `preserved_evidence:EvidenceRef[]`, `release_disposition:Disposition` |
| E076 `assignment.transfer_requested` | Coordinator | `assignment` | P? C? A? | `previous_owner:LaneAddress`, `successor:LaneAddress`, `preserved_work:EvidenceRef[]` |
| E077 `assignment.transferred` | Board after fencing | `assignment` | P? C? A | `old_epoch:AssignmentEpoch`, `new_epoch:AssignmentEpoch`, `custody_proof:EvidenceRef[]` |
| E078 `assignment.withdrawn` | Board | `assignment` | P? C? A? | `assignment:Assignment`, `cause:Reason`, `retained_obligations:Obligation[]` |
| E085 `intervention.due` | Board deadline evaluator | `obligation` | P? | `condition:Obligation`, `due_at:Instant`, `proposed_action:ActionKind` |
| E163 `build.queued` | ix-build requester/queue | `build_request` | P? C? A? V? | `request:BuildRequest`, `requester:Principal`, `source:SourceRevision`, `command:CommandRef`, `case_binding:CaseBinding?` |
| E164 `build.admitted` | ix-build local scheduler | `build_request` | P? C? A? V? | `request:BuildRequest`, `placement:Placement`, `admission_lease:AdmissionLease` |
| E184 `worktree.bound` | Worktree controller | `worktree` | P? C | `case:Case`, `path_identity:PathRef`, `branch:GitRef`, `repository:RepositoryRef` |
| E185 `repo.pull_opened` | GitHub adapter | `repository_candidate` | C? | `repository:RepositoryRef`, `pr:RepositoryCandidate`, `head:GitCommit`, `base:GitCommit`, `draft:Bool` |
| E186 `repo.draft_changed` | GitHub adapter | `repository_candidate` | C? | `pr:RepositoryCandidate`, `head:GitCommit`, `prior_draft:Bool`, `current_draft:Bool` |
| E187 `repo.pushed` | GitHub adapter | `repository_ref` | — | `repository:RepositoryRef`, `ref:GitRef`, `prior_head:GitCommit?`, `current_head:GitCommit?` |
| E188 `repo.status_changed` | GitHub adapter | `repository_candidate` | C? | `pr:RepositoryCandidate`, `change:Choice(checks:CheckRef[],conflict:Truth,open:Unit,closed:Unit)` |
| E191 `review.recorded` | Board after Linear readback | `review` | P? C? A? | `review:Review`, `exact_head:GitCommit`, `method:ReviewMethod`, `author:Principal`, `record_id:ProviderReceipt` |
| E195 `finding.disposed` | Authorized independent reviewer | `finding` | — | `finding:Finding`, `outcome:FindingDisposition`, `evidence:EvidenceRef[]`, `applicable_head:GitCommit` |
| E201 `repo.pull_merged` | GitHub adapter | `repository_candidate` | C? I? | `pr:RepositoryCandidate`, `head:GitCommit`, `target:GitRef`, `merge_commit:GitCommit` |
| E205 `tracker.ticket_closed` | Linear adapter | `ticket` | C? I? | `ticket:Ticket`, `revision:TrackerRevision`, `status:TrackerState`, `receipt:ProviderReceipt` |
| E329 `change.unready` | Board planning controller | `case` | P? C A? | `case:Case`, `failed_start_condition:RuleRef` |
| E330 `change.created` | Board case controller | `case` | P? C A? | `case:Case`, `ticket:Ticket`, `origin:Choice(intake:EventRef,plan:EventRef)`, `plan_item:PlanItemRef?`. `plan_item` is present exactly for plan origin. |

These are logical fields and requiredness from the current catalogue draft. Decode by the owning versioned adapter, then verify identity, producer and scope. Unapproved field proposals, producer/consumer conflicts or failed cross-joins hold the affected row. Provider receipts and derived Board process events preserve separate issuer-qualified IDs.

## Case invariants and implementation boundary

**Declared managed submission.** The target-specific M06-SubmitManagedBuilding/Fixing rows and [M06-ManagedSubmit](managed-submit-operation.md) bind the original recorded preselection E158/native input, exact open role/task-kind/model, original later E160 and M31 submission to the sole existing M06-CommitStart result. From/To describe the intended final business move. Selection/proposal does not apply the row or increment the case. The existing owning commit alone completes the exact selected target after real receipt/current checks and records original E040 plus the applicable original M29 E161 outbox in that same owner transaction. No self-state-target override, second case write or new business commit is introduced. Missing installed declarations, authenticated original sources or native/source qualification leaves the route unsupported.

**M06-CommitStart.** The Board case controller owns this protected process operation under FR-057-AC-29. Under the original Assigned case revision and assignment epoch reservation it checks current approval and grant authority, re-evaluates the exact case's FR-098 typed dependency edges against the current governing plan and evidence fence, and checks the exact adopted actor and worktree or managed-provider binding, and the verified original nonterminal acceptance for a managed request. An E184 worktree binding can satisfy the declared worktree path. An E164 scheduler admission or an unverified E163 cannot establish the managed start binding. An open or unresolved edge prevents a new start. The protected write compares the evaluated plan and evidence fence before commit. The successful compare-and-set installs Building or the qualified Fixing resume, clears the resume marker and retains the original receipt and its event identity. Board records E040 with that same committed decision. Recovery reads the original process move and original event identity. Neither a provider fact alone nor an E040 projection can invoke M06-CommitStart.

T07 and T08 are read-only projections of that existing move. The source and target in the transition table describe the committed revisions, not a new command. Replays project the same recorded result without a new write, dispatch or publication. Later changes to approval or grant status do not authorize a repeat or erase historical evidence.

1. One case per ticket; one current assignment epoch per case.
2. No row reaches Assigned except T05, and T05 requires G06-start at assignment. Start additionally requires current scoped approval at E040.
3. Merged is entered only on GitHub's own merge event. An unauthorized physical merge is always recorded as evidence. Entering Merged also requires the complete required provider set. Unknown authorization holds protected selection.
4. Closed is entered only from Merged with verified delivery and a tracker readback.
5. Blocked and Escalated always hold a `resumes_to`; every block has a named owner and a registered resume.
6. Returning or transferring work never discards the candidate, reviews or findings.
7. A stale epoch can move nothing.

| Existing entry point or mechanism | Design disposition |
| --- | --- |
| `spec/functional/FR-057-lead-stop.md` FR-057-AC-29; `src/lead/managed_build.rs` and `src/fleet/ledger/declared_cases/adopt/build_start.rs` | Keep #437's protected attempt, exact provider acceptance and recovery; it supplies E163/provider evidence and Board E040 without needing scheduler admission first. |
| `src/plan/controller.rs`, `src/plan/edit.rs` and `src/plan/lifecycle.rs` | Keep versioned compare/write, role dispatcher and timeline evidence; replace independently authored state/transition policy once the owner specification and migration qualify. |
| T3 §9.3, §9.6 duplicate `role_state.rs` and Runtime `role_turn.rs` lists | Propose retiring redundant state/move tables after callers prove equivalence and consumption of this contract. This spec records the deletion boundary only; it does not remove current behavior. |
| `src/plan/delivery/state.rs`, `src/plan/delivery/write.rs` and protected handoff code | Keep exact delivery/readback and handoff authorities; M06 consumes their scoped facts while M48/M49 retain delivery and release policy. |

Changes are specification-only. Deletion candidates require later mapped implementation and conformance checks. Trustee scope, authority and lifecycle rules live with the owning repositories.

## Reachability and exit coverage

[Change authority FSL model](change-authorization.fsl) and [native run request](change-authorization.run.json) check that an unapproved change cannot authorize start or merge. The model evaluates 29,160 start, 9,720 merge and 36 read-only projection combinations, plus traces distinguishing accepted managed evidence, scheduler admission and provider merge observation. A committed E040 is rejected as a protected-start input and its projection has no write, dispatch or publish path. Run `fsl run change-authorization.run.json` from this directory. The result is `true` under one pinned case snapshot, an exact actor/revision/epoch and modelled provider receipts. The model was checked with FSL 0.4.1 and does not certify provider identity verification or actual adapter custody.

| State | Path from verified creation | At least one source row with distinct target |
| --- | --- | --- |
| Planned | Initial state after exact creation | M06-T02 |
| Ready | M06-T02 | M06-T04 |
| Assigned | M06-T02 → M06-T05 | M06-T07 |
| Building | M06-T02 → M06-T05 → M06-T07 | M06-T13 |
| InReview | M06-T02 → M06-T05 → M06-T09 | M06-T17 |
| Fixing | M06-T02 → M06-T05 → M06-T08 | M06-T23 |
| Merged | M06-T02 → M06-T05 → M06-T27-05 | M06-T29 |
| Closed | M06-T02 → M06-T05 → M06-T27-05 → M06-T29 | Terminal |
| Blocked | M06-T02 → M06-T05 → M06-T33-01 | M06-T27-07 |
| Escalated | M06-T02 → M06-T05 → M06-T38-01 | M06-T27-09 |
| Cancelled | M06-T48-01 | Terminal |

Breadth-first enumeration of the normalized transition graph reaches 11 of 11 declared states. Every nonterminal state has a declared route to a distinct state under its recorded guard conditions. This proves structural graph coverage only. Provider availability, cross-machine progress, configured clocks and qualified receipt bindings are separate obligations.

## Draft row trace

| Source row | Declared disposition | Reason |
| --- | --- | --- |
| FR-057-AC-29 managed submission | M06-SubmitManagedBuilding, M06-SubmitManagedFixing | Explicit pre-provider selected targets bind the existing permitted submission to sole M06-CommitStart completion; future provider receipts are not selection facts. |
| M06-T01 | Creation boundary | Only a Board-issued E330 binding the exact current Linear ticket readback and a verified origin may establish Planned. Intake origin cites E012. Plan origin cites E026 and carries the matching plan item under that immutable revision. Compare-and-set one case identity per ticket. If E330 records intake origin before plan membership, the case cannot reach Ready until G06-start verifies committed membership. |
| M06-T02 | M06-T02 | Retained as a typed, guarded operation. |
| M06-T03 | M06-T03-01, M06-T03-02, M06-T03-03, M06-T03-04, M06-T03-05, M06-T03-06 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T04 | M06-T04 | Retained as a typed, guarded operation. |
| M06-T05 | M06-T05 | Retained as a typed, guarded operation. |
| M06-T06 | Diagnostic only | Prove which assignment guard is false and direct original claim disposition to M05. The case stays Ready. An unknown input never grants or releases pending custody. |
| M06-T07 | M06-T07 | Read-only projection of the original M06-CommitStart record. |
| M06-T08 | M06-T08 | Read-only projection of the original M06-CommitStart record. |
| M06-T09 | M06-T09 | Retained as a typed, guarded operation. |
| M06-T10 | Diagnostic only | A verified missing adoption refuses exact start. Unknown adoption is a separate no-effect hold. |
| M06-T11 | M06-T11-01, M06-T11-02, M06-T11-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T12 | M06-T12-01, M06-T12-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T13 | M06-T13 | Retained as a typed, guarded operation. |
| M06-T14 | Diagnostic only | A verified false candidate/test gate refuses freeze. Missing evidence remains unknown. |
| M06-T15 | M06-T15-01, M06-T15-02, M06-T15-03, M06-T15-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T16 | M06-T16 | Retained as a typed, guarded operation. |
| M06-T17 | M06-T17 | Retained as a typed, guarded operation. |
| M06-T18 | M06-T18 | Retained as a typed, guarded operation. |
| M06-T19 | M06-T19 | Retained as a typed, guarded operation. |
| M06-T20 | M06-T20 | Retained as a typed, guarded operation. |
| M06-T21 | M06-T21 | Retained as a typed, guarded operation. |
| M06-T22 | M06-T22 | Retained as a typed, guarded operation. |
| M06-T23 | M06-T23 | Retained as a typed, guarded operation. |
| M06-T24 | M06-T24 | Retained as a typed, guarded operation. |
| M06-T25 | Diagnostic only | A verified false disposition prerequisite refuses refreeze. |
| M06-T26 | M06-T26 | Retained as a typed, guarded operation. |
| M06-T27 | M06-T27-01, M06-T27-02, M06-T27-03, M06-T27-04, M06-T27-05, M06-T27-06, M06-T27-07, M06-T27-08, M06-T27-09, M06-T27-10 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T28 | M06-T28-01, M06-T28-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T29 | M06-T29 | Retained as a typed, guarded operation. |
| M06-T30 | M06-T30 | Retained as a typed, guarded operation. |
| M06-T31 | M06-T31-01, M06-T31-02, M06-T31-03, M06-T31-04, M06-T31-05, M06-T31-06, M06-T31-07, M06-T31-08 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T32 | M06-T32 | Retained as a typed, guarded operation. |
| M06-T33 | M06-T33-01, M06-T33-02, M06-T33-03, M06-T33-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T34 | Diagnostic only | A verified false typed block prerequisite refuses the block. |
| M06-T35 | M06-T35-01, M06-T35-02, M06-T35-03, M06-T35-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T36 | Diagnostic only | A verified false resume trigger refuses unblock. |
| M06-T37 | M06-T37 | Retained as a typed, guarded operation. |
| M06-T38 | M06-T38-01, M06-T38-02, M06-T38-03, M06-T38-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T39 | M06-T39 | Retained as a typed, guarded operation. |
| M06-T40 | M06-T40-01, M06-T40-02, M06-T40-03, M06-T40-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T41 | M06-T41 | Retained as a typed, guarded operation. |
| M06-T42 | M06-T42 | Retained as a typed, guarded operation. |
| M06-T43 | M06-T43 | Retained as a typed, guarded operation. |
| M06-T44 | M06-T44-01, M06-T44-02, M06-T44-03, M06-T44-04, M06-T44-05, M06-T44-06 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T45 | M06-T45-01, M06-T45-02, M06-T45-03, M06-T45-04, M06-T45-05, M06-T45-06 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T46 | M06-T46-01, M06-T46-02, M06-T46-03, M06-T46-04, M06-T46-05, M06-T46-06, M06-T46-07, M06-T46-08 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T47 | Diagnostic only | A live unresolved decision rules out return of the case; use the authorized transfer path if scope permits. |
| M06-T48 | M06-T48-01, M06-T48-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T49 | M06-T49-01, M06-T49-02, M06-T49-03, M06-T49-04, M06-T49-05 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M06-T50 | Diagnostic only | A verified prior partial merge refuses cancellation. Retain existing physical outcomes and route escalation. |
| M06-T51 | Diagnostic only | Cancellation of a merged case is refused. Delivery reconciliation stays with M48. |
| M06-T52 | M06-T52 | Retained as a typed, guarded operation. |

## Proposed decisions and remaining joins

| Proposal | Issue | Disposition and rationale |
| --- | --- | --- |
| M06-01 | Provider acceptance versus case move | Retain #437 and FR-057-AC-29. Board E040 advances Assigned for exact authenticated nonterminal managed acceptance (queued, admitted or running) or declared bound worktree path. E163 acceptance, E164 scheduler admission, E169 physical execution and E040 case move remain distinct even when one observation qualifies another. Preserve original protected reservation and receipt across replay; no second submission. |
| M06-02 | Approval changes between assignment and start | Recheck approved design and exact grant/assignment authority before committing authorized E040, including adopted native generation. A previously spent exact grant proof may bind the assignment; a spent unrelated grant cannot. A lost, stale or ambiguous provider receipt holds. |
| M06-03 | Several repositories | D-025 requires all required provider merge receipts before Merged. Capture partial provider merges and authorized status separately. M48 PartlyDelivered covers downstream artifacts, release and other delivery parts rather than overruling M06's physical merge set. |
| M06-04 | Unexpected merge | The raw provider fact is retained immediately and may show a merge without authority. Affirmative no-authorization produces an authority/effect divergence. Unknown authority holds the protected decision and remains visible as unknown, rather than being treated as verified false. None of those observations can authorize the merge effect or closure. |
| M06-05 | Changed candidate and cancellation | D-026 sends a push during review to scoped Fixing even without a finding. Old-head results cannot authorize the new head without a declared correction assessment. D-027 provisionally retains T50 refusal and authorized escalation after a partial merge, subject to owner override. Preserve physical receipts and escalate unresolved repositories. |
| M06-06 | Timing and issuer boundaries | D-028 retains T2's 30-minute inactivity threshold. Declare block, decision and closure timers without default durations, with any per-block due time authored by the authorized owner. A missing parameter establishes no elapsed deadline. Verify timestamp and owning clock separately from progress and closure. Review/merge timing stays M45/M47; delivery and closure obligation stays M48. |

Confirm published logical codecs for exact E163 accepted receipt source/attempt and M06 consumer listing, E040 worktree vs request binding, E085 exact closure/block/decision clocks, and E201 all-repository receipt reconciliation. Review the split between unauthorized physical observation and authoritative merge policy with M47/M48.

## Verification status

The structural check covers 11 states and 104 typed operating alternatives. The ticket records the independent design assessment. Owner decisions on clock values and partial-merge cancellation remain open. The catalogue and provider owners need to accept the named payload and authority bindings.
