---
id: M54
title: "Incremental source cursor"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E224
  - type: consumes
    target: ix://agent-ix/ix-board/E225
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E229
  - type: consumes
    target: ix://agent-ix/ix-board/E237
  - type: consumes
    target: ix://agent-ix/ix-board/E238
  - type: consumes
    target: ix://agent-ix/ix-board/E239
  - type: consumes
    target: ix://agent-ix/ix-board/E443
  - type: raises
    target: ix://agent-ix/ix-board/E228
  - type: raises
    target: ix://agent-ix/ix-board/E229
  - type: raises
    target: ix://agent-ix/ix-board/E237
  - type: raises
    target: ix://agent-ix/ix-board/E238
  - type: raises
    target: ix://agent-ix/ix-board/E239
  - type: raises
    target: ix://agent-ix/ix-board/E443
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M54-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Uninitialized",
  "terminal_states": [],
  "actors": [
    {
      "id": "actor_1",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_2",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_3",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_4",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_5",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_7",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M54_T01_E224_actor_1_0",
      "operation": "M54_T01_E224_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T01_E224_actor_1_1",
      "operation": "M54_T01_E224_actor_1_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T02_E225_actor_2_2",
      "operation": "M54_T02_E225_actor_2_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T02_E225_actor_2_3",
      "operation": "M54_T02_E225_actor_2_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T03_E225_actor_2_4",
      "operation": "M54_T03_E225_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M54_T03_E225_actor_2_5",
      "operation": "M54_T03_E225_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M54_T04_E229_actor_3_6",
      "operation": "M54_T04_E229_actor_3_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M54_T04_E229_actor_3_7",
      "operation": "M54_T04_E229_actor_3_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M54_T04_E229_actor_3_8",
      "operation": "M54_T04_E229_actor_3_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M54_T05_E228_actor_2_9",
      "operation": "M54_T05_E228_actor_2_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M54_T05_E228_actor_2_10",
      "operation": "M54_T05_E228_actor_2_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M54_T06_E228_actor_1_11",
      "operation": "M54_T06_E228_actor_1_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T06_E228_actor_1_12",
      "operation": "M54_T06_E228_actor_1_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T07_E224_actor_1_13",
      "operation": "M54_T07_E224_actor_1_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T07_E224_actor_1_14",
      "operation": "M54_T07_E224_actor_1_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T08_E224_actor_1_15",
      "operation": "M54_T08_E224_actor_1_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T08_E224_actor_1_16",
      "operation": "M54_T08_E224_actor_1_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T08_E224_actor_1_17",
      "operation": "M54_T08_E224_actor_1_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T08_E224_actor_1_18",
      "operation": "M54_T08_E224_actor_1_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T09_E237_actor_4_19",
      "operation": "M54_T09_E237_actor_4_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E237",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E237"
      ]
    },
    {
      "id": "M54_T10_E238_actor_4_20",
      "operation": "M54_T10_E238_actor_4_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E238",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M54_T11_E228_actor_5_21",
      "operation": "M54_T11_E228_actor_5_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T12_E224_actor_1_22",
      "operation": "M54_T12_E224_actor_1_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T13_E224_actor_1_23",
      "operation": "M54_T13_E224_actor_1_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T14_E238_actor_4_24",
      "operation": "M54_T14_E238_actor_4_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E238",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M54_T15_E225_actor_4_25",
      "operation": "M54_T15_E225_actor_4_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E239"
      ]
    },
    {
      "id": "M54_T15_E239_actor_4_26",
      "operation": "M54_T15_E239_actor_4_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E239",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E239"
      ]
    },
    {
      "id": "M54_T16_E228_actor_1_27",
      "operation": "M54_T16_E228_actor_1_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T17_E443_actor_7_28",
      "operation": "M54_T17_E443_actor_7_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_7_29",
      "operation": "M54_T17_E443_actor_7_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_7_30",
      "operation": "M54_T17_E443_actor_7_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_7_31",
      "operation": "M54_T17_E443_actor_7_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_4_32",
      "operation": "M54_T17_E443_actor_4_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_4_33",
      "operation": "M54_T17_E443_actor_4_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_4_34",
      "operation": "M54_T17_E443_actor_4_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T17_E443_actor_4_35",
      "operation": "M54_T17_E443_actor_4_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E443",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E443"
      ]
    },
    {
      "id": "M54_T18_E225_actor_2_36",
      "operation": "M54_T18_E225_actor_2_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_37",
      "operation": "M54_T18_E225_actor_2_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_38",
      "operation": "M54_T18_E225_actor_2_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_39",
      "operation": "M54_T18_E225_actor_2_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_40",
      "operation": "M54_T18_E225_actor_2_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_41",
      "operation": "M54_T18_E225_actor_2_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_42",
      "operation": "M54_T18_E225_actor_2_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_43",
      "operation": "M54_T18_E225_actor_2_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T18_E225_actor_2_44",
      "operation": "M54_T18_E225_actor_2_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M54_T19_E237_actor_4_45",
      "operation": "M54_T19_E237_actor_4_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E237",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M54_T20_E238_actor_4_46",
      "operation": "M54_T20_E238_actor_4_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E238",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M54_T21_E228_actor_1_47",
      "operation": "M54_T21_E228_actor_1_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M54_T21_E228_actor_1_48",
      "operation": "M54_T21_E228_actor_1_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M54_T21_E228_actor_1_49",
      "operation": "M54_T21_E228_actor_1_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M54-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M54_T01_E224_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T01_E224_actor_1_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T02_E225_actor_2_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T02_E225_actor_2_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T03_E225_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T03_E225_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T04_E229_actor_3_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T04_E229_actor_3_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T04_E229_actor_3_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T05_E228_actor_2_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T05_E228_actor_2_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T06_E228_actor_1_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T06_E228_actor_1_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T07_E224_actor_1_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T07_E224_actor_1_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T08_E224_actor_1_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T08_E224_actor_1_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T08_E224_actor_1_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T08_E224_actor_1_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T09_E237_actor_4_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T10_E238_actor_4_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T11_E228_actor_5_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T12_E224_actor_1_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T13_E224_actor_1_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T14_E238_actor_4_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T15_E225_actor_4_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T15_E239_actor_4_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T16_E228_actor_1_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_7_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_7_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_7_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_7_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_4_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_4_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_4_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T17_E443_actor_4_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T18_E225_actor_2_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T19_E237_actor_4_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T20_E238_actor_4_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T21_E228_actor_1_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T21_E228_actor_1_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M54_T21_E228_actor_1_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M54-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": []
}
---
# M54. Incremental source cursor

