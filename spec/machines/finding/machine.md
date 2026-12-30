---
id: M46
title: "Review finding and disposition"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E187
  - type: consumes
    target: ix://agent-ix/ix-board/E191
  - type: consumes
    target: ix://agent-ix/ix-board/E192
  - type: consumes
    target: ix://agent-ix/ix-board/E193
  - type: consumes
    target: ix://agent-ix/ix-board/E194
  - type: consumes
    target: ix://agent-ix/ix-board/E195
  - type: consumes
    target: ix://agent-ix/ix-board/E196
  - type: consumes
    target: ix://agent-ix/ix-board/E420
  - type: raises
    target: ix://agent-ix/ix-board/E192
  - type: raises
    target: ix://agent-ix/ix-board/E193
  - type: raises
    target: ix://agent-ix/ix-board/E194
  - type: raises
    target: ix://agent-ix/ix-board/E195
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingUnansweredArmed
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingVerificationArmed
  - type: raises
    target: ix://agent-ix/ix-board/M46-FindingSettled
operating_contract:
  owner: ix://agent-ix/ix-board/M46
  subject: ix://agent-ix/ix-board/M46
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Open
  terminal_states: [Fixed, Rejected, Deferred, AcceptedNoChange, Superseded]
  actors:
    - id: proposal_authority
      authority: ix://agent-ix/ix-board/M46
    - id: verification_request
      authority: ix://agent-ix/ix-board/M46
    - id: independent_reviewer
      authority: ix://agent-ix/ix-board/M46
    - id: github_observer
      authority: ix://agent-ix/ix-board/M43
    - id: review_authority
      authority: ix://agent-ix/ix-board/M45
  transitions:
    - id: M46-T001
      operation: m46_t001
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T002
      operation: m46_t002
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T003
      operation: m46_t003
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T004
      operation: m46_t004
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T005
      operation: m46_t005
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T006
      operation: m46_t006
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T007
      operation: m46_t007
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T008
      operation: m46_t008
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T009
      operation: m46_t009
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T010
      operation: m46_t010
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T011
      operation: m46_t011
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T012
      operation: m46_t012
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T013
      operation: m46_t013
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T014
      operation: m46_t014
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T015
      operation: m46_t015
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T016
      operation: m46_t016
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T017
      operation: m46_t017
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T018
      operation: m46_t018
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T019
      operation: m46_t019
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T020
      operation: m46_t020
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T021
      operation: m46_t021
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T022
      operation: m46_t022
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T023
      operation: m46_t023
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T024
      operation: m46_t024
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T025
      operation: m46_t025
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T026
      operation: m46_t026
      event: ix://agent-ix/ix-board/E193
      actor: proposal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T027
      operation: m46_t027
      event: ix://agent-ix/ix-board/E194
      actor: verification_request
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingVerificationArmed]
    - id: M46-T028
      operation: m46_t028
      event: ix://agent-ix/ix-board/E194
      actor: verification_request
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingVerificationArmed]
    - id: M46-T029
      operation: m46_t029
      event: ix://agent-ix/ix-board/E194
      actor: verification_request
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingVerificationArmed]
    - id: M46-T030
      operation: m46_t030
      event: ix://agent-ix/ix-board/E194
      actor: verification_request
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingVerificationArmed]
    - id: M46-T031
      operation: m46_t031
      event: ix://agent-ix/ix-board/E194
      actor: verification_request
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T032
      operation: m46_t032
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T033
      operation: m46_t033
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T034
      operation: m46_t034
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T035
      operation: m46_t035
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T036
      operation: m46_t036
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T037
      operation: m46_t037
      event: ix://agent-ix/ix-board/E195
      actor: independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T038
      operation: m46_t038
      event: ix://agent-ix/ix-board/E187
      actor: github_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T039
      operation: m46_t039
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T040
      operation: m46_t040
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T041
      operation: m46_t041
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T042
      operation: m46_t042
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T043
      operation: m46_t043
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T044
      operation: m46_t044
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T045
      operation: m46_t045
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T046
      operation: m46_t046
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T047
      operation: m46_t047
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T048
      operation: m46_t048
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T049
      operation: m46_t049
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T050
      operation: m46_t050
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T051
      operation: m46_t051
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T052
      operation: m46_t052
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T053
      operation: m46_t053
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T054
      operation: m46_t054
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T055
      operation: m46_t055
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T056
      operation: m46_t056
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T057
      operation: m46_t057
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T058
      operation: m46_t058
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T059
      operation: m46_t059
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T060
      operation: m46_t060
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T061
      operation: m46_t061
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T062
      operation: m46_t062
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T063
      operation: m46_t063
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T064
      operation: m46_t064
      event: ix://agent-ix/ix-board/E196
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M46-T065
      operation: m46_t065
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: M46-T066
      operation: m46_t066
      event: ix://agent-ix/ix-board/E420
      actor: review_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: GateT001
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT002
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT003
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT004
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT005
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT006
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT007
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT008
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT009
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT010
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT011
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT012
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT013
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT014
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT015
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT016
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT017
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT018
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT019
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT020
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT021
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT022
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT023
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT024
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT025
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT026
      evidence:
        - fact: ix://agent-ix/ix-board/E193
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT027
      evidence:
        - fact: ix://agent-ix/ix-board/E194
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT028
      evidence:
        - fact: ix://agent-ix/ix-board/E194
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT029
      evidence:
        - fact: ix://agent-ix/ix-board/E194
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT030
      evidence:
        - fact: ix://agent-ix/ix-board/E194
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT031
      evidence:
        - fact: ix://agent-ix/ix-board/E194
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT032
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT033
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT034
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT035
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT036
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT037
      evidence:
        - fact: ix://agent-ix/ix-board/E195
          authority: ix://agent-ix/ix-board/M46
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M46
      on_unknown: wait-for-evidence
    - clause: GateT038
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/ix-board/M43
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M43
      on_unknown: wait-for-evidence
    - clause: GateT039
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT040
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT041
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT042
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT043
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT044
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT045
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT046
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT047
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT048
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT049
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT050
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT051
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT052
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT053
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT054
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT055
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT056
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT057
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT058
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT059
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT060
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT061
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT062
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT063
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT064
      evidence:
        - fact: ix://agent-ix/ix-board/E196
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT065
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
    - clause: GateT066
      evidence:
        - fact: ix://agent-ix/ix-board/E420
          authority: ix://agent-ix/ix-board/M45
        - fact: ix://agent-ix/ix-board/M46-FindingGuardEvidence
          authority: ix://agent-ix/ix-board/M45
      on_unknown: wait-for-evidence
  clocks:
    - id: finding_unanswered
      authority: ix://agent-ix/ix-board/M14
      starts_on: ix://agent-ix/ix-board/M46-FindingUnansweredArmed
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M46-FindingClockPolicy
      cancel_on: [ix://agent-ix/ix-board/M46-FindingSettled]
    - id: finding_verification
      authority: ix://agent-ix/ix-board/M14
      starts_on: ix://agent-ix/ix-board/M46-FindingVerificationArmed
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/ix-board/M46-FindingClockPolicy
      cancel_on: [ix://agent-ix/ix-board/M46-FindingSettled]
---
# [M46] Review finding and disposition

Design ticket SWM-1609. This state machine applies FR-020 to one immutable subject. Its transitions are normalized from the corresponding source table in machines/5.6-review-merge-closure.md.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| fact_t001 | Boolean | 1..1 | |
| fact_t002 | Boolean | 1..1 | |
| fact_t003 | Boolean | 1..1 | |
| fact_t004 | Boolean | 1..1 | |
| fact_t005 | Boolean | 1..1 | |
| fact_t006 | Boolean | 1..1 | |
| fact_t007 | Boolean | 1..1 | |
| fact_t008 | Boolean | 1..1 | |
| fact_t009 | Boolean | 1..1 | |
| fact_t010 | Boolean | 1..1 | |
| fact_t011 | Boolean | 1..1 | |
| fact_t012 | Boolean | 1..1 | |
| fact_t013 | Boolean | 1..1 | |
| fact_t014 | Boolean | 1..1 | |
| fact_t015 | Boolean | 1..1 | |
| fact_t016 | Boolean | 1..1 | |
| fact_t017 | Boolean | 1..1 | |
| fact_t018 | Boolean | 1..1 | |
| fact_t019 | Boolean | 1..1 | |
| fact_t020 | Boolean | 1..1 | |
| fact_t021 | Boolean | 1..1 | |
| fact_t022 | Boolean | 1..1 | |
| fact_t023 | Boolean | 1..1 | |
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
| fact_t035 | Boolean | 1..1 | |
| fact_t036 | Boolean | 1..1 | |
| fact_t037 | Boolean | 1..1 | |
| fact_t038 | Boolean | 1..1 | |
| fact_t039 | Boolean | 1..1 | |
| fact_t040 | Boolean | 1..1 | |
| fact_t041 | Boolean | 1..1 | |
| fact_t042 | Boolean | 1..1 | |
| fact_t043 | Boolean | 1..1 | |
| fact_t044 | Boolean | 1..1 | |
| fact_t045 | Boolean | 1..1 | |
| fact_t046 | Boolean | 1..1 | |
| fact_t047 | Boolean | 1..1 | |
| fact_t048 | Boolean | 1..1 | |
| fact_t049 | Boolean | 1..1 | |
| fact_t050 | Boolean | 1..1 | |
| fact_t051 | Boolean | 1..1 | |
| fact_t052 | Boolean | 1..1 | |
| fact_t053 | Boolean | 1..1 | |
| fact_t054 | Boolean | 1..1 | |
| fact_t055 | Boolean | 1..1 | |
| fact_t056 | Boolean | 1..1 | |
| fact_t057 | Boolean | 1..1 | |
| fact_t058 | Boolean | 1..1 | |
| fact_t059 | Boolean | 1..1 | |
| fact_t060 | Boolean | 1..1 | |
| fact_t061 | Boolean | 1..1 | |
| fact_t062 | Boolean | 1..1 | |
| fact_t063 | Boolean | 1..1 | |
| fact_t064 | Boolean | 1..1 | |
| fact_t065 | Boolean | 1..1 | |
| fact_t066 | Boolean | 1..1 | |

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

### GateT015

```filament
self.fact_t015 = true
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

### GateT019

```filament
self.fact_t019 = true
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

### GateT023

```filament
self.fact_t023 = true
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

### GateT035

```filament
self.fact_t035 = true
```

### GateT036

```filament
self.fact_t036 = true
```

### GateT037

```filament
self.fact_t037 = true
```

### GateT038

```filament
self.fact_t038 = true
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

## Operations

### m46_t001

Pre: GateT001

Source M46-T03. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant fix, exact finding/review revision and qualified fix-proposal capability and scoped supporting evidence. Record proposal revision and retain prior proposal evidence.

### m46_t002

Pre: GateT002

Source M46-T04. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant reject, exact finding/review revision and qualified non-fix capability and attributable written reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t003

Pre: GateT003

Source M46-T05. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant defer, exact finding/review revision and qualified non-fix capability and durable exact M01/Linear work-link readback. Record proposal revision and retain prior proposal evidence.

### m46_t004

Pre: GateT004

Source M46-T06. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant no_change, exact finding/review revision and qualified non-fix capability and attributable reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t005

Pre: GateT005

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t006

Pre: GateT006

Source M46-T03. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant fix, exact finding/review revision and qualified fix-proposal capability and scoped supporting evidence. Record proposal revision and retain prior proposal evidence.

### m46_t007

Pre: GateT007

Source M46-T04. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant reject, exact finding/review revision and qualified non-fix capability and attributable written reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t008

Pre: GateT008

Source M46-T05. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant defer, exact finding/review revision and qualified non-fix capability and durable exact M01/Linear work-link readback. Record proposal revision and retain prior proposal evidence.

### m46_t009

Pre: GateT009

Source M46-T06. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant no_change, exact finding/review revision and qualified non-fix capability and attributable reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t010

Pre: GateT010

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t011

Pre: GateT011

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant reject, exact finding/review revision and qualified non-fix capability and attributable written reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t012

Pre: GateT012

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant defer, exact finding/review revision and qualified non-fix capability and durable exact M01/Linear work-link readback. Record proposal revision and retain prior proposal evidence.

### m46_t013

Pre: GateT013

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant no_change, exact finding/review revision and qualified non-fix capability and attributable reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t014

Pre: GateT014

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t015

Pre: GateT015

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant fix, exact finding/review revision and qualified fix-proposal capability and scoped supporting evidence. Record proposal revision and retain prior proposal evidence.

### m46_t016

Pre: GateT016

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant defer, exact finding/review revision and qualified non-fix capability and durable exact M01/Linear work-link readback. Record proposal revision and retain prior proposal evidence.

### m46_t017

Pre: GateT017

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant no_change, exact finding/review revision and qualified non-fix capability and attributable reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t018

Pre: GateT018

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t019

Pre: GateT019

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant fix, exact finding/review revision and qualified fix-proposal capability and scoped supporting evidence. Record proposal revision and retain prior proposal evidence.

### m46_t020

Pre: GateT020

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant reject, exact finding/review revision and qualified non-fix capability and attributable written reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t021

Pre: GateT021

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant no_change, exact finding/review revision and qualified non-fix capability and attributable reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t022

Pre: GateT022

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t023

Pre: GateT023

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant fix, exact finding/review revision and qualified fix-proposal capability and scoped supporting evidence. Record proposal revision and retain prior proposal evidence.

### m46_t024

Pre: GateT024

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant reject, exact finding/review revision and qualified non-fix capability and attributable written reason and evidence. Record proposal revision and retain prior proposal evidence.

### m46_t025

Pre: GateT025

Source M46-T08. Actor `proposal_authority`. The required fact is established only with exact original current E193 variant defer, exact finding/review revision and qualified non-fix capability and durable exact M01/Linear work-link readback. Record proposal revision and retain prior proposal evidence.

### m46_t026

Pre: GateT026

Source M46-T07. Actor `proposal_authority`. The required fact is established only with same exact authorized defer proposal, qualified linked work positively absent. Refuse no_linked_ticket without replacing proposal.

### m46_t027

Pre: GateT027

Source M46-T09. Actor `verification_request`. The required fact is established only with exact original current E194 for fix proposal under a current verification-request capability; pushed exact correction and scoped M36 test readback. Freeze original proposal and applicable head for independent verification.

### m46_t028

Pre: GateT028

Source M46-T11. Actor `verification_request`. The required fact is established only with exact original current E194 for reject proposal under a current verification-request capability; unchanged exact head and supporting evidence; tests required only by applicable policy. Freeze original proposal and applicable head for independent verification.

### m46_t029

Pre: GateT029

Source M46-T11. Actor `verification_request`. The required fact is established only with exact original current E194 for defer proposal under a current verification-request capability; unchanged exact head and supporting evidence; tests required only by applicable policy. Freeze original proposal and applicable head for independent verification.

### m46_t030

Pre: GateT030

Source M46-T11. Actor `verification_request`. The required fact is established only with exact original current E194 for no_change proposal under a current verification-request capability; unchanged exact head and supporting evidence; tests required only by applicable policy. Freeze original proposal and applicable head for independent verification.

### m46_t031

Pre: GateT031

Source M46-T10. Actor `verification_request`. The required fact is established only with same exact verification request, correction head positively absent or stale. Refuse no_correction_head.

### m46_t032

Pre: GateT032

Source M46-T12. Actor `independent_reviewer`. The required fact is established only with exact original E195 outcome fixed for fix qualified matching proposal; current authorized independent capability, exact unchanged/applicable head and every required source read back. Store and project the one original disposition receipt.

### m46_t033

Pre: GateT033

Source M46-T13. Actor `independent_reviewer`. The required fact is established only with exact original E195 outcome rejected for reject qualified matching proposal; current authorized independent capability, exact unchanged/applicable head and every required source read back. Store and project the one original disposition receipt.

### m46_t034

Pre: GateT034

Source M46-T13. Actor `independent_reviewer`. The required fact is established only with exact original E195 outcome deferred for defer qualified matching proposal; current authorized independent capability, exact unchanged/applicable head and every required source read back. Store and project the one original disposition receipt.

### m46_t035

Pre: GateT035

Source M46-T13. Actor `independent_reviewer`. The required fact is established only with exact original E195 outcome accepted_no_change for no_change qualified matching proposal; current authorized independent capability, exact unchanged/applicable head and every required source read back. Store and project the one original disposition receipt.

### m46_t036

Pre: GateT036

Source M46-T14. Actor `independent_reviewer`. The required fact is established only with exact original E195 outcome still_open for any qualified matching proposal; current authorized independent capability, exact unchanged/applicable head and every required source read back. Store and project the one original disposition receipt.

### m46_t037

Pre: GateT037

Source M46-T15. Actor `independent_reviewer`. The required fact is established only with same qualified reviewer, scope and head; positive outcome/active-proposal mismatch (excluding still_open). Refuse outcome_mismatch.

### m46_t038

Pre: GateT038

Source M46-T16. Actor `github_observer`. The required fact is established only with exact applicable candidate/head changed and original E194 is a fix verification request. Invalidate its verification; preserve previous evidence and require a fresh E194.

### m46_t039

Pre: GateT039

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t040

Pre: GateT040

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t041

Pre: GateT041

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t042

Pre: GateT042

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t043

Pre: GateT043

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t044

Pre: GateT044

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t045

Pre: GateT045

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t046

Pre: GateT046

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t047

Pre: GateT047

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t048

Pre: GateT048

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t049

Pre: GateT049

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t050

Pre: GateT050

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t051

Pre: GateT051

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t052

Pre: GateT052

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t053

Pre: GateT053

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t054

Pre: GateT054

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t055

Pre: GateT055

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t056

Pre: GateT056

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t057

Pre: GateT057

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t058

Pre: GateT058

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t059

Pre: GateT059

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t060

Pre: GateT060

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t061

Pre: GateT061

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t062

Pre: GateT062

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t063

Pre: GateT063

Source M46-T17. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t064

Pre: GateT064

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

### m46_t065

Pre: GateT065

Source M46-T18. Actor `review_authority`. The required fact is established only with exact review's terminal record and durable readback of successor finding with original finding backlink or authorized discharge. Store original carry receipt; preserve finding history.

### m46_t066

Pre: GateT066

Source M46-T19. Actor `review_authority`. The required fact is established only with exact review terminal proposal but the required successor or discharge is positively absent. Refuse carry; retain original finding and duty.

## States

| State | Description |
|---|---|
| Open | Stable attributable finding opened |
| FixProposed | Current proposal requests an evidence-backed fix |
| RejectionProposed | Current proposal gives reason for rejection |
| DeferralProposed | Current proposal names independently verified linked work |
| NoChangeProposed | Current proposal gives reason to accept with no change |
| AwaitingVerification | One immutable proposal and head await independent readback |
| StillOpen | Reviewer independently found a problem remains |
| Fixed | Current correction and exact tests independently verified |
| Rejected | Rejection independently verified |
| Deferred | Deferred work independently verified |
| AcceptedNoChange | No change independently verified |
| Superseded | Finding has verified successor or authorized discharge |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Open | FixProposed | m46_t001 | GateT001 |  |
| Open | RejectionProposed | m46_t002 | GateT002 |  |
| Open | DeferralProposed | m46_t003 | GateT003 |  |
| Open | NoChangeProposed | m46_t004 | GateT004 |  |
| Open | Open | m46_t005 | GateT005 |  |
| StillOpen | FixProposed | m46_t006 | GateT006 |  |
| StillOpen | RejectionProposed | m46_t007 | GateT007 |  |
| StillOpen | DeferralProposed | m46_t008 | GateT008 |  |
| StillOpen | NoChangeProposed | m46_t009 | GateT009 |  |
| StillOpen | StillOpen | m46_t010 | GateT010 |  |
| FixProposed | RejectionProposed | m46_t011 | GateT011 |  |
| FixProposed | DeferralProposed | m46_t012 | GateT012 |  |
| FixProposed | NoChangeProposed | m46_t013 | GateT013 |  |
| FixProposed | FixProposed | m46_t014 | GateT014 |  |
| RejectionProposed | FixProposed | m46_t015 | GateT015 |  |
| RejectionProposed | DeferralProposed | m46_t016 | GateT016 |  |
| RejectionProposed | NoChangeProposed | m46_t017 | GateT017 |  |
| RejectionProposed | RejectionProposed | m46_t018 | GateT018 |  |
| DeferralProposed | FixProposed | m46_t019 | GateT019 |  |
| DeferralProposed | RejectionProposed | m46_t020 | GateT020 |  |
| DeferralProposed | NoChangeProposed | m46_t021 | GateT021 |  |
| DeferralProposed | DeferralProposed | m46_t022 | GateT022 |  |
| NoChangeProposed | FixProposed | m46_t023 | GateT023 |  |
| NoChangeProposed | RejectionProposed | m46_t024 | GateT024 |  |
| NoChangeProposed | DeferralProposed | m46_t025 | GateT025 |  |
| NoChangeProposed | NoChangeProposed | m46_t026 | GateT026 |  |
| FixProposed | AwaitingVerification | m46_t027 | GateT027 |  |
| RejectionProposed | AwaitingVerification | m46_t028 | GateT028 |  |
| DeferralProposed | AwaitingVerification | m46_t029 | GateT029 |  |
| NoChangeProposed | AwaitingVerification | m46_t030 | GateT030 |  |
| FixProposed | FixProposed | m46_t031 | GateT031 |  |
| AwaitingVerification | Fixed | m46_t032 | GateT032 |  |
| AwaitingVerification | Rejected | m46_t033 | GateT033 |  |
| AwaitingVerification | Deferred | m46_t034 | GateT034 |  |
| AwaitingVerification | AcceptedNoChange | m46_t035 | GateT035 |  |
| AwaitingVerification | StillOpen | m46_t036 | GateT036 |  |
| AwaitingVerification | AwaitingVerification | m46_t037 | GateT037 |  |
| AwaitingVerification | FixProposed | m46_t038 | GateT038 |  |
| Open | Superseded | m46_t039 | GateT039 |  |
| Open | Open | m46_t040 | GateT040 |  |
| Open | Superseded | m46_t041 | GateT041 |  |
| Open | Open | m46_t042 | GateT042 |  |
| StillOpen | Superseded | m46_t043 | GateT043 |  |
| StillOpen | StillOpen | m46_t044 | GateT044 |  |
| StillOpen | Superseded | m46_t045 | GateT045 |  |
| StillOpen | StillOpen | m46_t046 | GateT046 |  |
| AwaitingVerification | Superseded | m46_t047 | GateT047 |  |
| AwaitingVerification | AwaitingVerification | m46_t048 | GateT048 |  |
| AwaitingVerification | Superseded | m46_t049 | GateT049 |  |
| AwaitingVerification | AwaitingVerification | m46_t050 | GateT050 |  |
| FixProposed | Superseded | m46_t051 | GateT051 |  |
| FixProposed | FixProposed | m46_t052 | GateT052 |  |
| FixProposed | Superseded | m46_t053 | GateT053 |  |
| FixProposed | FixProposed | m46_t054 | GateT054 |  |
| RejectionProposed | Superseded | m46_t055 | GateT055 |  |
| RejectionProposed | RejectionProposed | m46_t056 | GateT056 |  |
| RejectionProposed | Superseded | m46_t057 | GateT057 |  |
| RejectionProposed | RejectionProposed | m46_t058 | GateT058 |  |
| DeferralProposed | Superseded | m46_t059 | GateT059 |  |
| DeferralProposed | DeferralProposed | m46_t060 | GateT060 |  |
| DeferralProposed | Superseded | m46_t061 | GateT061 |  |
| DeferralProposed | DeferralProposed | m46_t062 | GateT062 |  |
| NoChangeProposed | Superseded | m46_t063 | GateT063 |  |
| NoChangeProposed | NoChangeProposed | m46_t064 | GateT064 |  |
| NoChangeProposed | Superseded | m46_t065 | GateT065 |  |
| NoChangeProposed | NoChangeProposed | m46_t066 | GateT066 |  |

## Operating Rules

### Stable identity and canonical observations

An exact E192 opens one stable finding under a Review ID/round and a complete M45 E191 original Board/Linear readback. The record binds severity, evidence, applicable subject/head, and the author. For a batch, evidence also binds the member and exact reviewed head in M43's immutable subject. The qualified reviewer submits E192 in the protected intake, where M45 can validate completeness of the reserved IDs independently of opening projections. A new E192 and original E191 may be staged in either order; Open is exposed only after exact matching intake and complete review/outbox records agree. Duplicate intake returns the one original identity. An arbitrary finding object cannot create a second finding or create one outside its review.

The protected actor intake emits E192–E195 once using the canonical Board declaration and original idempotency key, before consumers apply the transition. E193 compares exact case-revision and current declared Assignment capability before accepting a proposed result. The capability may distinguish proposing fixes from proposing non-fix outcomes; no role-name check is sufficient. Rejection/no-change require attributable reason and evidence. Deferral requires a durable linked work intake record independently read from M01 and its external tracker; text or an unverified link is incomplete. A different qualified proposal advances proposal revision and retains the previous one and its deadline evidence.

### Verification and disposition

E194 is issued from the current case authority only against a specific proposal revision and current applicable head. Fix verification requires the exact pushed correction and M36 scoped test readback. A non-fix E194 uses the required wire correction_head field to name the verified applicable unchanged head, with the verified list of targeted tests when required, or an explicit empty list when none applies. Supporting evidence remains in the pinned E193 and immutable request record. No push is required for a non-fix outcome.

E195 is canonically written by the Board intake after an authorized independent reviewer bound by M45 reads back the exact evidence, current proposal and applicable head. The reviewer cannot equal the proposer, work author or case lead. A reviewer who examined an earlier revision can verify a delta while independent (D-006, M45 qualified Assignment and M02 design revision). All severities use the same independence and verification checks (D-008). A stale proposal, wrong head, mismatched outcome, unreadable source or unconfirmed actor cannot produce a terminal outcome. A verified StillOpen receipt records the finding/issue as open and carries its outstanding duty. All consumers receive the original E195; applying it does not issue another. M06 can exit Fixing on an independently verified compatible terminal non-fix outcome without a push; M45 and M47 independently read the exact finding projection. Exact readback following M35 changes may invalidate a pending correction.

E421 retirement was recorded on dev-team `ffb2132acaa24be1be8c1a476dce228d046e6dfd`. A lead's read under D-007 is attributable receipt metadata only, with no independent permission, obligation, state move, event, paused age or reset deadline. An exact E196 or E420 can settle a nonterminal finding only when the one mandatory original readback proves a durable successor finding (with backlink and original member/head) or authorized explicit discharge. A successor canonical E192 is routed through ordinary admission and retained once; a source retirement does not issue another successor. Missing carry leaves the record and M45 exit unsettled.

### Clocks and scope

M14 owns the original unanswered and verification duty clocks. The typed M46-FindingClockPolicy declares the source domains and unset duration values. M46-FindingUnansweredArmed projects only the committed Open admission; M46-FindingVerificationArmed projects only a qualified E194 that has durably committed the exact AwaitingVerification scope and a fresh configured clock. Neither a staged source receipt nor a retry replaces the original age. M46-FindingSettled is emitted only by a verified terminal disposition or durable successor/carry discharge commit, for each exact matching original armed kind and instance. StillOpen, a lead read receipt, unrelated or stale E195/E196/E420, and an unverified carry leave the original deadline intact. The M45 reviewer assignment clock and original M14 duty retain their own sources. Exact expiry is read from M14's E085 ResolveFindings or ObtainReview duty, without an added subscription.

### T3 §9 dispositions and joined boundaries

Keep Board review record grammar and source attribution. Replace the unbound finding-disposition move with qualified E193/E194/E195 and exact readback; preserve proposer, independent verifier, evidence, applicable head and all history. Extend M06 Fixing so terminal non-fix E195 may reopen merge evaluation without a push. Use E187 from M43 as exact correction invalidation and E196/E420 from M45 for durable carry. Delete Acknowledged and its candidate event from execution under D-007, preserve receipt-only access; there is no severity shortcut under D-008. M06 owns case progression, M35 worktree provenance, M45 independent review and full set, M47 applies the blocking policy to current dispositions.

Spec scope: SWM-1609. The bounded proof covers each proposal/disposition pairing, every severity, exact head/proposer/reviewer, independent evidence, receipt-only read, and verified carry.

Terminal states retain immutability. A new E193/E194/E195 aimed at a terminal revision refuses finding_closed, while a duplicate canonical request returns the existing decision.

M46-T01 canonical admission, T02 removed by D-007, T03–T19 typed transitions, T20–T24 common classification.

### Common event classification

Verify the attributed issuer, allowed scope, original subject and version before evaluating any row. Repeated event identity with the same payload returns its durable stored result. A changed payload under that identity is a conflict. Stale revision, generation or inapplicable input leaves state unchanged and records the refusal. A missing prerequisite leaves state unchanged with the missing fact and qualified evidence owner. No row turns unknown evidence into authorization or terminal success. Where equally qualified rows compete, only the exact disjoint source condition and durable current version choose an operation. Otherwise keep custody and report ambiguity.

### Machine invariants and acceptance cases

Every original finding remains reachable by its stable Review ID and finding identity. It cannot leave the open set without the exact qualified independent terminal disposition or one durable carry/discharge. A terminal disposition is immutable. An active proposal's author never verifies it. A verified unchanged head supports non-fix transitions without a push. Deferral requires verified linked work and opening a record or reading it cannot reset its due clock.

| Acceptance case | Expected result |
|---|---|
| Matching proposals and receipts across all severities | Independent exact readback permits the corresponding disposition, with no special severity branch. |
| Proposer self-verifies, head moved, or matching linked-work evidence is absent | Keep finding active; store the refusal or missing fact. |
| Lead reads a finding | Record receipt metadata only. The original due ordinal remains. |
| Review retires without successor or authored discharge | Keep finding and obligation; review cannot cleanly leave. |

### Evidence checkpoints

FR-020 pin: `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. The catalogue input is dev-team SWM-1546 at `8d1e7717188fd2f4f0e7c76078b3a9f34790548b`. Scripted checks cover strict Quire typing, normalized graph reachability and nonterminal exits, owned logical payload schemas, and the bounded FSL manifest `../../formal/M46.run.json`. Operational behavior and independent acceptance remain separate evidence.
