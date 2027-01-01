---
id: machine_m21
title: "M21 m21 typed operating model"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/subject_m21
  - type: references
    target: ix://agent-ix/ix-board/Assignment
  - type: consumes
    target: ix://agent-ix/ix-board/E075
  - type: consumes
    target: ix://agent-ix/ix-board/E078
  - type: consumes
    target: ix://agent-ix/ix-relay/E094
  - type: consumes
    target: ix://agent-ix/ix-relay/E095
  - type: consumes
    target: ix://agent-ix/ix-relay/E098
  - type: consumes
    target: ix://agent-ix/ix-relay/E101
  - type: consumes
    target: ix://agent-ix/ix-relay/E104
  - type: consumes
    target: ix://agent-ix/ix-relay/E105
  - type: consumes
    target: ix://agent-ix/ix-relay/E107
  - type: consumes
    target: ix://agent-ix/ix-runtime/E121
  - type: consumes
    target: ix://agent-ix/ix-board/E372
  - type: consumes
    target: ix://agent-ix/ix-board/E373
  - type: raises
    target: ix://agent-ix/ix-board/E373
  - type: raises
    target: ix://agent-ix/dev-team/E093
  - type: consumes
    target: ix://agent-ix/ix-board/M12-AdoptionCompareRefused
  - type: consumes
    target: ix://agent-ix/ix-board/E076
  - type: consumes
    target: ix://agent-ix/ix-relay/E106
  - type: consumes
    target: ix://agent-ix/ix-board/E077
  - type: consumes
    target: ix://agent-ix/ix-runtime/E127
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1584
  subject: ix://agent-ix/ix-board/subject_m21
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Unopened
  terminal_states: ["Adopted","Declined","Withdrawn","Expired","Superseded"]
  actors:
    - id: actor_01
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_02
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_03
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_04
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_05
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_06
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_07
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_08
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_09
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_10
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_11
      authority: ix://agent-ix/ix-board/FR-1572
    - id: actor_12
      authority: ix://agent-ix/ix-board/FR-1584
    - id: actor_13
      authority: ix://agent-ix/ix-board/FR-1584
  transitions:
    - id: m21_step_001
      operation: m21_step_001
      event: ix://agent-ix/ix-relay/E094
      actor: actor_01
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_002
      operation: m21_step_002
      event: ix://agent-ix/ix-relay/E095
      actor: actor_02
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_003
      operation: m21_step_003
      event: ix://agent-ix/ix-relay/E098
      actor: actor_03
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_004
      operation: m21_step_004
      event: ix://agent-ix/ix-relay/E101
      actor: actor_04
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_005
      operation: m21_step_005
      event: ix://agent-ix/ix-relay/E101
      actor: actor_04
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_006
      operation: m21_step_006
      event: ix://agent-ix/ix-relay/E104
      actor: actor_01
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_007
      operation: m21_step_007
      event: ix://agent-ix/ix-relay/E104
      actor: actor_01
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_008
      operation: m21_step_008
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_009
      operation: m21_step_009
      event: ix://agent-ix/ix-board/E372
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_010
      operation: m21_step_010
      event: ix://agent-ix/ix-board/E075
      actor: actor_06
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_011
      operation: m21_step_011
      event: ix://agent-ix/ix-board/E078
      actor: actor_07
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_012
      operation: m21_step_012
      event: ix://agent-ix/ix-board/E078
      actor: actor_07
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_013
      operation: m21_step_013
      event: ix://agent-ix/ix-board/E078
      actor: actor_07
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_014
      operation: m21_step_014
      event: ix://agent-ix/ix-board/E078
      actor: actor_07
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_015
      operation: m21_step_015
      event: ix://agent-ix/ix-board/E373
      actor: actor_08
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_016
      operation: m21_step_016
      event: ix://agent-ix/ix-board/E373
      actor: actor_08
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_017
      operation: m21_step_017
      event: ix://agent-ix/ix-board/E373
      actor: actor_08
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_018
      operation: m21_step_018
      event: ix://agent-ix/ix-board/E373
      actor: actor_08
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_019
      operation: m21_step_019
      event: ix://agent-ix/ix-relay/E107
      actor: actor_09
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_020
      operation: m21_step_020
      event: ix://agent-ix/ix-relay/E107
      actor: actor_09
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_021
      operation: m21_step_021
      event: ix://agent-ix/ix-runtime/E121
      actor: actor_10
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_022
      operation: m21_step_022
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_023
      operation: m21_step_023
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_024
      operation: m21_step_024
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_025
      operation: m21_step_025
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_028
      operation: m21_step_028
      event: ix://agent-ix/ix-board/E076
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/dev-team/E093]
    - id: m21_step_029
      operation: m21_step_029
      event: ix://agent-ix/ix-relay/E106
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_030
      operation: m21_step_030
      event: ix://agent-ix/ix-board/E077
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_031
      operation: m21_step_031
      event: ix://agent-ix/ix-relay/E106
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_032
      operation: m21_step_032
      event: ix://agent-ix/ix-board/E077
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_033
      operation: m21_step_033
      event: ix://agent-ix/ix-relay/E106
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_034
      operation: m21_step_034
      event: ix://agent-ix/ix-board/E077
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_035
      operation: m21_step_035
      event: ix://agent-ix/ix-relay/E106
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_036
      operation: m21_step_036
      event: ix://agent-ix/ix-board/E077
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_037
      operation: m21_step_037
      event: ix://agent-ix/ix-relay/E106
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_038
      operation: m21_step_038
      event: ix://agent-ix/ix-board/E077
      actor: actor_12
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_039
      operation: m21_step_039
      event: ix://agent-ix/ix-runtime/E127
      actor: actor_13
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_040
      operation: m21_step_040
      event: ix://agent-ix/ix-relay/E105
      actor: actor_13
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_041
      operation: m21_step_041
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_042
      operation: m21_step_042
      event: ix://agent-ix/ix-board/E075
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_043
      operation: m21_step_043
      event: ix://agent-ix/ix-relay/E105
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_044
      operation: m21_step_044
      event: ix://agent-ix/ix-board/E075
      actor: actor_05
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_045
      operation: m21_step_045
      event: ix://agent-ix/ix-board/E373
      actor: actor_08
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_046
      operation: m21_step_046
      event: ix://agent-ix/ix-board/E078
      actor: actor_07
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_047
      operation: m21_step_047
      event: ix://agent-ix/ix-relay/E107
      actor: actor_09
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_048
      operation: m21_step_048
      event: ix://agent-ix/ix-board/E075
      actor: actor_06
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_049
      operation: m21_step_049
      event: ix://agent-ix/ix-board/E075
      actor: actor_06
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_050
      operation: m21_step_050
      event: ix://agent-ix/ix-board/E077
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_051
      operation: m21_step_051
      event: ix://agent-ix/ix-board/M12-AdoptionCompareRefused
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: m21_guard_001
      evidence:
        - fact: ix://agent-ix/ix-relay/E094
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_002
      evidence:
        - fact: ix://agent-ix/ix-relay/E095
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_003
      evidence:
        - fact: ix://agent-ix/ix-relay/E098
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_004
      evidence:
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_005
      evidence:
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_006
      evidence:
        - fact: ix://agent-ix/ix-relay/E104
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_007
      evidence:
        - fact: ix://agent-ix/ix-relay/E104
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_008
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_009
      evidence:
        - fact: ix://agent-ix/ix-board/E372
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_010
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-6
      on_unknown: wait-for-evidence
    - clause: m21_guard_011
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_012
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_013
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_014
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_015
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_016
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_017
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_018
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_019
      evidence:
        - fact: ix://agent-ix/ix-relay/E107
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-5
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_020
      evidence:
        - fact: ix://agent-ix/ix-relay/E107
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-5
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_021
      evidence:
        - fact: ix://agent-ix/ix-runtime/E121
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_022
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_023
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_024
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_025
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_028
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-7
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-5
      on_unknown: wait-for-evidence
    - clause: m21_guard_029
      evidence:
        - fact: ix://agent-ix/ix-relay/E106
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_030
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_031
      evidence:
        - fact: ix://agent-ix/ix-relay/E106
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_032
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_033
      evidence:
        - fact: ix://agent-ix/ix-relay/E106
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_034
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_035
      evidence:
        - fact: ix://agent-ix/ix-relay/E106
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_036
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_037
      evidence:
        - fact: ix://agent-ix/ix-relay/E106
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_038
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_039
      evidence:
        - fact: ix://agent-ix/ix-runtime/E127
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: m21_guard_040
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1572
      on_unknown: wait-for-evidence
    - clause: m21_guard_041
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_042
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-6
      on_unknown: wait-for-evidence
    - clause: m21_guard_043
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-relay/E101
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_044
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-6
      on_unknown: wait-for-evidence
    - clause: m21_guard_045
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_046
      evidence:
        - fact: ix://agent-ix/ix-board/E078
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_047
      evidence:
        - fact: ix://agent-ix/ix-relay/E107
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-5
        - fact: ix://agent-ix/ix-board/Assignment
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-9
      on_unknown: wait-for-evidence
    - clause: m21_guard_048
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-6
      on_unknown: wait-for-evidence
    - clause: m21_guard_049
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-6
      on_unknown: wait-for-evidence
    - clause: m21_guard_050
      evidence:
        - fact: ix://agent-ix/ix-board/E077
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-8
      on_unknown: wait-for-evidence
    - clause: m21_guard_051
      evidence:
        - fact: ix://agent-ix/ix-board/M12-AdoptionCompareRefused
          authority: ix://agent-ix/ix-board/FR-1572
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-5
      on_unknown: wait-for-evidence
  clocks:
    - id: offer_deadline_transfer
      authority: ix://agent-ix/ix-board/FR-1584
      starts_on: ix://agent-ix/ix-board/E076
      expires_as: ix://agent-ix/ix-board/E373
      duration_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      cancel_on: ["ix://agent-ix/ix-board/E075","ix://agent-ix/ix-board/E078","ix://agent-ix/ix-board/E372","ix://agent-ix/ix-board/E077","ix://agent-ix/ix-relay/E095","ix://agent-ix/ix-relay/E106"]
