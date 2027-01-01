---
id: M56
title: "Observation publication"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E056
  - type: consumes
    target: ix://agent-ix/ix-board/E057
  - type: consumes
    target: ix://agent-ix/ix-board/E058
  - type: consumes
    target: ix://agent-ix/ix-board/E059
  - type: consumes
    target: ix://agent-ix/ix-board/E223
  - type: consumes
    target: ix://agent-ix/ix-board/E224
  - type: consumes
    target: ix://agent-ix/ix-board/E225
  - type: consumes
    target: ix://agent-ix/ix-board/E226
  - type: consumes
    target: ix://agent-ix/ix-board/E227
  - type: consumes
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E229
  - type: consumes
    target: ix://agent-ix/ix-board/E230
  - type: consumes
    target: ix://agent-ix/ix-board/E240
  - type: consumes
    target: ix://agent-ix/ix-board/E242
  - type: consumes
    target: ix://agent-ix/ix-board/E446
  - type: consumes
    target: ix://agent-ix/ix-board/E447
  - type: consumes
    target: ix://agent-ix/ix-board/M56-internal
  - type: raises
    target: ix://agent-ix/ix-board/E058
  - type: raises
    target: ix://agent-ix/ix-board/E059
  - type: raises
    target: ix://agent-ix/ix-board/E222
  - type: raises
    target: ix://agent-ix/ix-board/E242
  - type: raises
    target: ix://agent-ix/ix-board/E446
  - type: raises
    target: ix://agent-ix/ix-board/E447
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M56-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Open",
  "terminal_states": [
    "Published",
    "OlderThanCurrent",
    "Failed"
  ],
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
      "id": "actor_6",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_7",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_8",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_9",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_10",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_11",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M56_T01_E056_actor_1_0",
      "operation": "M56_T01_E056_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T01_E056_actor_2_1",
      "operation": "M56_T01_E056_actor_2_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T01_E056_actor_3_2",
      "operation": "M56_T01_E056_actor_3_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_1_3",
      "operation": "M56_T02_E056_actor_1_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_1_4",
      "operation": "M56_T02_E056_actor_1_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_2_5",
      "operation": "M56_T02_E056_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_2_6",
      "operation": "M56_T02_E056_actor_2_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_3_7",
      "operation": "M56_T02_E056_actor_3_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T02_E056_actor_3_8",
      "operation": "M56_T02_E056_actor_3_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T03_E057_actor_4_9",
      "operation": "M56_T03_E057_actor_4_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E057",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E222"
      ]
    },
    {
      "id": "M56_T04_E223_actor_5_10",
      "operation": "M56_T04_E223_actor_5_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E224_actor_5_11",
      "operation": "M56_T04_E224_actor_5_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E225_actor_5_12",
      "operation": "M56_T04_E225_actor_5_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E226_actor_5_13",
      "operation": "M56_T04_E226_actor_5_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E227_actor_5_14",
      "operation": "M56_T04_E227_actor_5_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E228_actor_5_15",
      "operation": "M56_T04_E228_actor_5_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T04_E229_actor_5_16",
      "operation": "M56_T04_E229_actor_5_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T05_E058_actor_4_17",
      "operation": "M56_T05_E058_actor_4_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E058",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E058"
      ]
    },
    {
      "id": "M56_T06_E240_actor_6_18",
      "operation": "M56_T06_E240_actor_6_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T06_E230_actor_7_21",
      "operation": "M56_T06_E230_actor_7_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T07_E059_actor_8_22",
      "operation": "M56_T07_E059_actor_8_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E059",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E059"
      ]
    },
    {
      "id": "M56_T08_E446_actor_9_23",
      "operation": "M56_T08_E446_actor_9_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E446",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E446"
      ]
    },
    {
      "id": "M56_T09_E242_actor_9_24",
      "operation": "M56_T09_E242_actor_9_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E242"
      ]
    },
    {
      "id": "M56_T10_E242_actor_9_25",
      "operation": "M56_T10_E242_actor_9_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E242"
      ]
    },
    {
      "id": "M56_T11_E447_actor_10_26",
      "operation": "M56_T11_E447_actor_10_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E447",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T11_E447_actor_10_27",
      "operation": "M56_T11_E447_actor_10_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E447",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T11_E447_actor_10_28",
      "operation": "M56_T11_E447_actor_10_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E447",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T12_E447_actor_9_29",
      "operation": "M56_T12_E447_actor_9_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E447",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T13_E056_actor_11_30",
      "operation": "M56_T13_E056_actor_11_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T13_E056_actor_11_31",
      "operation": "M56_T13_E056_actor_11_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T13_E056_actor_11_32",
      "operation": "M56_T13_E056_actor_11_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E056",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T14_M56_internal_actor_10_33",
      "operation": "M56_T14_M56_internal_actor_10_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M56-internal",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T14_M56_internal_actor_10_34",
      "operation": "M56_T14_M56_internal_actor_10_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M56-internal",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T15_E447_actor_10_35",
      "operation": "M56_T15_E447_actor_10_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E447",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E447"
      ]
    },
    {
      "id": "M56_T16_E242_actor_9_36",
      "operation": "M56_T16_E242_actor_9_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_37",
      "operation": "M56_T16_E242_actor_9_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_38",
      "operation": "M56_T16_E242_actor_9_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_39",
      "operation": "M56_T16_E242_actor_9_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_40",
      "operation": "M56_T16_E242_actor_9_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_41",
      "operation": "M56_T16_E242_actor_9_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_42",
      "operation": "M56_T16_E242_actor_9_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M56_T16_E242_actor_9_43",
      "operation": "M56_T16_E242_actor_9_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E242",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M56-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M56_T01_E056_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T01_E056_actor_2_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T01_E056_actor_3_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_1_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_1_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_2_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_3_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T02_E056_actor_3_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T03_E057_actor_4_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E223_actor_5_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E224_actor_5_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E225_actor_5_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E226_actor_5_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E227_actor_5_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E228_actor_5_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T04_E229_actor_5_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T05_E058_actor_4_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T06_E240_actor_6_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T06_E230_actor_7_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T07_E059_actor_8_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T08_E446_actor_9_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T09_E242_actor_9_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T10_E242_actor_9_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T11_E447_actor_10_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T11_E447_actor_10_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T11_E447_actor_10_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T12_E447_actor_9_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T13_E056_actor_11_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T13_E056_actor_11_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T13_E056_actor_11_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T14_M56_internal_actor_10_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T14_M56_internal_actor_10_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T15_E447_actor_10_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M56_T16_E242_actor_9_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M56-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "observation",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E056",
      "expires_as": "ix://agent-ix/ix-board/E447",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E242",
        "ix://agent-ix/ix-board/E447"
      ]
    }
  ]
}
---
# M56. Observation publication