New SPEC for SWM-1564. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board source layer. **Subject:** one source stream and canonical scope (for example GitHub changes of one repository, Linear structured review comments of one namespace, one Relay stream), row in `source_cursors`. **Spec home:** `ix-board/spec/machines/source-cursor/`. **Initial:** Uninitialized. **Terminal:** none; continuous.

```mermaid
stateDiagram-v2
    [*] --> Uninitialized
    Uninitialized --> Bootstrapping: E224
    Bootstrapping --> Bootstrapping: E225 more
    Bootstrapping --> Validating: E225 last
    Bootstrapping --> Partial: E229 or E228 gap
    Bootstrapping --> Interrupted: E228
    Committed --> Reading: E224
    Reading --> Reading: E225 more
    Reading --> Validating: E225 last
    Reading --> Partial: E229 or E228 gap
    Reading --> Interrupted: E228
    Partial --> Reading: E224 continuation
    Partial --> Bootstrapping: E224 continuation
    Validating --> Committed: E237
    Validating --> Repairing: E238
    Interrupted --> Reading: E224
    Interrupted --> Bootstrapping: E224
    Interrupted --> Repairing: E238
    Committed --> Repairing: E224 repair
    Repairing --> Committed: E239
    Repairing --> Partial: E229
    Repairing --> Invalidated: E443
    Committed --> Invalidated: E443
    Invalidated --> Bootstrapping: E224
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M54-T01 | Uninitialized, Invalidated | E224 `source.fetch_started` | Source adapter | budget for a bounded bootstrap page | Bootstrapping | Read the required population in bounded pages; store pending continuation | none |
| M54-T02 | Bootstrapping, Reading | E225 `source.page_received` | Provider adapter | continuation present, G54.1 | same state | Upsert by exact entity key plus immutable provider fact/version identity; retain dated versions and stable downstream identity; continuation stores the same version cut | none |
| M54-T03 | Bootstrapping, Reading | E225 | Provider adapter | no continuation | Validating | none | none |
| M54-T04 | Bootstrapping, Reading, Repairing | E229 `source.deferred` | Budget controller | page ceiling for this run reached | Partial | Keep continuation; watermark unchanged | E229 |
| M54-T05 | Bootstrapping, Reading | E228 `source.failed` (category `gap`: repeated or missing cursor, page bound) | Provider adapter | none | Partial | Drop the bad continuation; watermark unchanged | E238 |
| M54-T06 | Bootstrapping, Reading | E228 (transport, deadline, authentication) | Source adapter | none | Interrupted | Watermark unchanged; rows already stored stay (deduplicated by ID) | none |
| M54-T07 | Partial | E224 | Source adapter | continuation still valid | Bootstrapping if no watermark exists, else Reading | Resume from the continuation | none |
| M54-T08 | Partial, Interrupted | E224 | Source adapter | continuation absent or rejected by the provider | Bootstrapping if no watermark exists, else Reading | Restart from the last committed watermark minus overlap | none |
| M54-T09 | Validating | E237 `source.cursor_committed` | Ingestion controller | G54.2, G54.3 | Committed | One transaction: advance watermark to the completed observation's bound (not the command's finish time), record coverage | E237 |
| M54-T10 | Validating | E238 `source.gap_detected` | Ingestion controller | G54.2 false (ordering broken, overlap did not meet the previous interval, identity unstable) | Repairing | Watermark unchanged; name the missing interval | E238 |
| M54-T11 | Validating | E228 | Cache | transaction failed | Interrupted | Watermark unchanged | none |
| M54-T12 | Committed | E224 (purpose Observation) | Source adapter | a consumer needs coverage newer than the watermark | Reading | Read the update-ordered connection through the watermark with overlap (Linear delta overlap 60 s) | none |
| M54-T13 | Committed | E224 (purpose Repair) | Source adapter | a declared small scheduled repair batch is due | Repairing | Rotating revalidation in declared batches; never the full population in one run | none |
| M54-T14 | Interrupted | E238 | Ingestion controller | the interruption left an interval that the overlap cannot cover | Repairing | none | E238 |
| M54-T15 | Repairing | E225 then E239 `source.resumed` | Ingestion controller | repaired interval complete, G54.3 | Committed | Advance or confirm the watermark; record repaired coverage | E239 |
| M54-T16 | Repairing | E228 | Source adapter | none | Repairing | Keep the gap open; next repair batch retries | none |
| M54-T17 | Committed, Repairing, Partial, Interrupted | E443 `source.cursor_invalidated` | Cache migration or ingestion controller | namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed | Invalidated | Discard watermark and continuation; rows stay as dated history, not as current coverage | E443 |
| M54-T18 | any | E225 carrying a previously observed immutable fact/version | Provider adapter | Same source namespace, entity, provider fact/version discriminator and identical payload | unchanged | Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003 | none |
| M54-T19 | Committed | E237 repeated | Ingestion controller | same watermark | unchanged | none | none |

| M54-T20 | Validating | E238 unknown provider semantics | Ingestion controller | G54.3 unknown or false | Repairing | Retain previous watermark; open named coverage gap | E238 |
| M54-T21 | Bootstrapping, Reading, Repairing | E228 cancelled | Source adapter | run cancellation or interruption | Interrupted | Keep committed watermark and independently stored positive rows; discard unverified continuation | E228 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G54.1 | Remaining page permits and time in the run | `RunBudget` | Stop (T04) |
| G54.2 | Pages are consistently ordered, the overlap reaches the previous committed interval, and source identities are stable | Page contents and the stored cursor | Gap (T10) |
| G54.3 | The committed interval is completely covered, including closed, merged, edited and deleted records where the provider reports them | Validator; provider contract tests | Do not advance |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Overlap window per stream | M54 | none; it is a parameter of the read |
| Repair rotation schedule | M57 cadence | E244, which leads to T13 |
| Clock-skew allowance | M54 | none; widens the overlap |

## Behavioral invariants

1. A failed page leaves the successful watermark unchanged.
2. The watermark advances from a completed observation only.
3. Continuation is stored separately from the watermark.
4. Resume deduplicates immutable facts, never entity IDs alone. A changed revision of the same comment/PR produces a distinct downstream fact. Upsert, continuation and downstream identity use the same (namespace, entity, immutable provider version/fact discriminator); conflicting payload at that identity is quarantined. Older verified revisions remain history and cannot replace a newer current entity projection; unknown revision ordering blocks authoritative advancement.
5. Where the provider cannot report edits, deletions or records that stop matching a filter, authoritative absence is never concluded from the cursor; a fresh targeted read is required (T1 6.3).
6. Bootstrap and repair advance through a persistent, bounded, fair continuation; the same evidence is not deferred forever.

## GitHub Repo coverage

M54 alone issues E239 for the repaired source stream and interval under T15 and G54.3. Its proof covers that stream’s original missing facets.

Under FR-088-AC-32, a verified operator disposition for a legacy Repo marker lacking both original scope and repair receipt can precede a new prospective cut. Establish its own scope, identity, lower bound and observations strictly after the recorded action. Apply the full provider coverage and commit gates. Never derive a watermark from the disposition, adopt the missing interval into the new cut or issue E239 for the legacy marker. Preserve every scoped repair obligation.

For factory ingest, list and probe calls, timeline, checks and statuses, mergeability and push reads across all repositories share the same absolute ten-second deadline through the bounded GitHub runner. Stop at expiry without renewing the budget. A bounded read can establish individual facts even when G54.2 or G54.3 remains unknown.

The ingestion controller durably records the original canonical program and scope revision, provider and credential namespace, immutable repository and pull identities, exact head and base, requested interval and observation bound. Track remaining work and evidence by facet at this cut, separately from the committed watermark. Reuse verified detail only where its identity and proof still apply. Resume unfinished work fairly. A changed binding invalidates reuse under T17 and preserves the original gap and dated history.

G54.3 requires evidence spanning the interval for pull membership and lifecycle (including closed unmerged pulls), timeline and draft changes, head and push history, checks and statuses, and mergeability changes. A mutable page number, end of list, PR update time or unchanged head cannot prove these histories. Revalidate independently changing facets. Missing identity, unstable pagination, truncated history or unsupported provider semantics leaves the affected coverage explicitly unknown. An adapter cannot commit a cursor. Without a qualified cut, retain only verified observations and a named gap.

## Existing code

| Code | Disposition |
|---|---|
| `linear.rs::fetch_workspace_delta` (60 s overlap) | Kept |
| `factory/ingest/repo.rs` bounded observations and `fleet/github/changes.rs` open and recent merged connections | Factory continuation requires the controller-owned cut above. Neither connection alone establishes coverage. |
| `fleet/github/changes.rs::pushes` (one conditional GET per PR head branch per run) | Changed: refreshed only when head or branch changes or a rule requires it |
| Ledger cursors and coverage markers in `fleet/live.rs`, `fleet/tick/pr.rs` | Kept; gaps isolated per stream |
| `team_metrics/history.rs`, `halt/wait_journal.rs` stream pages | Kept |

## Checks

- Reachable: Uninitialized initial; Bootstrapping T01; Validating T03; Committed T09; Reading T12; Partial T04; Interrupted T06; Repairing T10; Invalidated T17.
- Every state has an exit.
- T3 lists E224 to E230, E237 to E239. Used: E224, E225, E228, E229, E237, E238, E239. Not used: E226, E227 (the cursor's own validation ends in E237 or E238), E230 (replaced here by E443, because E230 is issued by a mutation adapter for one entity).
- New: E443.



## Authority dispositions

D084 is a declared provider qualification assumption, with complete conservative behavior here: G54.3 requires ordering/overlap, immutable fact identity and complete interval coverage for the exact queried population, including edits/deletes/filter exits only where the provider contract supplies them. Missing qualification makes only that absence or dependent interval-completion predicate unknown; keep its previous watermark and named gap. Independently observed positive records and a fresh immutable-ID read remain usable for their exact fact. Future implementation qualification must exercise changed records, deleted records, filter exit, repeated/missing cursors, overlap boundaries and out-of-order pages against the declared provider contract. This SPEC does not wait for or authorize that future test execution. The 60 s Linear delta overlap is sourced; an adapter needing another overlap/skew value must declare it before using that interval rule.

## Input and output closure

Catalogue events named in rows: E224, E225, E228, E229, E237, E238, E239, E443. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

Actors are the Actor cells. “Any” permits a refusal, exact duplicate receipt or inert late evidence only. It grants no new effect authority.

## Revision, cancellation and recovery contract

Every selected row evaluates against one immutable evidence cut, verifies its actor and required receipts, and commits against expected subject revision, event identity and claim generation atomically. Exactly matching duplicates return the recorded outcome with no new effect; differing content at one identity is conflict evidence. A stale/concurrent claimant is refused and reloads committed facts before bounded retry. Unknown mandatory evidence blocks the affected row, names the missing fact and its authority, and never becomes true because time passed.

Cancellation follows the named row and releases only proven unspent reservations. Dispatched work remains uncertain until reconciled. Restart reconstructs from committed journal, claims and receipts and uses the interruption rows; it cannot recreate an irreversible effect from a lost acknowledgement. No compensation deletes history.

Clock instance/domain/start/replacement/recovery bindings are normative in [EVIDENCE-CLOCKS](../contracts/EVIDENCE-CLOCKS.md); unknown binding blocks expiry and affected authority. Typed common_contract now binds ix://agent-ix/dev-team/FR-020 through the published operating_contract; its approved revision is still required before readiness.

Clock values are the sourced values above and in [EVIDENCE-OPERATIONS](../contracts/EVIDENCE-OPERATIONS.md). An unresolved parameter is not armed and blocks the row requiring it. Expiry produces only its named event and proves no unrelated external fact. Pending OWNER recommendations are not approved defaults.

## Neighboring contracts and process

```mermaid
flowchart LR
    Producer[Named producer] --> Cut[Immutable evidence cut]
    Cut --> Row[Guard and actor selection]
    Row --> Commit[Revision checked commit]
    Commit --> Receipt[Recorded receipt and next owner]