---
# [machine_m21] M21 typed operating model

This draft binds catalogue events through the merged SWM-1545 operating contract at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. The owning specification FR-1584 retains complete transition semantics, excluded branches, clocks, actor verification and outstanding effect permissions. Each guard field denotes verified evidence of the described source condition. This design still requires the owned evidence adapters and provider effect binding.

P20 is one clock keyed by the durable handoff ID and offer revision. When configured, the successful T01 offer commit starts it and retains the original authorized E076 occurrence. One qualified E077 settlement for this offer cancels it. The expiry guard verifies original M12 settlement evidence before expiry, including when event delivery is out of order. Replay or generation rebind cannot extend the deadline.

The Board clock is the E373 producer. Under the exact due-time G12 fence, it commits one E373 and one custody-neutral M14 reconciliation intent with the Expired projection. The T13 receipt bindings read this same original and disposition. Historical E073/E074 defining-event references remain decodable and supply no live clock authority.

Coordinator-issued direct orders bind at issue and follow M12 dispatch and seat-authenticated Runtime E333 `assignment.taken_up` v1, including ticket-order projections E073 or E074. They create no M21 offer, P20 or acceptance choice. M14 owns the reconciliation obligation only once the declared acknowledgement clock is overdue and an authoritative read proves absence of E333 on the exact current binding. A later real transfer enters M21 through its own authorized E076.