New SPEC for SWM-1566. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board observation store. **Subject:** one immutable check or shared observation, identified by observation ID (identity 28). **Spec home:** `ix-board/spec/machines/observation-publication/`. **Initial:** Open. **Terminal:** Published, OlderThanCurrent, Failed.

This is the storage side of M08: M08 decides the verdict, M56 decides what is recorded and which observation owns the "current" slot.

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Collecting: E057
    Open --> Failed: E447
    Collecting --> Sealed: E058
    Collecting --> Failed: E447
    Sealed --> Evaluated: E059
    Sealed --> Failed: E447
    Evaluated --> Returned: E446
    Returned --> Published: E242 published
    Returned --> OlderThanCurrent: E242 older
    Returned --> Failed: E447
    Published --> [*]
    OlderThanCurrent --> [*]
    Failed --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M56-T01 | (none) | E056 `check.requested` | Observation-request capability profile, authenticated Stop hook or Board cadence scheduler | qualified observation-request grant or exact native hook/scheduler authority; no compatible observation is Open or Collecting | Open | Allocate observation ID; record requester, program revision, deadline | none |
| M56-T02 | Open, Collecting | E056 from another caller | same | G56.1 | unchanged | The caller joins and will receive the same result (T08) | none |
| M56-T03 | Open | E057 `check.observation_started` | Board collector | run budget granted | Collecting | Start M50 readings under one `RunContext` | E222 per reading |
| M56-T04 | Collecting | E223 to E229 from its M50 readings | Source layer | none | Collecting | Attach each `Reading` with its coverage; a failed reading is attached as a named gap | none |
| M56-T05 | Collecting | E058 `check.observation_sealed` | Board collector | G56.2 | Sealed | Freeze the evidence cut; the record is immutable from here | E058 |
| M56-T06 | Collecting | E240, E230 arriving after the cut time | Journal (E240) or cache (E230) | exact event-to-producer binding | Collecting | Not included; they belong to the next observation | none |
| M56-T07 | Sealed | E059 `check.evaluated` | Board evaluator (M08) | evaluated against the sealed cut only | Evaluated | Store verdict, reasons, actions, holds, lowest unfinished layer | E059 |
| M56-T08 | Evaluated | E446 `observation.returned` | Observation store | none | Returned | Return the result to the requester and every joined caller | E446 |
| M56-T09 | Returned | E242 `observation.publication_decided` | Observation store | G56.3 (no observation with a later cut owns the current slot) | Published | One transaction: write the observation and move the "current" pointer | E242 (published) |
| M56-T10 | Returned | E242 | Observation store | G56.3 false | OlderThanCurrent | Write the observation as history; the current pointer does not move; the result stays valid for its requester | E242 (older) |
| M56-T11 | Open, Collecting, Sealed | E447 `observation.failed` | Observation supervisor | G56.4 false (deadline, including supervision and publication reserve, passed) | Failed | Reap collectors; record what was collected and the cause; no verdict | E447 |
| M56-T12 | Returned | E447 | Observation store | store write failed | Failed | The caller has its result; nothing is published; the current pointer is untouched | E447 |
| M56-T13 | any terminal | E056 naming the same observation ID | Authenticated original event producer | duplicate | unchanged | Return the stored record | none |
| M56-T14 | Open, Collecting | requester process ended | Observation supervisor | no joined caller remains | Failed | as T11 | E447 |

