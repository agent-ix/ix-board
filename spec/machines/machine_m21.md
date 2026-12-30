---
id: machine_m21
title: "M21 m21 typed operating model"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/subject_m21
  - type: consumes
    target: ix://agent-ix/ix-board/E073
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
    target: ix://agent-ix/ix-board/E078
  - type: raises
    target: ix://agent-ix/ix-board/E373
  - type: consumes
    target: ix://agent-ix/ix-board/E074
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
  initial_state: Offered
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
      authority: ix://agent-ix/ix-board/FR-1584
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
      emitted_events: ["ix://agent-ix/ix-board/E078"]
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
      emitted_events: ["ix://agent-ix/ix-board/E373"]
    - id: m21_step_007
      operation: m21_step_007
      event: ix://agent-ix/ix-relay/E104
      actor: actor_01
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/ix-board/E373"]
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
    - id: m21_step_026
      operation: m21_step_026
      event: ix://agent-ix/ix-board/E073
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_027
      operation: m21_step_027
      event: ix://agent-ix/ix-board/E074
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m21_step_028
      operation: m21_step_028
      event: ix://agent-ix/ix-board/E076
      actor: actor_11
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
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
      on_unknown: wait-for-evidence
    - clause: m21_guard_005
      evidence:
        - fact: ix://agent-ix/ix-relay/E101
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
      on_unknown: wait-for-evidence
    - clause: m21_guard_009
      evidence:
        - fact: ix://agent-ix/ix-board/E372
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_010
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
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
      on_unknown: wait-for-evidence
    - clause: m21_guard_016
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_017
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_018
      evidence:
        - fact: ix://agent-ix/ix-board/E373
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_019
      evidence:
        - fact: ix://agent-ix/ix-relay/E107
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_020
      evidence:
        - fact: ix://agent-ix/ix-relay/E107
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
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
    - clause: m21_guard_026
      evidence:
        - fact: ix://agent-ix/ix-board/E073
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_027
      evidence:
        - fact: ix://agent-ix/ix-board/E074
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_028
      evidence:
        - fact: ix://agent-ix/ix-board/E076
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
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
      on_unknown: wait-for-evidence
    - clause: m21_guard_040
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_041
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_042
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_043
      evidence:
        - fact: ix://agent-ix/ix-relay/E105
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
    - clause: m21_guard_044
      evidence:
        - fact: ix://agent-ix/ix-board/E075
          authority: ix://agent-ix/ix-board/FR-1584
          freshness_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      on_unknown: wait-for-evidence
  clocks:
    - id: offer_deadline
      authority: ix://agent-ix/ix-board/FR-1584
      starts_on: ix://agent-ix/ix-board/E073
      expires_as: ix://agent-ix/ix-board/E373
      duration_rule: ix://agent-ix/ix-board/FR-1584-AC-2
      cancel_on: ["ix://agent-ix/ix-board/E075","ix://agent-ix/ix-board/E078"]
---
# [machine_m21] M21 typed operating model