The scope evidence attributes come from one authenticated revision-fenced snapshot. `recipient_generation_verdict` classifies the live recipient only for a genuine pre-issuance offer's read, acted or rebind proof. Unrelated and unknown inputs supply neither `matching` nor `stale`. Once issued, the original offer generation is historical issuance provenance. It supplies no live adoption guard. M12 independently verifies current E333, M27 seat and any route-required E101 before E075.

`issuance_cut_verdict` is derived from the authoritative M12 Assignment and original issuance operation for the exact handoff, offer revision, original E076 and transferred member. `verified_absent_fenced` requires verified absence on the same cut as the move and an owning atomic compare or equivalent fence protecting that result through commit. `present` includes a committed own E077 still queued for projection. `unknown` includes unavailable, conflicting or non-matching evidence. Both hold expiry and rebind. Local missing projection cannot yield `verified_absent_fenced`.

`transfer_origin_verified` joins the original issuer-qualified E076 and exact Coordinator authorization to the M12 record for this handoff, case, current owning lane and distinct recipient lane. `offer_definition_binding_verified` compares the named assignment's issuer, identity and immutable revision for both definitions against the declaring sources and the case's task kind. `role_task_binding_matches_offer` compares the same immutable references at readback, including the recipient's granted role and the current case's task kind.