A source that is unavailable for the whole program is not Failed: the observation seals with that gap and M08 returns UNKNOWN (T3 7.5).

| M56-T15 | Evaluated | E447 interrupted | Observation supervisor | no return/publication receipt committed | Failed | Preserve sealed evidence as history; retry return/publication only via recorded recovery; never reseal with new readings | E447 |
| M56-T16 | any | E242 duplicate or stale | Observation store | decision identity repeated or expected pointer revision differs | unchanged | Exact duplicate returns receipt; stale revision refuses pointer movement and retains history | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G56.1 | The request has the same program and revision, the same kind of check, and a deadline the running observation can meet | Request and the open observation's header | Not compatible: T01 opens a separate observation |
| G56.2 | Every declared reading has ended (Fresh, Stale or Unavailable with a cause) and every roster lane has a row | Attached readings; T2 observation contract | Do not seal; continue until the deadline, then T11 |
| G56.3 | The current pointer's evidence cut is not later than this observation's cut | Store, inside the publishing transaction | Do not move the pointer |
| G56.4 | Time remains within the command's ceiling (coordinator check 30 s including supervision and publication) | `RunContext` | Treat as passed |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Observation deadline (T3 8.1: coordinator check 30 s; fleet tick 45 s with a 5 s commit reserve; plan controller and flow check 30 s) | `RunContext` of the observation | E447 |

## Behavioral invariants

1. A sealed observation is never changed.
2. The current pointer never moves backwards in evidence time.
3. An observation writes observations only; it invokes no intervention and moves no case (T2 ObservationDoesNotMoveWork).
4. Every roster lane has exactly one row in a sealed observation.
5. An older result is valid for the caller that requested it even when a newer result owns the cache.

## Existing code

| Code | Disposition |
|---|---|
| `coordinator/store.rs` storage | Kept; verdict if-chain and reminder policy removed from it (they go to M08 and M14) |
| `coordinator/live.rs` collection | Changed: T2's bounded producer-fed observation over M50 |
| Fleet status, evidence and defect reporting (`evidence_complete`, audit 02 row 2) | Changed: fact-specific coverage instead of a report-wide flag |
| Cache and `cache status` | Kept (M51) |

## Checks

- Reachable: Open T01; Collecting T03; Sealed T05; Evaluated T07; Returned T08; Published T09; OlderThanCurrent T10; Failed T11.
- Every non-terminal state has an exit.
- T3 lists E056 to E059, E222 to E230, E240 to E242. Used: E056 to E059, E222 to E229 (T03, T04), E230 and E240 (T06), E242. E241 `journal.replay_completed` moves nothing here; drop it from this list.
- New: E446, E447.



## Authority dispositions