```

M50 transports source work; M51 owns cache generations; M52/M53 own admission/accounting; M54 owns interval coverage; M55 owns journal identity/replay; M56 owns immutable publication; M57 owns schedule claims; M68 owns duty acceptance. M31 alone owns protected provider effects, M32 divergence. M63/M64/M66 provide evidence and never infer process approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_key | String | 1..1 | |
| subject_revision | Integer | 1..1 | min: 0 |
| expected_revision | Integer | 1..1 | min: 0 |
| current_state | String | 1..1 | |
| entered_state_at | Timestamp | 1..1 | |
| evidence_cut | Timestamp | 1..1 | |
| model_revision | String | 1..1 | |
| authority_reference | String | 1..1 | |
| authority_binding | JsonObject | 1..1 | |
| selected_authority_slot | String | 1..1 | |
| authority_context | String | 1..1 | |
| authority_phase | String | 1..1 | |
| authority_binding_current | Boolean | 1..1 | |
| assignment_binding_current | Boolean | 1..1 | |
| autonomous_authority_current | Boolean | 1..1 | |
| source_stream | String | 0..1 |  |
| canonical_scope | String | 0..1 |  |
| committed_watermark | String | 0..1 |  |
| pending_continuation | String | 0..1 |  |
| provider_semantic_qualification | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| gap_interval | JsonObject | 0..1 |  |
| overlap_seconds | Integer | 0..1 | min: 0 |
| eligible_M54_T01 | Boolean | 1..1 | |
| eligible_M54_T02 | Boolean | 1..1 | |
| eligible_M54_T03 | Boolean | 1..1 | |
| eligible_M54_T04 | Boolean | 1..1 | |
| eligible_M54_T05 | Boolean | 1..1 | |
| eligible_M54_T06 | Boolean | 1..1 | |
| eligible_M54_T07 | Boolean | 1..1 | |
| eligible_M54_T08 | Boolean | 1..1 | |
| eligible_M54_T09 | Boolean | 1..1 | |
| eligible_M54_T10 | Boolean | 1..1 | |
| eligible_M54_T11 | Boolean | 1..1 | |
| eligible_M54_T12 | Boolean | 1..1 | |
| eligible_M54_T13 | Boolean | 1..1 | |
| eligible_M54_T14 | Boolean | 1..1 | |
| eligible_M54_T15 | Boolean | 1..1 | |
| eligible_M54_T16 | Boolean | 1..1 | |
| eligible_M54_T17 | Boolean | 1..1 | |
| eligible_M54_T18 | Boolean | 1..1 | |
| eligible_M54_T19 | Boolean | 1..1 | |
| eligible_M54_T20 | Boolean | 1..1 | |
| eligible_M54_T21 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M54_T01_E224_actor_1_0

Binding M54_T01_E224_actor_1_0 additionally requires the exact authenticated actor/event and source row M54_T01. eligible_M54_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T01 = true and self.current_state = "Uninitialized" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T01_E224_actor_1_1

Binding M54_T01_E224_actor_1_1 additionally requires the exact authenticated actor/event and source row M54_T01. eligible_M54_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T01 = true and self.current_state = "Invalidated" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T02_E225_actor_2_2

Binding M54_T02_E225_actor_2_2 additionally requires the exact authenticated actor/event and source row M54_T02. eligible_M54_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T02 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T02_E225_actor_2_3

Binding M54_T02_E225_actor_2_3 additionally requires the exact authenticated actor/event and source row M54_T02. eligible_M54_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T02 = true and self.current_state = "Reading" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T03_E225_actor_2_4

Binding M54_T03_E225_actor_2_4 additionally requires the exact authenticated actor/event and source row M54_T03. eligible_M54_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T03 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T03_E225_actor_2_5

Binding M54_T03_E225_actor_2_5 additionally requires the exact authenticated actor/event and source row M54_T03. eligible_M54_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T03 = true and self.current_state = "Reading" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T04_E229_actor_3_6

Binding M54_T04_E229_actor_3_6 additionally requires the exact authenticated actor/event and source row M54_T04. eligible_M54_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T04 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T04_E229_actor_3_7

Binding M54_T04_E229_actor_3_7 additionally requires the exact authenticated actor/event and source row M54_T04. eligible_M54_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T04 = true and self.current_state = "Reading" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T04_E229_actor_3_8

Binding M54_T04_E229_actor_3_8 additionally requires the exact authenticated actor/event and source row M54_T04. eligible_M54_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T04 = true and self.current_state = "Repairing" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T05_E228_actor_2_9

Binding M54_T05_E228_actor_2_9 additionally requires the exact authenticated actor/event and source row M54_T05. eligible_M54_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T05 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T05_E228_actor_2_10

Binding M54_T05_E228_actor_2_10 additionally requires the exact authenticated actor/event and source row M54_T05. eligible_M54_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T05 = true and self.current_state = "Reading" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T06_E228_actor_1_11

Binding M54_T06_E228_actor_1_11 additionally requires the exact authenticated actor/event and source row M54_T06. eligible_M54_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T06 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T06_E228_actor_1_12

Binding M54_T06_E228_actor_1_12 additionally requires the exact authenticated actor/event and source row M54_T06. eligible_M54_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T06 = true and self.current_state = "Reading" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T07_E224_actor_1_13

Binding M54_T07_E224_actor_1_13 additionally requires the exact authenticated actor/event and source row M54_T07. eligible_M54_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T07 = true and self.current_state = "Partial" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T07_E224_actor_1_14

Binding M54_T07_E224_actor_1_14 additionally requires the exact authenticated actor/event and source row M54_T07. eligible_M54_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T07 = true and self.current_state = "Partial" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T08_E224_actor_1_15

Binding M54_T08_E224_actor_1_15 additionally requires the exact authenticated actor/event and source row M54_T08. eligible_M54_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T08 = true and self.current_state = "Partial" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T08_E224_actor_1_16

Binding M54_T08_E224_actor_1_16 additionally requires the exact authenticated actor/event and source row M54_T08. eligible_M54_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T08 = true and self.current_state = "Partial" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T08_E224_actor_1_17

Binding M54_T08_E224_actor_1_17 additionally requires the exact authenticated actor/event and source row M54_T08. eligible_M54_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T08 = true and self.current_state = "Interrupted" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T08_E224_actor_1_18

Binding M54_T08_E224_actor_1_18 additionally requires the exact authenticated actor/event and source row M54_T08. eligible_M54_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T08 = true and self.current_state = "Interrupted" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T09_E237_actor_4_19

Binding M54_T09_E237_actor_4_19 additionally requires the exact authenticated actor/event and source row M54_T09. eligible_M54_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T09 = true and self.current_state = "Validating" and self.resolved_target = "Committed" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T10_E238_actor_4_20

Binding M54_T10_E238_actor_4_20 additionally requires the exact authenticated actor/event and source row M54_T10. eligible_M54_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T10 = true and self.current_state = "Validating" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T11_E228_actor_5_21

Binding M54_T11_E228_actor_5_21 additionally requires the exact authenticated actor/event and source row M54_T11. eligible_M54_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T11 = true and self.current_state = "Validating" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T12_E224_actor_1_22

Binding M54_T12_E224_actor_1_22 additionally requires the exact authenticated actor/event and source row M54_T12. eligible_M54_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T12 = true and self.current_state = "Committed" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T13_E224_actor_1_23

Binding M54_T13_E224_actor_1_23 additionally requires the exact authenticated actor/event and source row M54_T13. eligible_M54_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T13 = true and self.current_state = "Committed" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T14_E238_actor_4_24

Binding M54_T14_E238_actor_4_24 additionally requires the exact authenticated actor/event and source row M54_T14. eligible_M54_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T14 = true and self.current_state = "Interrupted" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T15_E225_actor_4_25

Binding M54_T15_E225_actor_4_25 additionally requires the exact authenticated actor/event and source row M54_T15. eligible_M54_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T15 = true and self.current_state = "Repairing" and self.resolved_target = "Committed" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T15_E239_actor_4_26

Binding M54_T15_E239_actor_4_26 additionally requires the exact authenticated actor/event and source row M54_T15. eligible_M54_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T15 = true and self.current_state = "Repairing" and self.resolved_target = "Committed" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T16_E228_actor_1_27

Binding M54_T16_E228_actor_1_27 additionally requires the exact authenticated actor/event and source row M54_T16. eligible_M54_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T16 = true and self.current_state = "Repairing" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_7_28

Binding M54_T17_E443_actor_7_28 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Partial" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_7_29

Binding M54_T17_E443_actor_7_29 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Interrupted" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_7_30

Binding M54_T17_E443_actor_7_30 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Committed" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_7_31

Binding M54_T17_E443_actor_7_31 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Repairing" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_4_32

Binding M54_T17_E443_actor_4_32 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Partial" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_4_33

Binding M54_T17_E443_actor_4_33 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Interrupted" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_4_34

Binding M54_T17_E443_actor_4_34 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Committed" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T17_E443_actor_4_35

Binding M54_T17_E443_actor_4_35 additionally requires the exact authenticated actor/event and source row M54_T17. eligible_M54_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T17 = true and self.current_state = "Repairing" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_36

Binding M54_T18_E225_actor_2_36 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Uninitialized" and self.resolved_target = "Uninitialized" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_37

Binding M54_T18_E225_actor_2_37 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Bootstrapping" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_38

Binding M54_T18_E225_actor_2_38 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Validating" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_39

Binding M54_T18_E225_actor_2_39 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_40

Binding M54_T18_E225_actor_2_40 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Interrupted" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_41

Binding M54_T18_E225_actor_2_41 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Committed" and self.resolved_target = "Committed" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_42

Binding M54_T18_E225_actor_2_42 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Reading" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_43

Binding M54_T18_E225_actor_2_43 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Repairing" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T18_E225_actor_2_44

Binding M54_T18_E225_actor_2_44 additionally requires the exact authenticated actor/event and source row M54_T18. eligible_M54_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T18 = true and self.current_state = "Invalidated" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T19_E237_actor_4_45

Binding M54_T19_E237_actor_4_45 additionally requires the exact authenticated actor/event and source row M54_T19. eligible_M54_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T19 = true and self.current_state = "Committed" and self.resolved_target = "Committed" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T20_E238_actor_4_46

Binding M54_T20_E238_actor_4_46 additionally requires the exact authenticated actor/event and source row M54_T20. eligible_M54_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T20 = true and self.current_state = "Validating" and self.resolved_target = "Repairing" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T21_E228_actor_1_47

Binding M54_T21_E228_actor_1_47 additionally requires the exact authenticated actor/event and source row M54_T21. eligible_M54_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T21 = true and self.current_state = "Bootstrapping" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T21_E228_actor_1_48

Binding M54_T21_E228_actor_1_48 additionally requires the exact authenticated actor/event and source row M54_T21. eligible_M54_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T21 = true and self.current_state = "Reading" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

### Qualified_M54_T21_E228_actor_1_49

Binding M54_T21_E228_actor_1_49 additionally requires the exact authenticated actor/event and source row M54_T21. eligible_M54_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M54_T21 = true and self.current_state = "Repairing" and self.resolved_target = "Interrupted" and self.expected_revision = self.subject_revision
```

