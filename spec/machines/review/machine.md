---
id: M45
title: "Review"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/M45-PostingReadback
  - type: consumes
    target: ix://agent-ix/ix-board/M45-DesignChangeReadback
  - type: consumes
    target: ix://agent-ix/ix-board/E041
  - type: consumes
    target: ix://agent-ix/ix-board/E043
  - type: consumes
    target: ix://agent-ix/ix-runtime/E154
  - type: consumes
    target: ix://agent-ix/ix-runtime/E155
  - type: consumes
    target: ix://agent-ix/ix-runtime/E156
  - type: consumes
    target: ix://agent-ix/ix-runtime/E157
  - type: consumes
    target: ix://agent-ix/ix-board/E187
  - type: consumes
    target: ix://agent-ix/dev-team/E189
  - type: consumes
    target: ix://agent-ix/ix-runtime/E190
  - type: consumes
    target: ix://agent-ix/ix-board/E191
  - type: consumes
    target: ix://agent-ix/ix-board/E192
  - type: consumes
    target: ix://agent-ix/ix-board/E195
  - type: consumes
    target: ix://agent-ix/ix-board/E196
  - type: consumes
    target: ix://agent-ix/ix-board/E420
  - type: raises
    target: ix://agent-ix/ix-board/E191
  - type: raises
    target: ix://agent-ix/ix-board/E196
  - type: raises
    target: ix://agent-ix/ix-board/E420