M08 owns verdicts; M56 only freezes, returns and publishes observations. Publication cannot mutate a sealed cut. A stale current-pointer read refuses pointer movement; durable history may still be written. If interrupted after sealing, recovery uses that immutable sealed observation and replays only publication, never recollection into the same identity.

## Input and output closure

Catalogue events named in rows: E056, E057, E058, E059, E222, E223, E229, E230, E240, E242, E446, E447. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| observation | String | 0..1 |  |
| program_revision | String | 0..1 |  |
| requesters | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| readings | JsonObject | 0..1 |  |
| verdict_reference | String | 0..1 |  |
| current_pointer_revision | Integer | 0..1 | min: 0 |
| publication_outcome | String | 0..1 |  |
| eligible_M56_T01 | Boolean | 1..1 | |
| eligible_M56_T02 | Boolean | 1..1 | |
| eligible_M56_T03 | Boolean | 1..1 | |
| eligible_M56_T04 | Boolean | 1..1 | |
| eligible_M56_T05 | Boolean | 1..1 | |
| eligible_M56_T06 | Boolean | 1..1 | |
| eligible_M56_T07 | Boolean | 1..1 | |
| eligible_M56_T08 | Boolean | 1..1 | |
| eligible_M56_T09 | Boolean | 1..1 | |
| eligible_M56_T10 | Boolean | 1..1 | |
| eligible_M56_T11 | Boolean | 1..1 | |
| eligible_M56_T12 | Boolean | 1..1 | |
| eligible_M56_T13 | Boolean | 1..1 | |
| eligible_M56_T14 | Boolean | 1..1 | |
| eligible_M56_T15 | Boolean | 1..1 | |
| eligible_M56_T16 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M56_T01_E056_actor_1_0

Binding M56_T01_E056_actor_1_0 additionally requires the exact authenticated actor/event and source row M56_T01. eligible_M56_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T01 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T01_E056_actor_2_1

Binding M56_T01_E056_actor_2_1 additionally requires the exact authenticated actor/event and source row M56_T01. eligible_M56_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T01 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T01_E056_actor_3_2

Binding M56_T01_E056_actor_3_2 additionally requires the exact authenticated actor/event and source row M56_T01. eligible_M56_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T01 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_1_3

Binding M56_T02_E056_actor_1_3 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_1_4

Binding M56_T02_E056_actor_1_4 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_2_5

Binding M56_T02_E056_actor_2_5 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_2_6

Binding M56_T02_E056_actor_2_6 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_3_7

Binding M56_T02_E056_actor_3_7 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T02_E056_actor_3_8

Binding M56_T02_E056_actor_3_8 additionally requires the exact authenticated actor/event and source row M56_T02. eligible_M56_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T02 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T03_E057_actor_4_9

Binding M56_T03_E057_actor_4_9 additionally requires the exact authenticated actor/event and source row M56_T03. eligible_M56_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T03 = true and self.current_state = "Open" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E223_actor_5_10

Binding M56_T04_E223_actor_5_10 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E224_actor_5_11

Binding M56_T04_E224_actor_5_11 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E225_actor_5_12

Binding M56_T04_E225_actor_5_12 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E226_actor_5_13

Binding M56_T04_E226_actor_5_13 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E227_actor_5_14

Binding M56_T04_E227_actor_5_14 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E228_actor_5_15

Binding M56_T04_E228_actor_5_15 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T04_E229_actor_5_16

Binding M56_T04_E229_actor_5_16 additionally requires the exact authenticated actor/event and source row M56_T04. eligible_M56_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T05_E058_actor_4_17

Binding M56_T05_E058_actor_4_17 additionally requires the exact authenticated actor/event and source row M56_T05. eligible_M56_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Sealed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T06_E240_actor_6_18

Binding M56_T06_E240_actor_6_18 additionally requires the exact authenticated actor/event and source row M56_T06. eligible_M56_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T06_E230_actor_7_21

Binding M56_T06_E230_actor_7_21 additionally requires the exact authenticated actor/event and source row M56_T06. eligible_M56_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T07_E059_actor_8_22

Binding M56_T07_E059_actor_8_22 additionally requires the exact authenticated actor/event and source row M56_T07. eligible_M56_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T07 = true and self.current_state = "Sealed" and self.resolved_target = "Evaluated" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T08_E446_actor_9_23