## Operations

### M54_T01_E224_actor_1_0

Source row M54-T01; event E224; actor Source adapter. Full guard: budget for a bounded bootstrap page. Effects: Read the required population in bounded pages; store pending continuation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T01_E224_actor_1_0

### M54_T01_E224_actor_1_1

Source row M54-T01; event E224; actor Source adapter. Full guard: budget for a bounded bootstrap page. Effects: Read the required population in bounded pages; store pending continuation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T01_E224_actor_1_1

### M54_T02_E225_actor_2_2

Source row M54-T02; event E225; actor Provider adapter. Full guard: continuation present, G54.1. Effects: Upsert by exact entity key plus immutable provider fact/version identity; retain dated versions and stable downstream identity; continuation stores the same version cut. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T02_E225_actor_2_2

### M54_T02_E225_actor_2_3

Source row M54-T02; event E225; actor Provider adapter. Full guard: continuation present, G54.1. Effects: Upsert by exact entity key plus immutable provider fact/version identity; retain dated versions and stable downstream identity; continuation stores the same version cut. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T02_E225_actor_2_3

### M54_T03_E225_actor_2_4

Source row M54-T03; event E225; actor Provider adapter. Full guard: no continuation. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T03_E225_actor_2_4

### M54_T03_E225_actor_2_5