`successor_verdict` is a disjoint readback of the exact M12 record. `own_issuance` requires the original E077 from this offer's E076/E105 and the one immutable issued successor. It settles P20 and keeps Accepted. `competing_supersession` needs independent proof that another committed successor displaced this exact offer. Unknown or unrelated evidence permits neither. A received E106 cannot establish either merely by referring to a later assignment.

`adoption_receipt_verdict` is derived from the exact authenticated E075 and its immutable M12 record. The record joins this offer's E076/E105, exact assigned successor issued by E077, original Runtime E333 and any separately required route E101. Runtime v1 authority is `ix://agent-ix/ix-runtime/E333` at `cf4a3ec1b6244c8d1566f34bebe943d60d36c7f5`, bound by catalogue revision `2eecbff6db976150f3b9d2fe41516497de99a4c3`. M21 reads that proof through M12. The committed result, including prior grant settlement, remains readable when live evidence is stale or unavailable. Conflicting content is rejected.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| evidence_001 | Boolean | 0..1 | |
| evidence_003 | Boolean | 0..1 | |
| evidence_021 | Boolean | 0..1 | |
| evidence_022 | Boolean | 0..1 | |
| evidence_023 | Boolean | 0..1 | |
| evidence_024 | Boolean | 0..1 | |
| evidence_025 | Boolean | 0..1 | |
| evidence_039 | Boolean | 0..1 | |
| evidence_040 | Boolean | 0..1 | |
| recipient_generation_verdict | String | 0..1 | |
| refusal_matches_request | Boolean | 0..1 | |
| read_matches_order | Boolean | 0..1 | |
| dead_letter_matches_order | Boolean | 0..1 | |
| acceptance_matches_read | Boolean | 0..1 | |
| decline_matches_offer | Boolean | 0..1 | |
| adoption_receipt_verdict | String | 0..1 | |
| transfer_origin_verified | Boolean | 0..1 | |
| offer_definition_binding_verified | Boolean | 0..1 | |
| role_task_binding_matches_offer | Boolean | 0..1 | |
| withdrawal_matches_offer | Boolean | 0..1 | |
| issuance_cut_verdict | String | 0..1 | |
| expiry_matches_open_offer | Boolean | 0..1 | |
| forward_matches_bound_generation | Boolean | 0..1 | |
| successor_verdict | String | 0..1 | |
| adoption_compare_refused | Boolean | 0..1 | |

## Invariants

### m21_guard_001

```filament
self.evidence_001 = true
```

### m21_guard_002

```filament
self.refusal_matches_request = true
```

### m21_guard_003

```filament
self.evidence_003 = true
```

### m21_guard_004

```filament
self.recipient_generation_verdict = "matching" and self.read_matches_order = true and self.role_task_binding_matches_offer = true
```

### m21_guard_005

```filament
self.recipient_generation_verdict = "matching" and self.read_matches_order = true and self.role_task_binding_matches_offer = true
```

### m21_guard_006

```filament
self.dead_letter_matches_order = true
```

### m21_guard_007

```filament
self.dead_letter_matches_order = true
```

### m21_guard_008

```filament
self.recipient_generation_verdict = "matching" and self.acceptance_matches_read = true and self.role_task_binding_matches_offer = true
```

### m21_guard_009

```filament
self.recipient_generation_verdict = "matching" and self.decline_matches_offer = true
```

### m21_guard_010

```filament
self.adoption_receipt_verdict = "exact_commit"
```

### m21_guard_011

```filament
self.withdrawal_matches_offer = true
```

### m21_guard_012

```filament
self.withdrawal_matches_offer = true
```

### m21_guard_013

```filament
self.withdrawal_matches_offer = true
```

### m21_guard_014

```filament
self.withdrawal_matches_offer = true
```

### m21_guard_015

```filament
self.expiry_matches_open_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_016

```filament
self.expiry_matches_open_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_017