Binding M56_T08_E446_actor_9_23 additionally requires the exact authenticated actor/event and source row M56_T08. eligible_M56_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T08 = true and self.current_state = "Evaluated" and self.resolved_target = "Returned" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T09_E242_actor_9_24

Binding M56_T09_E242_actor_9_24 additionally requires the exact authenticated actor/event and source row M56_T09. eligible_M56_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T09 = true and self.current_state = "Returned" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T10_E242_actor_9_25

Binding M56_T10_E242_actor_9_25 additionally requires the exact authenticated actor/event and source row M56_T10. eligible_M56_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T10 = true and self.current_state = "Returned" and self.resolved_target = "OlderThanCurrent" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T11_E447_actor_10_26

Binding M56_T11_E447_actor_10_26 additionally requires the exact authenticated actor/event and source row M56_T11. eligible_M56_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T11 = true and self.current_state = "Open" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T11_E447_actor_10_27

Binding M56_T11_E447_actor_10_27 additionally requires the exact authenticated actor/event and source row M56_T11. eligible_M56_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T11 = true and self.current_state = "Collecting" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T11_E447_actor_10_28

Binding M56_T11_E447_actor_10_28 additionally requires the exact authenticated actor/event and source row M56_T11. eligible_M56_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T11 = true and self.current_state = "Sealed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T12_E447_actor_9_29

Binding M56_T12_E447_actor_9_29 additionally requires the exact authenticated actor/event and source row M56_T12. eligible_M56_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T12 = true and self.current_state = "Returned" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T13_E056_actor_11_30

Binding M56_T13_E056_actor_11_30 additionally requires the exact authenticated actor/event and source row M56_T13. eligible_M56_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T13 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T13_E056_actor_11_31

Binding M56_T13_E056_actor_11_31 additionally requires the exact authenticated actor/event and source row M56_T13. eligible_M56_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T13 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T13_E056_actor_11_32

Binding M56_T13_E056_actor_11_32 additionally requires the exact authenticated actor/event and source row M56_T13. eligible_M56_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T13 = true and self.current_state = "OlderThanCurrent" and self.resolved_target = "OlderThanCurrent" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T14_M56_internal_actor_10_33

Binding M56_T14_M56_internal_actor_10_33 additionally requires the exact authenticated actor/event and source row M56_T14. eligible_M56_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T14 = true and self.current_state = "Open" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T14_M56_internal_actor_10_34

Binding M56_T14_M56_internal_actor_10_34 additionally requires the exact authenticated actor/event and source row M56_T14. eligible_M56_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T14 = true and self.current_state = "Collecting" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T15_E447_actor_10_35

Binding M56_T15_E447_actor_10_35 additionally requires the exact authenticated actor/event and source row M56_T15. eligible_M56_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T15 = true and self.current_state = "Evaluated" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_36

Binding M56_T16_E242_actor_9_36 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_37

Binding M56_T16_E242_actor_9_37 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_38

Binding M56_T16_E242_actor_9_38 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_39

Binding M56_T16_E242_actor_9_39 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Sealed" and self.resolved_target = "Sealed" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_40

Binding M56_T16_E242_actor_9_40 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Evaluated" and self.resolved_target = "Evaluated" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_41

Binding M56_T16_E242_actor_9_41 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Returned" and self.resolved_target = "Returned" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_42

Binding M56_T16_E242_actor_9_42 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M56_T16_E242_actor_9_43