Source row M54-T03; event E225; actor Provider adapter. Full guard: no continuation. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T03_E225_actor_2_5

### M54_T04_E229_actor_3_6

Source row M54-T04; event E229; actor Budget controller. Full guard: page ceiling for this run reached. Effects: Keep continuation; watermark unchanged. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T04_E229_actor_3_6

### M54_T04_E229_actor_3_7

Source row M54-T04; event E229; actor Budget controller. Full guard: page ceiling for this run reached. Effects: Keep continuation; watermark unchanged. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T04_E229_actor_3_7

### M54_T04_E229_actor_3_8

Source row M54-T04; event E229; actor Budget controller. Full guard: page ceiling for this run reached. Effects: Keep continuation; watermark unchanged. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T04_E229_actor_3_8

### M54_T05_E228_actor_2_9

Source row M54-T05; event E228; actor Provider adapter. Full guard: none. Effects: Drop the bad continuation; watermark unchanged. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T05_E228_actor_2_9

### M54_T05_E228_actor_2_10

Source row M54-T05; event E228; actor Provider adapter. Full guard: none. Effects: Drop the bad continuation; watermark unchanged. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T05_E228_actor_2_10

### M54_T06_E228_actor_1_11

Source row M54-T06; event E228; actor Source adapter. Full guard: none. Effects: Watermark unchanged; rows already stored stay (deduplicated by ID). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T06_E228_actor_1_11