This draft binds catalogue events through the merged SWM-1545 operating contract at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. The owning specification FR-1584 retains complete transition semantics, excluded branches, clocks, actor verification and outstanding effect permissions. Each guard field denotes verified evidence of the described source condition. This design still requires the owned evidence adapters and provider effect binding.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| evidence_001 | Boolean | 0..1 | |
| evidence_002 | Boolean | 0..1 | |
| evidence_003 | Boolean | 0..1 | |
| evidence_004 | Boolean | 0..1 | |
| evidence_005 | Boolean | 0..1 | |
| evidence_006 | Boolean | 0..1 | |
| evidence_007 | Boolean | 0..1 | |
| evidence_008 | Boolean | 0..1 | |
| evidence_009 | Boolean | 0..1 | |
| evidence_010 | Boolean | 0..1 | |
| evidence_011 | Boolean | 0..1 | |
| evidence_012 | Boolean | 0..1 | |
| evidence_013 | Boolean | 0..1 | |
| evidence_014 | Boolean | 0..1 | |
| evidence_015 | Boolean | 0..1 | |
| evidence_016 | Boolean | 0..1 | |
| evidence_017 | Boolean | 0..1 | |
| evidence_018 | Boolean | 0..1 | |
| evidence_019 | Boolean | 0..1 | |
| evidence_020 | Boolean | 0..1 | |
| evidence_021 | Boolean | 0..1 | |
| evidence_022 | Boolean | 0..1 | |
| evidence_023 | Boolean | 0..1 | |
| evidence_024 | Boolean | 0..1 | |
| evidence_025 | Boolean | 0..1 | |
| evidence_026 | Boolean | 0..1 | |
| evidence_027 | Boolean | 0..1 | |
| evidence_028 | Boolean | 0..1 | |
| evidence_029 | Boolean | 0..1 | |
| evidence_030 | Boolean | 0..1 | |
| evidence_031 | Boolean | 0..1 | |
| evidence_032 | Boolean | 0..1 | |
| evidence_033 | Boolean | 0..1 | |
| evidence_034 | Boolean | 0..1 | |
| evidence_035 | Boolean | 0..1 | |
| evidence_036 | Boolean | 0..1 | |
| evidence_037 | Boolean | 0..1 | |
| evidence_038 | Boolean | 0..1 | |
| evidence_039 | Boolean | 0..1 | |
| evidence_040 | Boolean | 0..1 | |
| evidence_041 | Boolean | 0..1 | |
| evidence_042 | Boolean | 0..1 | |
| evidence_043 | Boolean | 0..1 | |
| evidence_044 | Boolean | 0..1 | |

## Invariants

### m21_guard_001

```filament
self.evidence_001 = true
```

### m21_guard_002

```filament
self.evidence_002 = true
```

### m21_guard_003

```filament
self.evidence_003 = true
```

### m21_guard_004

```filament
self.evidence_004 = true
```

### m21_guard_005

```filament
self.evidence_005 = true
```

### m21_guard_006

```filament
self.evidence_006 = true
```

### m21_guard_007

```filament
self.evidence_007 = true
```

### m21_guard_008

```filament
self.evidence_008 = true
```

### m21_guard_009

```filament
self.evidence_009 = true
```

### m21_guard_010

```filament
self.evidence_010 = true
```

### m21_guard_011

```filament
self.evidence_011 = true
```

### m21_guard_012

```filament
self.evidence_012 = true
```

### m21_guard_013

```filament
self.evidence_013 = true
```

### m21_guard_014

```filament
self.evidence_014 = true
```

### m21_guard_015

```filament
self.evidence_015 = true
```

### m21_guard_016

```filament
self.evidence_016 = true
```

### m21_guard_017

```filament
self.evidence_017 = true
```

### m21_guard_018

```filament
self.evidence_018 = true
```

### m21_guard_019

```filament
self.evidence_019 = true
```

### m21_guard_020