```filament
self.expiry_matches_open_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_018

```filament
self.expiry_matches_open_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_019

```filament
self.forward_matches_bound_generation = true and self.role_task_binding_matches_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_020

```filament
self.forward_matches_bound_generation = true and self.role_task_binding_matches_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_021

```filament
self.evidence_021 = true
```

### m21_guard_022

```filament
self.evidence_022 = true
```

### m21_guard_023

```filament
self.evidence_023 = true
```

### m21_guard_024

```filament
self.evidence_024 = true
```

### m21_guard_025

```filament
self.evidence_025 = true
```

### m21_guard_028

```filament
self.transfer_origin_verified = true and self.offer_definition_binding_verified = true
```

### m21_guard_029

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_030

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_031

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_032

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_033

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_034

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_035

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_036

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_037

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_038

```filament
self.successor_verdict = "competing_supersession"
```

### m21_guard_039

```filament
self.evidence_039 = true
```

### m21_guard_040

```filament
self.evidence_040 = true
```

### m21_guard_041

```filament
self.recipient_generation_verdict = "stale"
```

### m21_guard_042

```filament
self.adoption_receipt_verdict = "conflict"
```

### m21_guard_043

```filament
self.recipient_generation_verdict = "stale"
```

### m21_guard_044

```filament
self.adoption_receipt_verdict = "conflict"
```

### m21_guard_045