### M54_T06_E228_actor_1_12

Source row M54-T06; event E228; actor Source adapter. Full guard: none. Effects: Watermark unchanged; rows already stored stay (deduplicated by ID). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T06_E228_actor_1_12

### M54_T07_E224_actor_1_13

Source row M54-T07; event E224; actor Source adapter. Full guard: continuation still valid. Effects: Resume from the continuation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T07_E224_actor_1_13

### M54_T07_E224_actor_1_14

Source row M54-T07; event E224; actor Source adapter. Full guard: continuation still valid. Effects: Resume from the continuation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T07_E224_actor_1_14

### M54_T08_E224_actor_1_15

Source row M54-T08; event E224; actor Source adapter. Full guard: continuation absent or rejected by the provider. Effects: Restart from the last committed watermark minus overlap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T08_E224_actor_1_15

### M54_T08_E224_actor_1_16

Source row M54-T08; event E224; actor Source adapter. Full guard: continuation absent or rejected by the provider. Effects: Restart from the last committed watermark minus overlap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T08_E224_actor_1_16

### M54_T08_E224_actor_1_17

Source row M54-T08; event E224; actor Source adapter. Full guard: continuation absent or rejected by the provider. Effects: Restart from the last committed watermark minus overlap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T08_E224_actor_1_17

### M54_T08_E224_actor_1_18

Source row M54-T08; event E224; actor Source adapter. Full guard: continuation absent or rejected by the provider. Effects: Restart from the last committed watermark minus overlap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T08_E224_actor_1_18

### M54_T09_E237_actor_4_19

Source row M54-T09; event E237; actor Ingestion controller. Full guard: G54.2, G54.3. Effects: One transaction: advance watermark to the completed observation's bound (not the command's finish time), record coverage. Emission: E237. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T09_E237_actor_4_19

### M54_T10_E238_actor_4_20

Source row M54-T10; event E238; actor Ingestion controller. Full guard: G54.2 false (ordering broken, overlap did not meet the previous interval, identity unstable). Effects: Watermark unchanged; name the missing interval. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T10_E238_actor_4_20

### M54_T11_E228_actor_5_21

Source row M54-T11; event E228; actor Cache. Full guard: transaction failed. Effects: Watermark unchanged. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T11_E228_actor_5_21