```filament
self.evidence_020 = true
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

### m21_guard_026

```filament
self.evidence_026 = true
```

### m21_guard_027

```filament
self.evidence_027 = true
```

### m21_guard_028

```filament
self.evidence_028 = true
```

### m21_guard_029

```filament
self.evidence_029 = true
```

### m21_guard_030

```filament
self.evidence_030 = true
```

### m21_guard_031

```filament
self.evidence_031 = true
```

### m21_guard_032

```filament
self.evidence_032 = true
```

### m21_guard_033

```filament
self.evidence_033 = true
```

### m21_guard_034

```filament
self.evidence_034 = true
```

### m21_guard_035

```filament
self.evidence_035 = true
```

### m21_guard_036

```filament
self.evidence_036 = true
```

### m21_guard_037

```filament
self.evidence_037 = true
```

### m21_guard_038

```filament
self.evidence_038 = true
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
self.evidence_041 = true
```

### m21_guard_042

```filament
self.evidence_042 = true
```

### m21_guard_043

```filament
self.evidence_043 = true
```

### m21_guard_044

```filament
self.evidence_044 = true
```

## Operations

### m21_step_001

Source `M21-T02`. Actor Relay store. Trigger E094 `message.queued`. The applied evidence is **G3**. Source effects: Record message ID. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_001

### m21_step_002

Source `M21-T03`. Actor Relay. Trigger E095 `message.refused`. The applied evidence is **none**. Source effects: Cause recorded; M12 keeps the reservation or refuses the assignment; M14 gets an obligation. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_002

### m21_step_003

Source `M21-T04`. Actor Route adapter. Trigger E098 `message.delivered`. The applied evidence is **G3**. Source effects: Record delivery receipt. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_003

### m21_step_004

Source `M21-T05`. Actor Native recipient or verified observer. Trigger E101 `message.consumed`. The applied evidence is **G3, G4**. Source effects: Record consumption proof and session generation. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_004

### m21_step_005

Source `M21-T05`. Actor Native recipient or verified observer. Trigger E101 `message.consumed`. The applied evidence is **G3, G4**. Source effects: Record consumption proof and session generation. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_005

### m21_step_006

Source `M21-T06`. Actor Relay store. Trigger E104 `message.dead_lettered`. The applied evidence is **none**. Source effects: Cause from the dead-letter reason; M14 obligation ReconcileOwnership or reissue. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_006

### m21_step_007

Source `M21-T06`. Actor Relay store. Trigger E104 `message.dead_lettered`. The applied evidence is **none**. Source effects: Cause from the dead-letter reason; M14 obligation ReconcileOwnership or reissue. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_007

### m21_step_008

Source `M21-T07`. Actor Verified recipient. Trigger E105 `handoff.acted`. The applied evidence is **G4, G5**. Source effects: Record the Acted receipt. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_008

### m21_step_009

Source `M21-T08`. Actor Verified recipient. Trigger E372 `handoff.declined`. The applied evidence is **G4**. Source effects: Record reason; ticket returns to M12 for reallocation. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_009

### m21_step_010

Source `M21-T09`. Actor Board case controller. Trigger E075 `assignment.adopted`. The applied evidence is **G6**. Source effects: Commit role ownership; M06 to Assigned; M12 to Adopted. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_010

### m21_step_011

Source `M21-T12`. Actor Board. Trigger E078 `assignment.withdrawn`. The applied evidence is **none**. Source effects: Relay supersedes the undelivered order. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_011

### m21_step_012

Source `M21-T12`. Actor Board. Trigger E078 `assignment.withdrawn`. The applied evidence is **none**. Source effects: Relay supersedes the undelivered order. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_012

### m21_step_013

Source `M21-T12`. Actor Board. Trigger E078 `assignment.withdrawn`. The applied evidence is **none**. Source effects: Relay supersedes the undelivered order. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_013

### m21_step_014

Source `M21-T12`. Actor Board. Trigger E078 `assignment.withdrawn`. The applied evidence is **none**. Source effects: Relay supersedes the undelivered order. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_014

### m21_step_015

Source `M21-T13`. Actor Board clock. Trigger E373 `handoff.expired`. The applied evidence is **none**. Source effects: M14 obligation for the coordinator; no assumption about what the recipient did. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_015

### m21_step_016

Source `M21-T13`. Actor Board clock. Trigger E373 `handoff.expired`. The applied evidence is **none**. Source effects: M14 obligation for the coordinator; no assumption about what the recipient did. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_016

### m21_step_017

Source `M21-T13`. Actor Board clock. Trigger E373 `handoff.expired`. The applied evidence is **none**. Source effects: M14 obligation for the coordinator; no assumption about what the recipient did. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_017

### m21_step_018

Source `M21-T13`. Actor Board clock. Trigger E373 `handoff.expired`. The applied evidence is **none**. Source effects: M14 obligation for the coordinator; no assumption about what the recipient did. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_018

### m21_step_019

Source `M21-T14`. Actor Relay watcher. Trigger E107 `message.forwarded`. The applied evidence is **none**. Source effects: The recipient session changed; receipts for the old generation are kept but no longer count. The owning requirements specify the permitted effect and its proof obligations.

Pre: m21_guard_019

### m21_step_020

Source `M21-T14`. Actor Relay watcher. Trigger E107 `message.forwarded`. The applied evidence is **none**. Source effects: The recipient session changed; receipts for the old generation are kept but no longer count. The owning requirements specify the permitted effect and its proof obligations.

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

### m21_step_026

Source `M21-T01`. Actor Board assignment controller. Trigger E073 `assignment.committed`. Verified guard: Initial entry requires exact authorized sender, named recipient and current case. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_026

### m21_step_027

Source `M21-T01`. Actor Board assignment controller. Trigger E074 `assignment.appended`. Verified guard: Initial entry requires exact authorized sender, named recipient and current case. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_027

### m21_step_028

Source `M21-T01`. Actor Board assignment controller. Trigger E076 `assignment.transfer_requested`. Verified guard: Initial entry requires exact authorized sender, named recipient and current case. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_028

### m21_step_029

Source `M21-T11`. Actor Relay; Board. Trigger E106 `message.superseded`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_029

### m21_step_030

Source `M21-T11`. Actor Relay; Board. Trigger E077 `assignment.transferred`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_030

### m21_step_031

Source `M21-T11`. Actor Relay; Board. Trigger E106 `message.superseded`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_031

### m21_step_032

Source `M21-T11`. Actor Relay; Board. Trigger E077 `assignment.transferred`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_032

### m21_step_033

Source `M21-T11`. Actor Relay; Board. Trigger E106 `message.superseded`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_033

### m21_step_034

Source `M21-T11`. Actor Relay; Board. Trigger E077 `assignment.transferred`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_034

### m21_step_035

Source `M21-T11`. Actor Relay; Board. Trigger E106 `message.superseded`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_035

### m21_step_036

Source `M21-T11`. Actor Relay; Board. Trigger E077 `assignment.transferred`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_036

### m21_step_037

Source `M21-T11`. Actor Relay; Board. Trigger E106 `message.superseded`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_037

### m21_step_038

Source `M21-T11`. Actor Relay; Board. Trigger E077 `assignment.transferred`. Verified guard: Current assignment no longer matches exact handoff epoch. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_038

### m21_step_039

Source `M21-T16`. Actor any. Trigger E127 `wait.ended`. Verified guard: After adoption repeated evidence does not change case ownership. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_039

### m21_step_040

Source `M21-T16`. Actor any. Trigger E105 `handoff.acted`. Verified guard: After adoption repeated evidence does not change case ownership. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_040

### m21_step_041

Source `M21-T17`. Actor Verified recipient. Trigger E105 `handoff.acted`. Verified guard: Evidence names a generation different from the authenticated reader. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_041

### m21_step_042

Source `M21-T17`. Actor Verified recipient. Trigger E075 `assignment.adopted`. Verified guard: Evidence names a generation different from the authenticated reader. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_042

### m21_step_043

Source `M21-T17`. Actor Verified recipient. Trigger E105 `handoff.acted`. Verified guard: Evidence names a generation different from the authenticated reader. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_043

### m21_step_044

Source `M21-T17`. Actor Verified recipient. Trigger E075 `assignment.adopted`. Verified guard: Evidence names a generation different from the authenticated reader. This row binds the recorded transition evidence and does not itself permit an external effect.

Pre: m21_guard_044

## States

| State | Description |
|---|---|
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
| DeliveryPending | Expired | m21_step_006 | m21_guard_006 | |
| Delivered | Expired | m21_step_007 | m21_guard_007 | |
| Read | Accepted | m21_step_008 | m21_guard_008 | |
| Read | Declined | m21_step_009 | m21_guard_009 | |
| Accepted | Adopted | m21_step_010 | m21_guard_010 | |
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
| Offered | Offered | m21_step_026 | m21_guard_026 | |
| Offered | Offered | m21_step_027 | m21_guard_027 | |
| Offered | Offered | m21_step_028 | m21_guard_028 | |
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

## Unbound source rows

| Source row | Disposition |
|---|---|
| M21-T10 | No unambiguous primary catalogue trigger |