operating_contract:
  owner: ix://agent-ix/ix-board/M45
  subject: ix://agent-ix/ix-board/M45
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Requested
  terminal_states: [Resolved, Superseded, Withdrawn]
  actors:
    - id: review_admission
      authority: ix://agent-ix/ix-board/M45
    - id: review_dispatch
      authority: ix://agent-ix/ix-runtime/M28
    - id: native_observer
      authority: ix://agent-ix/ix-runtime/M28
    - id: linear_adapter
      authority: ix://agent-ix/ix-board/M31
    - id: review_authority
      authority: ix://agent-ix/ix-board/M45
    - id: finding_authority
      authority: ix://agent-ix/ix-board/M46
    - id: github_observer
      authority: ix://agent-ix/ix-board/M43
    - id: design_owner
      authority: ix://agent-ix/quoin/M02
    - id: review_withdrawal
      authority: ix://agent-ix/ix-board/M45
  transitions:
    - id: M45-T001
      operation: m45_t001
      event: ix://agent-ix/ix-runtime/E190
      actor: review_dispatch
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T002
      operation: m45_t002
      event: ix://agent-ix/ix-runtime/E190
      actor: review_dispatch
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T003
      operation: m45_t003
      event: ix://agent-ix/ix-runtime/E155
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T004
      operation: m45_t004
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T005
      operation: m45_t005
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T006
      operation: m45_t006
      event: ix://agent-ix/ix-board/E191
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T007
      operation: m45_t007
      event: ix://agent-ix/ix-board/E191
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T008
      operation: m45_t008
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T009
      operation: m45_t009
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T010
      operation: m45_t010
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T011
      operation: m45_t011
      event: ix://agent-ix/ix-runtime/E190
      actor: review_dispatch
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T012
      operation: m45_t012
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T013
      operation: m45_t013
      event: ix://agent-ix/ix-board/E195
      actor: finding_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T014
      operation: m45_t014
      event: ix://agent-ix/ix-board/E195
      actor: finding_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T037
      operation: m45_t037
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E191]
    - id: M45-T039
      operation: m45_t039
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T040
      operation: m45_t040
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T041
      operation: m45_t041
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T042
      operation: m45_t042
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T043
      operation: m45_t043
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T044
      operation: m45_t044
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T045
      operation: m45_t045
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T046
      operation: m45_t046
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T047
      operation: m45_t047
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T048
      operation: m45_t048
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T049
      operation: m45_t049
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T050
      operation: m45_t050
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T051
      operation: m45_t051
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T052
      operation: m45_t052
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T053
      operation: m45_t053
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T054
      operation: m45_t054
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T055
      operation: m45_t055
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T056
      operation: m45_t056
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T057
      operation: m45_t057
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T058
      operation: m45_t058
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T059
      operation: m45_t059
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T060
      operation: m45_t060
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T061
      operation: m45_t061
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T062
      operation: m45_t062
      event: ix://agent-ix/ix-board/M45-DesignChangeReadback
      actor: design_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E196]
    - id: M45-T063
      operation: m45_t063
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T064
      operation: m45_t064
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T065
      operation: m45_t065
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T066
      operation: m45_t066
      event: ix://agent-ix/ix-runtime/E157
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T067
      operation: m45_t067
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T068
      operation: m45_t068
      event: ix://agent-ix/ix-runtime/E157
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T069
      operation: m45_t069
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T070
      operation: m45_t070
      event: ix://agent-ix/ix-runtime/E157
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T071
      operation: m45_t071
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T072
      operation: m45_t072
      event: ix://agent-ix/ix-runtime/E157
      actor: native_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T073
      operation: m45_t073
      event: ix://agent-ix/ix-runtime/E190
      actor: review_dispatch
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T074
      operation: m45_t074
      event: ix://agent-ix/ix-board/E420
      actor: review_withdrawal
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T090
      operation: m45_t090
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E191]
    - id: M45-T075
      operation: m45_t075
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M45-T076
      operation: m45_t076
      event: ix://agent-ix/ix-board/M45-PostingReadback
      actor: linear_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: GateT001
      evidence:
        - fact: ix://agent-ix/ix-runtime/E154
          authority: ix://agent-ix/ix-runtime/M28
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M12-AssignmentOwnershipEpoch
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT002
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT003
      evidence:
        - fact: ix://agent-ix/ix-runtime/E155
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT004
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT005
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT006
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT007
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT008
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT009
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT010
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT011
      evidence:
        - fact: ix://agent-ix/ix-runtime/E154
          authority: ix://agent-ix/ix-runtime/M28
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M12-AssignmentOwnershipEpoch
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT012
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT013
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT014
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT037
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT039
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
      on_unknown: wait-for-evidence
    - clause: GateT040
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT041
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT042
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT043
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT044
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT045
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT046
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT047
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT048
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT049
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT050
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT051
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT052
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT053
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT054
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT055
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT056
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT057
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT058
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT059
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT060
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT061
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT062
      evidence:
        - fact: ix://agent-ix/ix-board/M45-DesignChangeReadback
          authority: ix://agent-ix/quoin/M02
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT063
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT064
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT065
      evidence:
        - fact: ix://agent-ix/ix-runtime/E156
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT066
      evidence:
        - fact: ix://agent-ix/ix-runtime/E157
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT067
      evidence:
        - fact: ix://agent-ix/ix-runtime/E156
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT068
      evidence:
        - fact: ix://agent-ix/ix-runtime/E157
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT069
      evidence:
        - fact: ix://agent-ix/ix-runtime/E156
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT070
      evidence:
        - fact: ix://agent-ix/ix-runtime/E157
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT071
      evidence:
        - fact: ix://agent-ix/ix-runtime/E156
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT072
      evidence:
        - fact: ix://agent-ix/ix-runtime/E157
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT073
      evidence:
        - fact: ix://agent-ix/ix-runtime/E154
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: wait-for-evidence
    - clause: GateT074
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT090
      evidence:
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT075
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT076
      evidence:
        - fact: ix://agent-ix/ix-board/M45-PostingReadback
          authority: ix://agent-ix/ix-board/M31
        - fact: ix://agent-ix/ix-board/M45-ReviewEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
  clocks:
    - id: review_due
      authority: ix://agent-ix/ix-board/M14-OperationalIntervention
      starts_on: ix://agent-ix/ix-board/M45-ReviewDueOpened
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M45-ReviewDuePolicy
      cancel_on: [ix://agent-ix/ix-board/M45-ReviewDueClosed]
---
# [M45] Review

Design ticket SWM-1608. This state machine applies FR-020 to one immutable subject. Its transitions are normalized from the corresponding source table in machines/5.6-review-merge-closure.md.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| fact_t001 | Boolean | 0..1 | |
| fact_t002 | Boolean | 0..1 | |
| fact_t003 | Boolean | 0..1 | |
| fact_t004 | Boolean | 0..1 | |
| fact_t005 | Boolean | 0..1 | |
| fact_t006 | Boolean | 0..1 | |
| fact_t007 | Boolean | 0..1 | |
| fact_t008 | Boolean | 0..1 | |
| fact_t009 | Boolean | 0..1 | |
| fact_t010 | Boolean | 0..1 | |
| fact_t011 | Boolean | 0..1 | |
| fact_t012 | Boolean | 0..1 | |
| fact_t013 | Boolean | 0..1 | |
| fact_t014 | Boolean | 0..1 | |
| fact_t037 | Boolean | 0..1 | |
| fact_t039 | Boolean | 0..1 | |
| fact_t040 | Boolean | 0..1 | |
| fact_t041 | Boolean | 0..1 | |
| fact_t042 | Boolean | 0..1 | |
| fact_t043 | Boolean | 0..1 | |
| fact_t044 | Boolean | 0..1 | |
| fact_t045 | Boolean | 0..1 | |
| fact_t046 | Boolean | 0..1 | |
| fact_t047 | Boolean | 0..1 | |
| fact_t048 | Boolean | 0..1 | |
| fact_t049 | Boolean | 0..1 | |
| fact_t050 | Boolean | 0..1 | |
| fact_t051 | Boolean | 0..1 | |
| fact_t052 | Boolean | 0..1 | |
| fact_t053 | Boolean | 0..1 | |
| fact_t054 | Boolean | 0..1 | |
| fact_t055 | Boolean | 0..1 | |
| fact_t056 | Boolean | 0..1 | |
| fact_t057 | Boolean | 0..1 | |
| fact_t058 | Boolean | 0..1 | |
| fact_t059 | Boolean | 0..1 | |
| fact_t060 | Boolean | 0..1 | |
| fact_t061 | Boolean | 0..1 | |
| fact_t062 | Boolean | 0..1 | |
| fact_t063 | Boolean | 0..1 | |
| fact_t064 | Boolean | 0..1 | |
| fact_t065 | Boolean | 0..1 | |
| fact_t066 | Boolean | 0..1 | |
| fact_t067 | Boolean | 0..1 | |
| fact_t068 | Boolean | 0..1 | |
| fact_t069 | Boolean | 0..1 | |
| fact_t070 | Boolean | 0..1 | |
| fact_t071 | Boolean | 0..1 | |
| fact_t072 | Boolean | 0..1 | |
| fact_t073 | Boolean | 0..1 | |
| fact_t074 | Boolean | 0..1 | |
| fact_t075 | Boolean | 0..1 | |
| fact_t076 | Boolean | 0..1 | |
| fact_t090 | Boolean | 0..1 | |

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

### GateT006

```filament
self.fact_t006 = true
```

### GateT007

```filament
self.fact_t007 = true
```

### GateT008

```filament
self.fact_t008 = true
```

### GateT009

```filament
self.fact_t009 = true
```

### GateT010

```filament
self.fact_t010 = true
```

### GateT011

```filament
self.fact_t011 = true
```

### GateT012

```filament
self.fact_t012 = true
```

### GateT013

```filament
self.fact_t013 = true
```

### GateT014

```filament
self.fact_t014 = true
```

### GateT037

```filament
self.fact_t037 = true
```

### GateT039

```filament
self.fact_t039 = true
```

### GateT040

```filament
self.fact_t040 = true
```

### GateT041

```filament
self.fact_t041 = true
```

### GateT042

```filament
self.fact_t042 = true
```

### GateT043

```filament
self.fact_t043 = true
```

### GateT044

```filament
self.fact_t044 = true
```

### GateT045

```filament
self.fact_t045 = true
```

### GateT046

```filament
self.fact_t046 = true
```

### GateT047

```filament
self.fact_t047 = true
```

### GateT048

```filament
self.fact_t048 = true
```

### GateT049

```filament
self.fact_t049 = true
```

### GateT050

```filament
self.fact_t050 = true
```

### GateT051

```filament
self.fact_t051 = true
```

### GateT052

```filament
self.fact_t052 = true
```

### GateT053

```filament
self.fact_t053 = true
```

### GateT054

```filament
self.fact_t054 = true
```

### GateT055

```filament
self.fact_t055 = true
```

### GateT056

```filament
self.fact_t056 = true
```

### GateT057

```filament
self.fact_t057 = true
```

### GateT058

```filament
self.fact_t058 = true
```

### GateT059

```filament
self.fact_t059 = true
```

### GateT060

```filament
self.fact_t060 = true
```

### GateT061

```filament
self.fact_t061 = true
```

### GateT062

```filament
self.fact_t062 = true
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

### GateT068

```filament
self.fact_t068 = true
```

### GateT069

```filament
self.fact_t069 = true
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

### GateT090

```filament
self.fact_t090 = true
```

### GateT075

```filament
self.fact_t075 = true
```

### GateT076

```filament
self.fact_t076 = true
```

## Operations

### m45_t001

Pre: GateT001

Source M45-T04. Actor `review_dispatch`. The required fact is established only with exact qualified independent reviewer under current Assignment/epoch and generation, complete subject and exact M28 E154 reserved. Bind reviewer, generation and reservation.

### m45_t002

Pre: GateT002

Source M45-T05. Actor `review_dispatch`. The required fact is established only with same qualified review and current request, positively known reviewer is author or lead or lacks applicable capability. Refuse reviewer_not_independent or reviewer_not_qualified.

### m45_t003

Pre: GateT003

Source M45-T06. Actor `native_observer`. The required fact is established only with exact bound reservation, session, current generation and independently verified native start. Accept the original start.

### m45_t004

Select the verified local posting disposition DispatchObserved and current exact subject. Pre: GateT004

Source M45-T07. Actor `linear_adapter`. The required fact is established only with exact authorized M31 original attributable posting intent and attempt, current full subject, exact head and well-formed record. Retain original dispatch coordinates and begin readback.

### m45_t005

Select the verified local posting disposition DispatchObserved and affirmatively stale original subject. Pre: GateT005

Source M45-T08. Actor `linear_adapter`. The required fact is established only with exact attributable original attempt but what dispatch saw is now verified stale. Retain the original dispatched attempt for exact containment through M31; refuse review applicability and prevent repeat.

### m45_t006

Pre: GateT006

Source M45-T09. Actor `review_authority`. The required fact is established only with original protected Board/Linear receipt matches all current coordinates, complete attestation explicitly has zero findings. Project the existing original receipt and exact settled review.

### m45_t007

Pre: GateT007

Source M45-T10. Actor `review_authority`. The required fact is established only with original protected Board/Linear receipt matches all current coordinates, complete attested nonempty set consists of distinct and exact original E192 records. Project the same original receipt and exact finding set to M46 and M06; M06 owns E042.

### m45_t008

Select the verified local posting disposition FinalRefused. Pre: GateT008

Source M45-T11. Actor `linear_adapter`. The required fact is established only with same original intent and provider final refusal establishes no record; durable M31 settlement. Close original attempt; future separate intent permitted.

### m45_t009

Select the verified local posting disposition Uncertain. Pre: GateT009

Source M45-T12. Actor `linear_adapter`. The required fact is established only with same original intent and attempt with effect boundary unknown. Hold exact effect and original reconciliation duty.

### m45_t010

Select the verified local posting disposition ReconciledAbsent. Pre: GateT010

Source M45-T14. Actor `linear_adapter`. The required fact is established only with same original attempt proved final without a stored record by exact Linear and M31 readback. Settle the original attempt as no record; a new protected intent may be requested.

### m45_t011

Pre: GateT011

Source M45-T15. Actor `review_dispatch`. The required fact is established only with current exact independent verification capability, epoch/generation, reservation and member scopes. Bind independent verification reviewer.

### m45_t012

Pre: GateT012

Source M45-T16. Actor `github_observer`. The required fact is established only with exact affected subject pin advanced; exact open E194 maps all affected member scopes and independent delta attestation plus M02 revision agree. Pin the verification subject without overwriting the original record.

### m45_t013

Pre: GateT013

Source M45-T17. Actor `finding_authority`. The required fact is established only with current exact member/finding disposal readback, with authoritative complete projection certifying at least one nonterminal finding. Retain the original receipt and the remaining duty.

### m45_t014

Pre: GateT014

Source M45-T18. Actor `finding_authority`. The required fact is established only with current exact member/finding disposal readback, with authoritative complete projection certifying every finding terminal. Record final applicable head, scope and exact dispositions; settle the matching duty.

### m45_t037

Select the verified local posting disposition RecordedCurrent. Pre: GateT037

Source M45-T13. Actor `review_authority`. The required fact is established only with same original intent/attempt, current complete exact original attributable Linear readback stored, exact finding set complete and E191 not yet committed. Compare-and-record one protected receipt and outbox E191.

### m45_t039

Select the verified local posting disposition ReconciliationPending. Pre: GateT039

Source M45-T13. Actor `linear_adapter`. The required fact is established only with same original intent/attempt, provider readback pending or evidence incomplete, absence of a record not proved. Keep the original effect and deadline.

### m45_t040

Pre: GateT040

Source M45-T27. Actor `github_observer`. The required fact is established only with verified same subject with a different current pin. Preserve immutable history; tell M47 to re-evaluate applicability.

### m45_t041

Pre: GateT041

Source M45-T19. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t042

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT042

Source M45-T19. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t043

Pre: GateT043

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t044

Pre: GateT044

Source M45-T25. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t045

Pre: GateT045

Source M45-T19. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t046

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT046

Source M45-T19. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t047

Pre: GateT047

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t048

Pre: GateT048

Source M45-T25. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t049

Pre: GateT049

Source M45-T19. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t050

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT050

Source M45-T19. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t051

Pre: GateT051

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t052

Pre: GateT052

Source M45-T25. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t053

Pre: GateT053

Source M45-T19. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t054

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT054

Source M45-T19. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t055

Pre: GateT055

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t056

Pre: GateT056

Source M45-T26. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t057

Pre: GateT057

Source M45-T19. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t058

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT058

Source M45-T19. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t059

Pre: GateT059

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t060

Pre: GateT060

Source M45-T25. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t061

Pre: GateT061

Source M45-T20. Actor `github_observer`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t062

Read the exact local owning M02 design-retirement evidence and affected review scope. Pre: GateT062

Source M45-T20. Actor `design_owner`. The required fact is established only with exact governing subject invalidation (for correction, positive disqualification), no existing supersession record, complete durable finding carry/discharge and original effect settled. Commit compare-once supersession and retain exact custody evidence.

### m45_t063

Pre: GateT063

Source M45-T21. Actor `review_authority`. The required fact is established only with same authorized original supersession receipt, durable carry/discharge for all open findings and original effect settled. Project supersession; ask M28 to close a live child under its authority.

### m45_t064

Pre: GateT064

Source M45-T25. Actor `review_withdrawal`. The required fact is established only with exact original authorized withdrawal receipt, original effect settled and complete durable finding carry/discharge. Project withdrawal and request qualified child closure.

### m45_t065

Pre: GateT065

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t066

Pre: GateT066

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t067

Pre: GateT067

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t068

Pre: GateT068

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t069

Pre: GateT069

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t070

Pre: GateT070

Source M45-T22. Actor `native_observer`. The required fact is established only with same bound reviewer and generation, authoritative lost/interrupted completion and original posting custody settled without acceptance. Retain evidence and obtain independent replacement through M14/M28.

### m45_t071

Pre: GateT071

Source M45-T23. Actor `native_observer`. The required fact is established only with same bound reviewer and generation was lost while original posting attempt remains unresolved. Keep M31 reconciliation and exact clock.

### m45_t072

Pre: GateT072

Source M45-T23. Actor `native_observer`. The required fact is established only with same bound reviewer and generation was lost while original posting attempt remains unresolved. Keep M31 reconciliation and exact clock.

### m45_t073

Pre: GateT073

Source M45-T24. Actor `review_dispatch`. The required fact is established only with replacement has current declared independent capability, current scope and generation, exact subject and fresh qualified reservation. Bind replacement; retain earlier partial evidence.

### m45_t074

Pre: GateT074

Source M45-T26. Actor `review_withdrawal`. The required fact is established only with same scope with unresolved original Linear effect, withdrawal cannot be qualified. Record refusal and retain original effect.

### m45_t090

Select the verified local posting disposition RecordedStale. Pre: GateT090

Source M45-T13. Actor `review_authority`. The required fact is established only with same original intent and attempt, independently fetched original exact attributed Linear record belongs to now-stale exact subject, original posting custody can settle and canonical receipt not committed; finding set complete. Retain original historical receipt exactly once, finish M31 custody, and require later supersession/carry readback before exit.

### m45_t075

Exact AttemptRecovered readback. Authenticate the original allocated reviewer-owned M31 operation and exact same Linear attempt, bound to its original review/round/revision, reviewer generation, frozen subject and stable key. Current exact unaffected subject is affirmed and no posting attempt is already bound in Recording. A reserved intent alone cannot qualify. E005 may be absent. Bind the exact original attempt and current frozen subject by compare-and-record and enter Recording. No posting, reenactment or E005 construction occurs. If the original record is already independently verified, only the existing current-record path can journal E191, once. An unavailable outcome stays under original custody.

Pre: GateT075

### m45_t076

Exact AttemptRecovered readback with the same original authorized attempt lineage under the same review/round, mechanical proof that its original frozen subject has since moved, and no posting attempt already bound in Recording. A mismatched original revision/round, foreign attempt or unknown subject remains unqualified. Bind the original attempt for custody and containment only. Preserve attempted subject and reason, enter Recording and read the same original Linear operation. Original historical recording uses the existing stale path if its exact disposition resolves. This does not establish acceptance, replace the actor or issue E005 or another post.

Pre: GateT076

## States

| State | Description |
|---|---|
| Requested | Review request and immutable subject admitted |
| Assigned | Independent native reviewer and reservation bound |
| Examining | Bound reviewer is examining the exact subject |
| Recording | One original attributed record effect is under readback |
| FindingsOpen | Exact review recorded and finding registry remains open |
| Interrupted | Original reviewer interrupted with safely settled posting custody |
| Resolved | Exact accepted record and all findings terminal |
| Superseded | Settled record custody and complete finding carry forward or discharge |
| Withdrawn | Withdrawal with settled original effect and complete finding accounting |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Requested | Assigned | m45_t001 | GateT001 |  |
| Requested | Requested | m45_t002 | GateT002 |  |
| Assigned | Examining | m45_t003 | GateT003 |  |
| Examining | Recording | m45_t004 | GateT004 |  |
| Examining | Recording | m45_t005 | GateT005 |  |
| Recording | Resolved | m45_t006 | GateT006 |  |
| Recording | FindingsOpen | m45_t007 | GateT007 |  |
| Recording | Examining | m45_t008 | GateT008 |  |
| Recording | Recording | m45_t009 | GateT009 |  |
| Recording | Examining | m45_t010 | GateT010 |  |
| FindingsOpen | FindingsOpen | m45_t011 | GateT011 |  |
| FindingsOpen | FindingsOpen | m45_t012 | GateT012 |  |
| FindingsOpen | FindingsOpen | m45_t013 | GateT013 |  |
| FindingsOpen | Resolved | m45_t014 | GateT014 |  |
| Recording | Recording | m45_t037 | GateT037 |  |
| Recording | Recording | m45_t039 | GateT039 |  |
| Resolved | Resolved | m45_t040 | GateT040 |  |
| Requested | Requested | m45_t041 | GateT041 |  |
| Requested | Requested | m45_t042 | GateT042 |  |
| Requested | Superseded | m45_t043 | GateT043 |  |
| Requested | Withdrawn | m45_t044 | GateT044 |  |
| Assigned | Assigned | m45_t045 | GateT045 |  |
| Assigned | Assigned | m45_t046 | GateT046 |  |
| Assigned | Superseded | m45_t047 | GateT047 |  |
| Assigned | Withdrawn | m45_t048 | GateT048 |  |
| Examining | Examining | m45_t049 | GateT049 |  |
| Examining | Examining | m45_t050 | GateT050 |  |
| Examining | Superseded | m45_t051 | GateT051 |  |
| Examining | Withdrawn | m45_t052 | GateT052 |  |
| Recording | Recording | m45_t053 | GateT053 |  |
| Recording | Recording | m45_t054 | GateT054 |  |
| Recording | Superseded | m45_t055 | GateT055 |  |
| Recording | Withdrawn | m45_t056 | GateT056 |  |
| Interrupted | Interrupted | m45_t057 | GateT057 |  |
| Interrupted | Interrupted | m45_t058 | GateT058 |  |
| Interrupted | Superseded | m45_t059 | GateT059 |  |
| Interrupted | Withdrawn | m45_t060 | GateT060 |  |
| FindingsOpen | FindingsOpen | m45_t061 | GateT061 |  |
| FindingsOpen | FindingsOpen | m45_t062 | GateT062 |  |
| FindingsOpen | Superseded | m45_t063 | GateT063 |  |
| FindingsOpen | Withdrawn | m45_t064 | GateT064 |  |
| Assigned | Interrupted | m45_t065 | GateT065 |  |
| Assigned | Interrupted | m45_t066 | GateT066 |  |
| Examining | Interrupted | m45_t067 | GateT067 |  |
| Examining | Interrupted | m45_t068 | GateT068 |  |
| Recording | Interrupted | m45_t069 | GateT069 |  |
| Recording | Interrupted | m45_t070 | GateT070 |  |
| Recording | Recording | m45_t071 | GateT071 |  |
| Recording | Recording | m45_t072 | GateT072 |  |
| Interrupted | Assigned | m45_t073 | GateT073 |  |
| Recording | Recording | m45_t074 | GateT074 |  |
| Recording | Recording | m45_t090 | GateT090 |  |
| Examining | Recording | m45_t075 | GateT075 |  |
| Examining | Recording | m45_t076 | GateT076 |  |

## Operating Rules

### Admission and authority

The first E189 for a Review ID and round admits Requested only through a declared request capability and an immutable binding to the case, scope, Assignment and applicable epoch, subject revision, required review methods and current head. A transaction compares the one-live-review index keyed by subject and pinned head. A duplicate original request returns its existing record. A distinct live review for the same subject/head refuses `review_already_open`. Unknown or stale evidence admits nothing. The canonical E189 is owned by dev-team. Freeze is the exact M06 E041/E043, or the governing specification revision and freeze authority for specification subjects. M70 identifies the applicable depth and required methods. Mere method coverage does not establish an Accepted M70 assessment.

Use the amended E189 authority and unchanged v1 payload at dev-team `b502f71fe0ca1480870149812fbf4231b72cb0d3`. A single subject pins its exact candidate head, or the declared specification revision and corresponding content head. A batch resolves E189 subject through M43's [Batch Review Subject](ix://agent-ix/ix-board/M43-BatchReviewSubject). Its immutable membership revision and full ordered member/candidate/head set, freeze and test evidence are the exact review subject. E189/E191 singular wire heads are the explicit anchor in that set. An unchanged anchor does not prove membership or member heads unchanged. A missing, unknown or mismatched full readback denies assignment, posting and acceptance. Each batch finding pins its reviewed member and exact head in its evidence.

For a delta, the E189 review identity resolves an approved prior-review reference in the immutable protected request record. No extra E189 wire field is introduced. The prior review must be Resolved, and the reviewer must attest the governing rule is unchanged while Board independently compares identical M02 design revisions (D-005). Correction delta applies only to an exact open E194 and its scoped findings. Confirmed disqualifying evidence starts a full review; unresolved comparison waits. The original reviewer can serve again if the current declared capability, Assignment/epoch and generation resolve, and their principal differs from author and lead (D-006). Runtime M28 owns the exact E154 reservation and E190/E155 dispatch observations; Board binds them.

### One attributable review receipt

The Board-controlled protected operation binds review ID/round, full subject and revision, exact head or batch anchor, attributed author, independent reviewer capability and generation, method, verdict and one M31 intent. M45 uses the [original posting readback](M45-PostingReadback.md) with authenticated and independently attributable M31 and Linear evidence. E005 may establish original dispatch when present. If it never arrives, qualify the exact original allocated attempt through independent owner readback and bind it to Recording. Verify the original review/round, stable key, action and attempt, current or affirmatively moved original subject, and independently bound generation. An original reservation alone, wrong lineage or unknown evidence cannot advance. An exact moved subject binds custody only and never supplies applicability. No transition dispatches a second post or reconstructs E005. E005, E007, E008 and E009 are provenance through those sources and are not direct M45 subscriptions. A new intent is eligible only after independently proved final nonapplication and original M31 settlement. Uncertainty and reviewer loss retain original custody. E006 remains a fact of the original provider and does not itself commit E191.

Board commits exactly one E191 keyed by review ID/round after its original Linear record is independently fetched and matches that complete protected binding, including origin, the independent review author represented by E191 author, method, head and provider record. The change author remains separate independence evidence. The durable transaction stores the complete finding-set readback and original E191 via outbox. A nonempty set requires a unique canonical E192 identifier and exact member/scope evidence for every finding. Truly empty is explicitly attested. Partial or unavailable results stay Recording and recover against the same effect. The original E191 is delivered to authorized consumers. Recording projects it through mutually exclusive attested-empty or complete-nonempty branches, without issuing a second E191. A nonempty projection hands the original review and exact finding inventory to M46 and M06, which owns E042. A downstream consumer resolves the exact state, findings, and scope before interpreting acceptance. Duplicate E191 observation has no additional effect.

### Deadline and terminal accounting

[The review-due policy](M45-ReviewDuePolicy.md) declares an unset duration and has no default. An approved finite policy binds the accepted original E189 in the protected Board admission. The [committed local start receipt](M45-ReviewDueOpened.md) verifies the exact original M14 ObtainReview registration and deadline for this review round. An unqualified request or absent duration cannot arm the clock. M14 evaluates the named clock under the original key and can record E085 when due. Read back that exact owning M14 duty and occurrence without subscribing to a new event or inferring any new action authority. M10 retains reviewer-silence authority by exact generation, M31 retains original posting custody and reconciliation deadline, and M14 retains distinct findings-age and duty accounting. Only the [committed matching closure receipt](M45-ReviewDueClosed.md) for an applicable stored review, supersession or withdrawal settles the exact original clock. Raw E191/E196/E420, an earlier head or foreign round, an unapplied attempted decision or unmatched custody cannot close the clock. Replays return stored timer results without affecting distinct or future rounds.

E196 is the single protected supersession record on a verified invalidation, including the [original M02 retirement readback](M45-DesignChangeReadback.md) where applicable. E020 remains M02 evidence with no direct M45 subscription. E420 is the authorized withdrawal record. A case-cancellation route cites exact original affected-case E048 in the protected Board withdrawal decision; the M45 consumer receives only its own E420. A protected command must compare settled original-effect custody and one durable successor or authorized discharge for every nonterminal finding before writing those records. Each open batch finding retains member/head attribution through the carry receipt. Recording with unresolved posting custody explicitly refuses withdrawal and records attempted invalidation without closing or losing effect evidence. Closed reviewer children go through M28 custody only. A new push never rewrites Resolved history or grants applicability to another head.

### T3 §9 dispositions and joined boundaries

Keep Board's attributed review grammar, original Linear provider receipt and `ix-board review post`, but route posting through M31 and exact readback (T3 §9 Board/M45). Add governed E189 admission, independent dispatch, interruption recovery and exact clocks. Adapt repo push supersession through M43, M46 and design revision proofs, preserving review and finding accountability. Remove prior-head and unqualified final-fix/rebase acceptance. M02 owns governing revision, M06 freeze/findings and case reconciliation, M28 child custody, M35 exact worktree/repository evidence, M43 batch membership and evidence, M46 finding lifecycle, M47 merge applicability, M70 accepted assessment. Same-attempt confirmed provider evidence is independently read from Linear and original M31 custody. Published E009, when available, remains an attributed M31 record. E420 is used under its issued owner index. No extra foreign event is emitted.

Spec scope: SWM-1608. The formal model checks exact subject/head, independent evidence, disjoint readback projection and one record under duplicate delivery. The recovery extension checks 144 combinations with no E005 delivery and 18 matched-duty closure combinations. Controls that bypass the original owner readback or close without the original M14 closure readback fail. No approval or production coverage is inferred from a bounded result.

An original E006 or E009 arriving after independently verified subject movement must settle the existing custody without granting applicability. Where readback confirms the now-stale record and exact finding accounting, record the attributable original receipt, preserve findings and settle with E196 only after the successor/discharge readback. Prior-head evidence never moves the current review to Resolved.

M45-T01–T03 qualified ingress, T04–T27 typed transitions and authoritative posting readback, T28–T31 common classification.

### Common event classification

Verify the attributed issuer, allowed scope, original subject and version before evaluating any row. Repeated event identity with the same payload returns its durable stored result. A changed payload under that identity is a conflict. Stale revision, generation or inapplicable input leaves state unchanged and records the refusal. A missing prerequisite leaves state unchanged with the missing fact and qualified evidence owner. No row turns unknown evidence into authorization or terminal success. Where equally qualified rows compete, only the exact disjoint source condition and durable current version choose an operation. Otherwise keep custody and report ambiguity. [Qualified original guard evidence](M45-ReviewEvidence.md) retains each named owner separately. The M31 outcome or verified absence of any original reserved effect qualifies the custody check. M46's complete exact finding inventory can positively show zero outstanding findings; otherwise the guard needs each applicable carry/discharge receipt. A sealed local readback discriminator makes nonmatching branch guards known false. Unknown material facts in the applicable branch remain unknown and cannot grant an alternative branch.

### Machine invariants and acceptance cases

Only the exact immutable currently applicable subject can resolve by E191 or final E195. An earlier head, stale generation, missing batch member or mismatch in the complete independent finding set keeps current acceptance unavailable. One Review ID/round has at most one original Board/Linear E191. A replacement generation cannot override unclear posting custody. A terminal review has verified complete settling, carry or discharge for every finding; unrelated batches and heads retain their records and independent duties.

| Acceptance case | Expected result |
|---|---|
| Correct id and anchor, one batch member head changed | Refuse applicability and retain old receipt. |
| Independently verified empty versus complete nonempty readback | Exactly one original record, then Resolved versus FindingsOpen. An incomplete set does not advance. |
| Original E005 absent, posting result or child outcome lost | Read back the original allocated attempt and attributable provider evidence. Current exact proof can recover Recording and publish the existing E191 once. Foreign or unknown custody preserves the original protected effect; positively stale scope permits only containment. |
| Raw or earlier-round E191, E196 or E420 | Leave the current deadline active. Only original M45 application and verified M14 same-duty closure can produce the closing receipt. |
| Author or lead assigned as reviewer, or governing design revision changes in a delta | Refuse independence or require full new assessment, respectively. |

### Evidence checkpoints

FR-020 pin: `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. The catalogue input is dev-team SWM-1546 at `8d1e7717188fd2f4f0e7c76078b3a9f34790548b`. Scripted checks cover strict Quire typing, normalized graph reachability and nonterminal exits, owned logical payload schemas, and the bounded FSL manifest `../../formal/M45.run.json`. Operational behavior and independent acceptance remain separate evidence.