### M54_T12_E224_actor_1_22

Source row M54-T12; event E224; actor Source adapter. Full guard: a consumer needs coverage newer than the watermark. Effects: Read the update-ordered connection through the watermark with overlap (Linear delta overlap 60 s). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T12_E224_actor_1_22

### M54_T13_E224_actor_1_23

Source row M54-T13; event E224; actor Source adapter. Full guard: a declared small scheduled repair batch is due. Effects: Rotating revalidation in declared batches; never the full population in one run. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T13_E224_actor_1_23

### M54_T14_E238_actor_4_24

Source row M54-T14; event E238; actor Ingestion controller. Full guard: the interruption left an interval that the overlap cannot cover. Effects: none. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T14_E238_actor_4_24

### M54_T15_E225_actor_4_25

Source row M54-T15; event E225; actor Ingestion controller. Full guard: repaired interval complete, G54.3. Effects: Advance or confirm the watermark; record repaired coverage. Emission: E239. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T15_E225_actor_4_25

### M54_T15_E239_actor_4_26

Source row M54-T15; event E239; actor Ingestion controller. Full guard: repaired interval complete, G54.3. Effects: Advance or confirm the watermark; record repaired coverage. Emission: E239. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T15_E239_actor_4_26

### M54_T16_E228_actor_1_27

Source row M54-T16; event E228; actor Source adapter. Full guard: none. Effects: Keep the gap open; next repair batch retries. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T16_E228_actor_1_27

### M54_T17_E443_actor_7_28

Source row M54-T17; event E443; actor Cache migration. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_7_28

### M54_T17_E443_actor_7_29

Source row M54-T17; event E443; actor Cache migration. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_7_29

### M54_T17_E443_actor_7_30

Source row M54-T17; event E443; actor Cache migration. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_7_30

### M54_T17_E443_actor_7_31

Source row M54-T17; event E443; actor Cache migration. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_7_31

### M54_T17_E443_actor_4_32

Source row M54-T17; event E443; actor Ingestion controller. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_4_32

### M54_T17_E443_actor_4_33

Source row M54-T17; event E443; actor Ingestion controller. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_4_33

### M54_T17_E443_actor_4_34

Source row M54-T17; event E443; actor Ingestion controller. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_4_34

### M54_T17_E443_actor_4_35

Source row M54-T17; event E443; actor Ingestion controller. Full guard: namespace, credential, schema or canonical scope changed; access removed; repository archived; provider cannot supply the ordering the cursor assumed. Effects: Discard watermark and continuation; rows stay as dated history, not as current coverage. Emission: E443. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T17_E443_actor_4_35

### M54_T18_E225_actor_2_36

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_36

### M54_T18_E225_actor_2_37

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_37

### M54_T18_E225_actor_2_38

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_38

### M54_T18_E225_actor_2_39

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_39

### M54_T18_E225_actor_2_40

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_40

### M54_T18_E225_actor_2_41

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_41

### M54_T18_E225_actor_2_42

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_42

### M54_T18_E225_actor_2_43

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_43

### M54_T18_E225_actor_2_44

Source row M54-T18; event E225; actor Provider adapter. Full guard: Same source namespace, entity, provider fact/version discriminator and identical payload. Effects: Exact fact replay only: return stored disposition, no second downstream event. Same entity with a new revision is a new fact; conflicting content at one fact identity is E003. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T18_E225_actor_2_44

### M54_T19_E237_actor_4_45

Source row M54-T19; event E237; actor Ingestion controller. Full guard: same watermark. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T19_E237_actor_4_45

### M54_T20_E238_actor_4_46

Source row M54-T20; event E238; actor Ingestion controller. Full guard: G54.3 unknown or false. Effects: Retain previous watermark; open named coverage gap. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T20_E238_actor_4_46

### M54_T21_E228_actor_1_47

Source row M54-T21; event E228; actor Source adapter. Full guard: run cancellation or interruption. Effects: Keep committed watermark and independently stored positive rows; discard unverified continuation. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T21_E228_actor_1_47

### M54_T21_E228_actor_1_48

Source row M54-T21; event E228; actor Source adapter. Full guard: run cancellation or interruption. Effects: Keep committed watermark and independently stored positive rows; discard unverified continuation. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T21_E228_actor_1_48

### M54_T21_E228_actor_1_49

Source row M54-T21; event E228; actor Source adapter. Full guard: run cancellation or interruption. Effects: Keep committed watermark and independently stored positive rows; discard unverified continuation. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M54_T21_E228_actor_1_49

## States