Binding M56_T16_E242_actor_9_43 additionally requires the exact authenticated actor/event and source row M56_T16. eligible_M56_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M56_T16 = true and self.current_state = "OlderThanCurrent" and self.resolved_target = "OlderThanCurrent" and self.expected_revision = self.subject_revision
```

## Operations

### M56_T01_E056_actor_1_0

Source row M56-T01; event E056; actor Coordinator. Full guard: qualified observation-request grant or exact native hook/scheduler authority; no compatible observation is Open or Collecting. Effects: Allocate observation ID; record requester, program revision, deadline. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T01_E056_actor_1_0

### M56_T01_E056_actor_2_1

Source row M56-T01; event E056; actor Stop hook. Full guard: qualified observation-request grant or exact native hook/scheduler authority; no compatible observation is Open or Collecting. Effects: Allocate observation ID; record requester, program revision, deadline. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T01_E056_actor_2_1

### M56_T01_E056_actor_3_2

Source row M56-T01; event E056; actor Board cadence scheduler. Full guard: qualified observation-request grant or exact native hook/scheduler authority; no compatible observation is Open or Collecting. Effects: Allocate observation ID; record requester, program revision, deadline. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T01_E056_actor_3_2

### M56_T02_E056_actor_1_3

Source row M56-T02; event E056; actor Coordinator. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_1_3

### M56_T02_E056_actor_1_4

Source row M56-T02; event E056; actor Coordinator. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_1_4

### M56_T02_E056_actor_2_5

Source row M56-T02; event E056; actor Stop hook. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_2_5

### M56_T02_E056_actor_2_6

Source row M56-T02; event E056; actor Stop hook. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_2_6

### M56_T02_E056_actor_3_7

Source row M56-T02; event E056; actor Board cadence scheduler. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_3_7

### M56_T02_E056_actor_3_8

Source row M56-T02; event E056; actor Board cadence scheduler. Full guard: G56.1. Effects: The caller joins and will receive the same result (T08). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T02_E056_actor_3_8

### M56_T03_E057_actor_4_9

Source row M56-T03; event E057; actor Board collector. Full guard: run budget granted. Effects: Start M50 readings under one `RunContext`. Emission: E222 per reading. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T03_E057_actor_4_9

### M56_T04_E223_actor_5_10

Source row M56-T04; event E223; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E223_actor_5_10

### M56_T04_E224_actor_5_11

Source row M56-T04; event E224; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E224_actor_5_11

### M56_T04_E225_actor_5_12

Source row M56-T04; event E225; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E225_actor_5_12

### M56_T04_E226_actor_5_13

Source row M56-T04; event E226; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E226_actor_5_13

### M56_T04_E227_actor_5_14

Source row M56-T04; event E227; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E227_actor_5_14

### M56_T04_E228_actor_5_15

Source row M56-T04; event E228; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E228_actor_5_15

### M56_T04_E229_actor_5_16

Source row M56-T04; event E229; actor Source layer. Full guard: none. Effects: Attach each `Reading` with its coverage; a failed reading is attached as a named gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T04_E229_actor_5_16

### M56_T05_E058_actor_4_17

Source row M56-T05; event E058; actor Board collector. Full guard: G56.2. Effects: Freeze the evidence cut; the record is immutable from here. Emission: E058. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T05_E058_actor_4_17

### M56_T06_E240_actor_6_18

Source row M56-T06; event E240; actor Journal. Full guard: exact event-to-producer binding. Effects: Not included; they belong to the next observation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T06_E240_actor_6_18

### M56_T06_E230_actor_7_21

Source row M56-T06; event E230; actor cache. Full guard: exact event-to-producer binding. Effects: Not included; they belong to the next observation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T06_E230_actor_7_21

### M56_T07_E059_actor_8_22

Source row M56-T07; event E059; actor Board evaluator (M08). Full guard: evaluated against the sealed cut only. Effects: Store verdict, reasons, actions, holds, lowest unfinished layer. Emission: E059. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T07_E059_actor_8_22

### M56_T08_E446_actor_9_23

Source row M56-T08; event E446; actor Observation store. Full guard: none. Effects: Return the result to the requester and every joined caller. Emission: E446. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T08_E446_actor_9_23

### M56_T09_E242_actor_9_24

Source row M56-T09; event E242; actor Observation store. Full guard: G56.3 (no observation with a later cut owns the current slot). Effects: One transaction: write the observation and move the "current" pointer. Emission: E242 (published). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T09_E242_actor_9_24

### M56_T10_E242_actor_9_25

Source row M56-T10; event E242; actor Observation store. Full guard: G56.3 false. Effects: Write the observation as history; the current pointer does not move; the result stays valid for its requester. Emission: E242 (older). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T10_E242_actor_9_25

### M56_T11_E447_actor_10_26

Source row M56-T11; event E447; actor Observation supervisor. Full guard: G56.4 false (deadline, including supervision and publication reserve, passed). Effects: Reap collectors; record what was collected and the cause; no verdict. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T11_E447_actor_10_26

### M56_T11_E447_actor_10_27

Source row M56-T11; event E447; actor Observation supervisor. Full guard: G56.4 false (deadline, including supervision and publication reserve, passed). Effects: Reap collectors; record what was collected and the cause; no verdict. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T11_E447_actor_10_27

### M56_T11_E447_actor_10_28

Source row M56-T11; event E447; actor Observation supervisor. Full guard: G56.4 false (deadline, including supervision and publication reserve, passed). Effects: Reap collectors; record what was collected and the cause; no verdict. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T11_E447_actor_10_28

### M56_T12_E447_actor_9_29

Source row M56-T12; event E447; actor Observation store. Full guard: store write failed. Effects: The caller has its result; nothing is published; the current pointer is untouched. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T12_E447_actor_9_29

### M56_T13_E056_actor_11_30

Source row M56-T13; event E056; actor Authenticated original event producer. Full guard: duplicate. Effects: Return the stored record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T13_E056_actor_11_30

### M56_T13_E056_actor_11_31

Source row M56-T13; event E056; actor Authenticated original event producer. Full guard: duplicate. Effects: Return the stored record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T13_E056_actor_11_31

### M56_T13_E056_actor_11_32

Source row M56-T13; event E056; actor Authenticated original event producer. Full guard: duplicate. Effects: Return the stored record. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T13_E056_actor_11_32

### M56_T14_M56_internal_actor_10_33

Source row M56-T14; event M56-internal; actor Observation supervisor. Full guard: no joined caller remains. Effects: as T11. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T14_M56_internal_actor_10_33

### M56_T14_M56_internal_actor_10_34

Source row M56-T14; event M56-internal; actor Observation supervisor. Full guard: no joined caller remains. Effects: as T11. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T14_M56_internal_actor_10_34

### M56_T15_E447_actor_10_35

Source row M56-T15; event E447; actor Observation supervisor. Full guard: no return/publication receipt committed. Effects: Preserve sealed evidence as history; retry return/publication only via recorded recovery; never reseal with new readings. Emission: E447. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T15_E447_actor_10_35

### M56_T16_E242_actor_9_36

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_36

### M56_T16_E242_actor_9_37

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_37

### M56_T16_E242_actor_9_38

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_38

### M56_T16_E242_actor_9_39

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_39

### M56_T16_E242_actor_9_40

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_40

### M56_T16_E242_actor_9_41

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_41

### M56_T16_E242_actor_9_42

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_42

### M56_T16_E242_actor_9_43

Source row M56-T16; event E242; actor Observation store. Full guard: decision identity repeated or expected pointer revision differs. Effects: Exact duplicate returns receipt; stale revision refuses pointer movement and retains history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M56_T16_E242_actor_9_43

## States

| State | Description |
|---|---|
| Open | Initial. Meaning and obligations defined by Transition decisions. |
| Collecting | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Sealed | Meaning and obligations defined by Transition decisions. |
| Evaluated | Meaning and obligations defined by Transition decisions. |
| Returned | Meaning and obligations defined by Transition decisions. |
| Published | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| OlderThanCurrent | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Open | Open | M56_T01_E056_actor_1_0 | Qualified_M56_T01_E056_actor_1_0 | |
| Open | Open | M56_T01_E056_actor_2_1 | Qualified_M56_T01_E056_actor_2_1 | |
| Open | Open | M56_T01_E056_actor_3_2 | Qualified_M56_T01_E056_actor_3_2 | |
| Open | Open | M56_T02_E056_actor_1_3 | Qualified_M56_T02_E056_actor_1_3 | |
| Collecting | Collecting | M56_T02_E056_actor_1_4 | Qualified_M56_T02_E056_actor_1_4 | |
| Open | Open | M56_T02_E056_actor_2_5 | Qualified_M56_T02_E056_actor_2_5 | |
| Collecting | Collecting | M56_T02_E056_actor_2_6 | Qualified_M56_T02_E056_actor_2_6 | |
| Open | Open | M56_T02_E056_actor_3_7 | Qualified_M56_T02_E056_actor_3_7 | |
| Collecting | Collecting | M56_T02_E056_actor_3_8 | Qualified_M56_T02_E056_actor_3_8 | |
| Open | Collecting | M56_T03_E057_actor_4_9 | Qualified_M56_T03_E057_actor_4_9 | |
| Collecting | Collecting | M56_T04_E223_actor_5_10 | Qualified_M56_T04_E223_actor_5_10 | |
| Collecting | Collecting | M56_T04_E224_actor_5_11 | Qualified_M56_T04_E224_actor_5_11 | |
| Collecting | Collecting | M56_T04_E225_actor_5_12 | Qualified_M56_T04_E225_actor_5_12 | |
| Collecting | Collecting | M56_T04_E226_actor_5_13 | Qualified_M56_T04_E226_actor_5_13 | |
| Collecting | Collecting | M56_T04_E227_actor_5_14 | Qualified_M56_T04_E227_actor_5_14 | |
| Collecting | Collecting | M56_T04_E228_actor_5_15 | Qualified_M56_T04_E228_actor_5_15 | |
| Collecting | Collecting | M56_T04_E229_actor_5_16 | Qualified_M56_T04_E229_actor_5_16 | |
| Collecting | Sealed | M56_T05_E058_actor_4_17 | Qualified_M56_T05_E058_actor_4_17 | |
| Collecting | Collecting | M56_T06_E240_actor_6_18 | Qualified_M56_T06_E240_actor_6_18 | |
| Collecting | Collecting | M56_T06_E230_actor_7_21 | Qualified_M56_T06_E230_actor_7_21 | |
| Sealed | Evaluated | M56_T07_E059_actor_8_22 | Qualified_M56_T07_E059_actor_8_22 | |
| Evaluated | Returned | M56_T08_E446_actor_9_23 | Qualified_M56_T08_E446_actor_9_23 | |
| Returned | Published | M56_T09_E242_actor_9_24 | Qualified_M56_T09_E242_actor_9_24 | |
| Returned | OlderThanCurrent | M56_T10_E242_actor_9_25 | Qualified_M56_T10_E242_actor_9_25 | |
| Open | Failed | M56_T11_E447_actor_10_26 | Qualified_M56_T11_E447_actor_10_26 | |
| Collecting | Failed | M56_T11_E447_actor_10_27 | Qualified_M56_T11_E447_actor_10_27 | |
| Sealed | Failed | M56_T11_E447_actor_10_28 | Qualified_M56_T11_E447_actor_10_28 | |
| Returned | Failed | M56_T12_E447_actor_9_29 | Qualified_M56_T12_E447_actor_9_29 | |
| Failed | Failed | M56_T13_E056_actor_11_30 | Qualified_M56_T13_E056_actor_11_30 | |
| Published | Published | M56_T13_E056_actor_11_31 | Qualified_M56_T13_E056_actor_11_31 | |
| OlderThanCurrent | OlderThanCurrent | M56_T13_E056_actor_11_32 | Qualified_M56_T13_E056_actor_11_32 | |
| Open | Failed | M56_T14_M56_internal_actor_10_33 | Qualified_M56_T14_M56_internal_actor_10_33 | |
| Collecting | Failed | M56_T14_M56_internal_actor_10_34 | Qualified_M56_T14_M56_internal_actor_10_34 | |
| Evaluated | Failed | M56_T15_E447_actor_10_35 | Qualified_M56_T15_E447_actor_10_35 | |
| Open | Open | M56_T16_E242_actor_9_36 | Qualified_M56_T16_E242_actor_9_36 | |
| Collecting | Collecting | M56_T16_E242_actor_9_37 | Qualified_M56_T16_E242_actor_9_37 | |
| Failed | Failed | M56_T16_E242_actor_9_38 | Qualified_M56_T16_E242_actor_9_38 | |
| Sealed | Sealed | M56_T16_E242_actor_9_39 | Qualified_M56_T16_E242_actor_9_39 | |
| Evaluated | Evaluated | M56_T16_E242_actor_9_40 | Qualified_M56_T16_E242_actor_9_40 | |
| Returned | Returned | M56_T16_E242_actor_9_41 | Qualified_M56_T16_E242_actor_9_41 | |
| Published | Published | M56_T16_E242_actor_9_42 | Qualified_M56_T16_E242_actor_9_42 | |
| OlderThanCurrent | OlderThanCurrent | M56_T16_E242_actor_9_43 | Qualified_M56_T16_E242_actor_9_43 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082 uses the ordinary SQLite ledger for Board source reads. D083 and D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 16 source decision rows, 8 states and 44 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Coordinator; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Stop hook; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Board cadence scheduler; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Board collector; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Source layer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Journal; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Cache; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Board evaluator (M08); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Observation store; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Observation supervisor; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_11: slot profile Authenticated original event producer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