```filament
self.expiry_matches_open_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_046

```filament
self.withdrawal_matches_offer = true
```

### m21_guard_047

```filament
self.forward_matches_bound_generation = true and self.role_task_binding_matches_offer = true and self.issuance_cut_verdict = "verified_absent_fenced"
```

### m21_guard_048

```filament
self.adoption_receipt_verdict = "exact_commit"
```

### m21_guard_049

```filament
self.adoption_receipt_verdict = "conflict"
```

### m21_guard_050

```filament
self.successor_verdict = "own_issuance"
```

### m21_guard_051

```filament
self.adoption_compare_refused = true
```

## Operations

### m21_step_001

Source `M21-T02`. Actor Relay store. Trigger E094 `message.queued`. The applied evidence is **G3**. Source effects: Record message ID. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_001

### m21_step_002

Source `M21-T03`. Apply authenticated E095 only to the original send request recorded for this open offer revision. Record the refusal and cancel this offer's clock. M12 retains assignment custody and owns its reconciliation. This projection emits no E078.

Pre: m21_guard_002

### m21_step_003

Source `M21-T04`. Actor Route adapter. Trigger E098 `message.delivered`. The applied evidence is **G3**. Source effects: Record delivery receipt. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_003

### m21_step_004

Source `M21-T05`. Verify exact E101 for the original order, intended recipient and current registration generation in one authenticated snapshot. Record its original occurrence ID.

Pre: m21_guard_004

### m21_step_005

Source `M21-T05`. Verify exact E101 for the original order, intended recipient and current registration generation in one authenticated snapshot. Record its original occurrence ID.

Pre: m21_guard_005

### m21_step_006

Source `M21-T06`. Join E104 to the original message and offer. Record transport failure for M12/M14 reconciliation while retaining the offer, P20 and custody. This projection emits no E373.

Pre: m21_guard_006

### m21_step_007

Source `M21-T06`. Join E104 to the original message and offer. Record transport failure for M12/M14 reconciliation while retaining the offer, P20 and custody. This projection emits no E373.

Pre: m21_guard_007

### m21_step_008

Source `M21-T07`. Record E105 only for the current verified recipient when it matches the handoff, delivery and exact E101 proof from the same snapshot. Verify that the offered role and task-kind definitions still match the recipient's grant and current case.

Pre: m21_guard_008

### m21_step_009

Source `M21-T08`. Record the intended recipient's authenticated E372 for this offer, cancel its P20 and return the residual case to M12.

Pre: m21_guard_009

### m21_step_010

Source `M21-T09`. Match E075 to the authenticated immutable M12 adoption of the exact issued successor. Read the original offer E076/E105 and E077, the exact authenticated Runtime E333, independent consumption where required by the issued route, and the committed recipient, case, role/task and grant readbacks. Project the recorded result.

Pre: m21_guard_010

### m21_step_011

Source `M21-T12`. Accept only verified M12 E078 for the current offer, assignment identity, epoch and affected case revision. Cancel its P20 and invalidate any current read or acted evidence for adoption. M12 retains custody authority.

Pre: m21_guard_011

### m21_step_012

Source `M21-T12`. Accept only verified M12 E078 for the current offer, assignment identity, epoch and affected case revision. Cancel its P20 and invalidate any current read or acted evidence for adoption. M12 retains custody authority.

Pre: m21_guard_012

### m21_step_013

Source `M21-T12`. Accept only verified M12 E078 for the current offer, assignment identity, epoch and affected case revision. Cancel its P20 and invalidate any current read or acted evidence for adoption. M12 retains custody authority.

Pre: m21_guard_013

### m21_step_014

Source `M21-T12`. Accept only verified M12 E078 for the current offer, assignment identity, epoch and affected case revision. Cancel its P20 and invalidate any current read or acted evidence for adoption. M12 retains custody authority.

Pre: m21_guard_014

### m21_step_015

Source `M21-T13`. Read the exact original E373 and the owning M12 operation for this offer and cut. Project expiry only from its committed due-time, P20 instance and same-cut issuance-absence compare or fence. Present issuance and unknown proof leave the offer unchanged even while E077 is queued.

Pre: m21_guard_015

### m21_step_016

Source `M21-T13`. Read the exact original E373 and the owning M12 operation for this offer and cut. Project expiry only from its committed due-time, P20 instance and same-cut issuance-absence compare or fence. Present issuance and unknown proof leave the offer unchanged even while E077 is queued.

Pre: m21_guard_016

### m21_step_017

Source `M21-T13`. Read the exact original E373 and the owning M12 operation for this offer and cut. Project expiry only from its committed due-time, P20 instance and same-cut issuance-absence compare or fence. Present issuance and unknown proof leave the offer unchanged even while E077 is queued.

Pre: m21_guard_017

### m21_step_018

Source `M21-T13`. Read the exact original E373 and the owning M12 operation for this offer and cut. Project expiry only from its committed due-time, P20 instance and same-cut issuance-absence compare or fence. Present issuance and unknown proof leave the offer unchanged even while E077 is queued.

Pre: m21_guard_018

### m21_step_019

Source `M21-T14`. Match authenticated E107 to the exact original order, intended recipient, prior and successor generations, epoch and declared definitions. On the same cut, verify the owning M12 operation proves absence and the atomic rebind compare or fence preserves that result. Present and unknown issuance hold. Retain the original P20 and invalidate only the previous pre-issuance admission proof.

Pre: m21_guard_019

### m21_step_020

Source `M21-T14`. Match authenticated E107 to the exact original order, intended recipient, prior and successor generations, epoch and declared definitions. On the same cut, verify the owning M12 operation proves absence and the atomic rebind compare or fence preserves that result. Present and unknown issuance hold. Retain the original P20 and invalidate only the previous pre-issuance admission proof.

Pre: m21_guard_020

### m21_step_021

Source `M21-T15`. Actor Current role through Runtime. Trigger E121 `wait.requested`. The applied evidence is **none**. Source effects: Refused: a wait needs an adopted case. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_021

### m21_step_022

Source `M21-T18`. Actor Verified recipient. Trigger E105 `handoff.acted`. The applied evidence is **none**. Source effects: Refused with the terminal cause; recipient is told. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_022

### m21_step_023

Source `M21-T18`. Actor Verified recipient. Trigger E105 `handoff.acted`. The applied evidence is **none**. Source effects: Refused with the terminal cause; recipient is told. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_023

### m21_step_024

Source `M21-T18`. Actor Verified recipient. Trigger E105 `handoff.acted`. The applied evidence is **none**. Source effects: Refused with the terminal cause; recipient is told. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_024

### m21_step_025

Source `M21-T18`. Actor Verified recipient. Trigger E105 `handoff.acted`. The applied evidence is **none**. Source effects: Refused with the terminal cause; recipient is told. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_025

### m21_step_028

Source `M21-T01`. The Board assignment controller admits the original Coordinator-authorized E076 `assignment.transfer_requested` recorded by M12 for this exact real handoff. Match the case, assignment, current owning lane, distinct intended recipient lane, immutable role and task-kind definitions and grant provenance. Commit the offer and E093 v1 send intent together. The operation and M17 idempotency key bind the authorized sender, reserved send request and immutable offer revision. The successful offer commit alone may start configured P20.

Pre: m21_guard_028

### m21_step_029

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_029

### m21_step_030

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_030

### m21_step_031

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_031

### m21_step_032

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_032

### m21_step_033

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_033

### m21_step_034

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_034

### m21_step_035

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_035

### m21_step_036

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_036

### m21_step_037

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_037

### m21_step_038

Source `M21-T11b`. Verify an independently committed competing successor for the exact original order or predecessor epoch that displaces this offer. Preserve other custody and cancel this offer's P20.

Pre: m21_guard_038

### m21_step_039

Source `M21-T16`. Verify the authenticated original E127 for the exact adopted case, issued binding and recipient. Return the retained E075 disposition without an external effect.

Pre: m21_guard_039

### m21_step_040

Source `M21-T16`. Verify the exact original E105 retained in the issued basis of the recorded E075. Return the retained disposition without an external effect.

Pre: m21_guard_040

### m21_step_041

Source `M21-T17`. On a genuine pre-issuance offer, record divergence for a verified stale generation using the same snapshot as the matching guard. Unrelated and unknown evidence supplies neither branch. Never change custody or issue an adoption.

Pre: m21_guard_041

### m21_step_042

Source `M21-T17`. Reject a conflicting E075 for this exact offer and record the divergence. Compare its original issuer-qualified identity and immutable content against M12's recorded commitment. An exact replay reads the recorded result and does not use the live generation verdict.

Pre: m21_guard_042

### m21_step_043

Source `M21-T17`. On a genuine pre-issuance offer, record divergence for a verified stale generation using the same snapshot as the matching guard. Unrelated and unknown evidence supplies neither branch. Never change custody or issue an adoption.

Pre: m21_guard_043

### m21_step_044

Source `M21-T17`. Reject a conflicting E075 for this exact offer and record the divergence. Compare its original issuer-qualified identity and immutable content against M12's recorded commitment. An exact replay reads the recorded result and does not use the live generation verdict.

Pre: m21_guard_044

### m21_step_045

Source `M21-T13`. Read the exact original E373 and the owning M12 operation for this offer and cut. Project expiry only from its committed due-time, P20 instance and same-cut issuance-absence compare or fence. Present issuance and unknown proof leave the offer unchanged even while E077 is queued.

Pre: m21_guard_045

### m21_step_046

Source `M21-T12`. Accept only verified M12 E078 for the current offer, assignment identity, epoch and affected case revision. Cancel its P20 and invalidate any current read or acted evidence for adoption. M12 retains custody authority.

Pre: m21_guard_046

### m21_step_047

Source `M21-T14`. Match authenticated E107 to the exact original order, intended recipient, prior and successor generations, epoch and declared definitions. On the same cut, verify the owning M12 operation proves absence and the atomic rebind compare or fence preserves that result. Present and unknown issuance hold. Retain the original P20 and invalidate only the previous pre-issuance admission proof.

Pre: m21_guard_047

### m21_step_048

Source `M21-T16`. Return the existing committed E075 disposition for a verified exact replay. Current role, task kind, recipient, case and grant inputs may be stale or unavailable. Perform no ownership write and spend neither grant.

Pre: m21_guard_048

### m21_step_049

Source `M21-T17`. Reject E075 with the same original identity and conflicting immutable content. Retain the recorded adoption and grant effects. An unrelated identity supplies no replay.

Pre: m21_guard_049

### m21_step_050

Source `M21-T11a`. Verify M12's exact E077 readback from the original E076/E105 and the one immutable issued successor. Settle this offer's P20 and keep Accepted pending the original E075. An exact replay retains the same successor binding.

Pre: m21_guard_050

### m21_step_051

Source `M21-T10`. Read the exact original M12-AdoptionCompareRefused for this offer and issued successor. The original carries the qualified attempted and observed case revisions. Record the refusal with Accepted unchanged. Separately proved competition follows T11b.

Pre: m21_guard_051

## States

| State | Description |
|---|---|
| Unopened | Initial projection before a durable offer. An authorized E076 for the exact real handoff is the only opening event. |
| Offered | Declared draft projection state. |
| Adopted | Declared terminal outcome. |
| Declined | Declared terminal outcome. |
| Withdrawn | Declared terminal outcome. |
| Expired | Declared terminal outcome. |
| Superseded | Declared terminal outcome. |
| DeliveryPending | Declared draft projection state. |
| Delivered | Declared draft projection state. |
| Read | Declared draft projection state. |
| Accepted | Declared draft projection state. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Offered | DeliveryPending | m21_step_001 | m21_guard_001 | |
| Offered | Withdrawn | m21_step_002 | m21_guard_002 | |
| DeliveryPending | Delivered | m21_step_003 | m21_guard_003 | |
| DeliveryPending | Read | m21_step_004 | m21_guard_004 | |
| Delivered | Read | m21_step_005 | m21_guard_005 | |
| DeliveryPending | DeliveryPending | m21_step_006 | m21_guard_006 | |
| Delivered | Delivered | m21_step_007 | m21_guard_007 | |
| Read | Accepted | m21_step_008 | m21_guard_008 | |
| Read | Declined | m21_step_009 | m21_guard_009 | |
| Accepted | Adopted | m21_step_010 | m21_guard_010 | |
| Accepted | Accepted | m21_step_050 | m21_guard_050 | |
| Accepted | Accepted | m21_step_051 | m21_guard_051 | |
| Offered | Withdrawn | m21_step_011 | m21_guard_011 | |
| DeliveryPending | Withdrawn | m21_step_012 | m21_guard_012 | |
| Delivered | Withdrawn | m21_step_013 | m21_guard_013 | |
| Read | Withdrawn | m21_step_014 | m21_guard_014 | |
| DeliveryPending | Expired | m21_step_015 | m21_guard_015 | |
| Delivered | Expired | m21_step_016 | m21_guard_016 | |
| Read | Expired | m21_step_017 | m21_guard_017 | |
| Accepted | Expired | m21_step_018 | m21_guard_018 | |
| Delivered | DeliveryPending | m21_step_019 | m21_guard_019 | |
| Read | DeliveryPending | m21_step_020 | m21_guard_020 | |
| Read | Read | m21_step_021 | m21_guard_021 | |
| Declined | Declined | m21_step_022 | m21_guard_022 | |
| Withdrawn | Withdrawn | m21_step_023 | m21_guard_023 | |
| Expired | Expired | m21_step_024 | m21_guard_024 | |
| Superseded | Superseded | m21_step_025 | m21_guard_025 | |
| Unopened | Offered | m21_step_028 | m21_guard_028 | |
| Offered | Superseded | m21_step_029 | m21_guard_029 | |
| Offered | Superseded | m21_step_030 | m21_guard_030 | |
| DeliveryPending | Superseded | m21_step_031 | m21_guard_031 | |
| DeliveryPending | Superseded | m21_step_032 | m21_guard_032 | |
| Delivered | Superseded | m21_step_033 | m21_guard_033 | |
| Delivered | Superseded | m21_step_034 | m21_guard_034 | |
| Read | Superseded | m21_step_035 | m21_guard_035 | |
| Read | Superseded | m21_step_036 | m21_guard_036 | |
| Accepted | Superseded | m21_step_037 | m21_guard_037 | |
| Accepted | Superseded | m21_step_038 | m21_guard_038 | |
| Adopted | Adopted | m21_step_039 | m21_guard_039 | |
| Adopted | Adopted | m21_step_040 | m21_guard_040 | |
| Read | Read | m21_step_041 | m21_guard_041 | |
| Read | Read | m21_step_042 | m21_guard_042 | |
| Accepted | Accepted | m21_step_043 | m21_guard_043 | |
| Accepted | Accepted | m21_step_044 | m21_guard_044 | |
| Offered | Expired | m21_step_045 | m21_guard_045 | |
| Accepted | Withdrawn | m21_step_046 | m21_guard_046 | |
| Accepted | DeliveryPending | m21_step_047 | m21_guard_047 | |
| Adopted | Adopted | m21_step_048 | m21_guard_048 | |
| Adopted | Adopted | m21_step_049 | m21_guard_049 | |