| State | Description |
|---|---|
| Uninitialized | Initial. Meaning and obligations defined by Transition decisions. |
| Bootstrapping | Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Partial | Meaning and obligations defined by Transition decisions. |
| Interrupted | Meaning and obligations defined by Transition decisions. |
| Committed | Meaning and obligations defined by Transition decisions. |
| Reading | Meaning and obligations defined by Transition decisions. |
| Repairing | Meaning and obligations defined by Transition decisions. |
| Invalidated | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Uninitialized | Bootstrapping | M54_T01_E224_actor_1_0 | Qualified_M54_T01_E224_actor_1_0 | |
| Invalidated | Bootstrapping | M54_T01_E224_actor_1_1 | Qualified_M54_T01_E224_actor_1_1 | |
| Bootstrapping | Bootstrapping | M54_T02_E225_actor_2_2 | Qualified_M54_T02_E225_actor_2_2 | |
| Reading | Reading | M54_T02_E225_actor_2_3 | Qualified_M54_T02_E225_actor_2_3 | |
| Bootstrapping | Validating | M54_T03_E225_actor_2_4 | Qualified_M54_T03_E225_actor_2_4 | |
| Reading | Validating | M54_T03_E225_actor_2_5 | Qualified_M54_T03_E225_actor_2_5 | |
| Bootstrapping | Partial | M54_T04_E229_actor_3_6 | Qualified_M54_T04_E229_actor_3_6 | |
| Reading | Partial | M54_T04_E229_actor_3_7 | Qualified_M54_T04_E229_actor_3_7 | |
| Repairing | Partial | M54_T04_E229_actor_3_8 | Qualified_M54_T04_E229_actor_3_8 | |
| Bootstrapping | Partial | M54_T05_E228_actor_2_9 | Qualified_M54_T05_E228_actor_2_9 | |
| Reading | Partial | M54_T05_E228_actor_2_10 | Qualified_M54_T05_E228_actor_2_10 | |
| Bootstrapping | Interrupted | M54_T06_E228_actor_1_11 | Qualified_M54_T06_E228_actor_1_11 | |
| Reading | Interrupted | M54_T06_E228_actor_1_12 | Qualified_M54_T06_E228_actor_1_12 | |
| Partial | Bootstrapping | M54_T07_E224_actor_1_13 | Qualified_M54_T07_E224_actor_1_13 | |
| Partial | Reading | M54_T07_E224_actor_1_14 | Qualified_M54_T07_E224_actor_1_14 | |
| Partial | Bootstrapping | M54_T08_E224_actor_1_15 | Qualified_M54_T08_E224_actor_1_15 | |
| Partial | Reading | M54_T08_E224_actor_1_16 | Qualified_M54_T08_E224_actor_1_16 | |
| Interrupted | Bootstrapping | M54_T08_E224_actor_1_17 | Qualified_M54_T08_E224_actor_1_17 | |
| Interrupted | Reading | M54_T08_E224_actor_1_18 | Qualified_M54_T08_E224_actor_1_18 | |
| Validating | Committed | M54_T09_E237_actor_4_19 | Qualified_M54_T09_E237_actor_4_19 | |
| Validating | Repairing | M54_T10_E238_actor_4_20 | Qualified_M54_T10_E238_actor_4_20 | |
| Validating | Interrupted | M54_T11_E228_actor_5_21 | Qualified_M54_T11_E228_actor_5_21 | |
| Committed | Reading | M54_T12_E224_actor_1_22 | Qualified_M54_T12_E224_actor_1_22 | |
| Committed | Repairing | M54_T13_E224_actor_1_23 | Qualified_M54_T13_E224_actor_1_23 | |
| Interrupted | Repairing | M54_T14_E238_actor_4_24 | Qualified_M54_T14_E238_actor_4_24 | |
| Repairing | Committed | M54_T15_E225_actor_4_25 | Qualified_M54_T15_E225_actor_4_25 | |
| Repairing | Committed | M54_T15_E239_actor_4_26 | Qualified_M54_T15_E239_actor_4_26 | |
| Repairing | Repairing | M54_T16_E228_actor_1_27 | Qualified_M54_T16_E228_actor_1_27 | |
| Partial | Invalidated | M54_T17_E443_actor_7_28 | Qualified_M54_T17_E443_actor_7_28 | |
| Interrupted | Invalidated | M54_T17_E443_actor_7_29 | Qualified_M54_T17_E443_actor_7_29 | |
| Committed | Invalidated | M54_T17_E443_actor_7_30 | Qualified_M54_T17_E443_actor_7_30 | |
| Repairing | Invalidated | M54_T17_E443_actor_7_31 | Qualified_M54_T17_E443_actor_7_31 | |
| Partial | Invalidated | M54_T17_E443_actor_4_32 | Qualified_M54_T17_E443_actor_4_32 | |
| Interrupted | Invalidated | M54_T17_E443_actor_4_33 | Qualified_M54_T17_E443_actor_4_33 | |
| Committed | Invalidated | M54_T17_E443_actor_4_34 | Qualified_M54_T17_E443_actor_4_34 | |
| Repairing | Invalidated | M54_T17_E443_actor_4_35 | Qualified_M54_T17_E443_actor_4_35 | |
| Uninitialized | Uninitialized | M54_T18_E225_actor_2_36 | Qualified_M54_T18_E225_actor_2_36 | |
| Bootstrapping | Bootstrapping | M54_T18_E225_actor_2_37 | Qualified_M54_T18_E225_actor_2_37 | |
| Validating | Validating | M54_T18_E225_actor_2_38 | Qualified_M54_T18_E225_actor_2_38 | |
| Partial | Partial | M54_T18_E225_actor_2_39 | Qualified_M54_T18_E225_actor_2_39 | |
| Interrupted | Interrupted | M54_T18_E225_actor_2_40 | Qualified_M54_T18_E225_actor_2_40 | |
| Committed | Committed | M54_T18_E225_actor_2_41 | Qualified_M54_T18_E225_actor_2_41 | |
| Reading | Reading | M54_T18_E225_actor_2_42 | Qualified_M54_T18_E225_actor_2_42 | |
| Repairing | Repairing | M54_T18_E225_actor_2_43 | Qualified_M54_T18_E225_actor_2_43 | |
| Invalidated | Invalidated | M54_T18_E225_actor_2_44 | Qualified_M54_T18_E225_actor_2_44 | |
| Committed | Committed | M54_T19_E237_actor_4_45 | Qualified_M54_T19_E237_actor_4_45 | |
| Validating | Repairing | M54_T20_E238_actor_4_46 | Qualified_M54_T20_E238_actor_4_46 | |
| Bootstrapping | Interrupted | M54_T21_E228_actor_1_47 | Qualified_M54_T21_E228_actor_1_47 | |
| Reading | Interrupted | M54_T21_E228_actor_1_48 | Qualified_M54_T21_E228_actor_1_48 | |
| Repairing | Interrupted | M54_T21_E228_actor_1_49 | Qualified_M54_T21_E228_actor_1_49 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082/D083/D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 21 source decision rows, 9 states and 50 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Source adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Provider adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Budget controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Ingestion controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Cache; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Cache migration; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
