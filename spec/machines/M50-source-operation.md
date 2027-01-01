---
id: M50
title: "Source operation"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E222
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
    target: ix://agent-ix/ix-board/E232
  - type: consumes
    target: ix://agent-ix/ix-board/E233
  - type: consumes
    target: ix://agent-ix/ix-board/E235
  - type: consumes
    target: ix://agent-ix/ix-board/E440
  - type: consumes
    target: ix://agent-ix/ix-board/E441
  - type: consumes
    target: ix://agent-ix/ix-board/M50-internal
  - type: raises
    target: ix://agent-ix/ix-board/E224
  - type: raises
    target: ix://agent-ix/ix-board/E227
  - type: raises
    target: ix://agent-ix/ix-board/E228
  - type: raises
    target: ix://agent-ix/ix-board/E229
  - type: raises
    target: ix://agent-ix/ix-board/E235
  - type: raises
    target: ix://agent-ix/ix-board/E440
  - type: raises
    target: ix://agent-ix/ix-board/E441
  - type: raises
    target: ix://agent-ix/ix-board/E442
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M50-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Requested",
  "terminal_states": [
    "FreshHit",
    "Fresh",
    "Held",
    "Deferred",
    "TimedOut",
    "Failed",
    "Incomplete"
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
      "id": "M50_T01_E222_actor_1_0",
      "operation": "M50_T01_E222_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T02_E222_actor_1_1",
      "operation": "M50_T02_E222_actor_1_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T03_E222_actor_2_2",
      "operation": "M50_T03_E222_actor_2_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T04_E229_actor_3_3",
      "operation": "M50_T04_E229_actor_3_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T05_E223_actor_4_4",
      "operation": "M50_T05_E223_actor_4_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T06_E223_actor_5_5",
      "operation": "M50_T06_E223_actor_5_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_5",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M50_T07_E223_actor_5_6",
      "operation": "M50_T07_E223_actor_5_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T08_E223_actor_5_7",
      "operation": "M50_T08_E223_actor_5_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T09_E228_actor_5_8",
      "operation": "M50_T09_E228_actor_5_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T10_M50_internal_actor_2_9",
      "operation": "M50_T10_M50_internal_actor_2_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M50-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M50_T10_M50_internal_actor_2_10",
      "operation": "M50_T10_M50_internal_actor_2_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M50-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M50_T10_M50_internal_actor_2_11",
      "operation": "M50_T10_M50_internal_actor_2_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M50-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M50_T11_E229_actor_2_12",
      "operation": "M50_T11_E229_actor_2_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T11_E229_actor_2_13",
      "operation": "M50_T11_E229_actor_2_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T11_E229_actor_2_14",
      "operation": "M50_T11_E229_actor_2_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T12_E223_actor_5_15",
      "operation": "M50_T12_E223_actor_5_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E223",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T13_E232_actor_6_16",
      "operation": "M50_T13_E232_actor_6_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E232",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T14_E233_actor_7_17",
      "operation": "M50_T14_E233_actor_7_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E233",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T15_E229_actor_3_18",
      "operation": "M50_T15_E229_actor_3_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T16_E441_actor_5_19",
      "operation": "M50_T16_E441_actor_5_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_5",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T17_E224_actor_8_20",
      "operation": "M50_T17_E224_actor_8_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E224"
      ]
    },
    {
      "id": "M50_T18_E228_actor_8_21",
      "operation": "M50_T18_E228_actor_8_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228",
        "ix://agent-ix/ix-board/E442"
      ]
    },
    {
      "id": "M50_T19_E225_actor_9_22",
      "operation": "M50_T19_E225_actor_9_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T20_E225_actor_9_23",
      "operation": "M50_T20_E225_actor_9_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M50_T21_E228_actor_8_24",
      "operation": "M50_T21_E228_actor_8_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T22_E228_actor_9_25",
      "operation": "M50_T22_E228_actor_9_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T23_E228_actor_9_26",
      "operation": "M50_T23_E228_actor_9_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T24_E229_actor_3_27",
      "operation": "M50_T24_E229_actor_3_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E229"
      ]
    },
    {
      "id": "M50_T25_E235_actor_9_28",
      "operation": "M50_T25_E235_actor_9_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E235",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E235"
      ]
    },
    {
      "id": "M50_T26_E226_actor_10_29",
      "operation": "M50_T26_E226_actor_10_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_10",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M50_T27_E226_actor_10_30",
      "operation": "M50_T27_E226_actor_10_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T28_E228_actor_10_31",
      "operation": "M50_T28_E228_actor_10_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_10",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T29_E227_actor_4_32",
      "operation": "M50_T29_E227_actor_4_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E227"
      ]
    },
    {
      "id": "M50_T30_E227_actor_5_33",
      "operation": "M50_T30_E227_actor_5_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M50_T31_E228_actor_5_34",
      "operation": "M50_T31_E228_actor_5_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_35",
      "operation": "M50_T32_E228_actor_1_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_36",
      "operation": "M50_T32_E228_actor_1_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_37",
      "operation": "M50_T32_E228_actor_1_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_38",
      "operation": "M50_T32_E228_actor_1_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_39",
      "operation": "M50_T32_E228_actor_1_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_40",
      "operation": "M50_T32_E228_actor_1_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_41",
      "operation": "M50_T32_E228_actor_1_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_42",
      "operation": "M50_T32_E228_actor_1_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_43",
      "operation": "M50_T32_E228_actor_1_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T32_E228_actor_1_44",
      "operation": "M50_T32_E228_actor_1_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T33_E222_actor_1_45",
      "operation": "M50_T33_E222_actor_1_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_46",
      "operation": "M50_T33_E222_actor_1_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_47",
      "operation": "M50_T33_E222_actor_1_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_48",
      "operation": "M50_T33_E222_actor_1_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_49",
      "operation": "M50_T33_E222_actor_1_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_50",
      "operation": "M50_T33_E222_actor_1_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T33_E222_actor_1_51",
      "operation": "M50_T33_E222_actor_1_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E222",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M50_T34_E228_actor_11_52",
      "operation": "M50_T34_E228_actor_11_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    },
    {
      "id": "M50_T34_E228_actor_11_53",
      "operation": "M50_T34_E228_actor_11_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M50-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E228"
      ]
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M50_T01_E222_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T02_E222_actor_1_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T03_E222_actor_2_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T04_E229_actor_3_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T05_E223_actor_4_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T06_E223_actor_5_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T07_E223_actor_5_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T08_E223_actor_5_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T09_E228_actor_5_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T10_M50_internal_actor_2_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T10_M50_internal_actor_2_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T10_M50_internal_actor_2_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T11_E229_actor_2_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T11_E229_actor_2_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T11_E229_actor_2_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T12_E223_actor_5_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T13_E232_actor_6_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T14_E233_actor_7_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T15_E229_actor_3_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T16_E441_actor_5_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T17_E224_actor_8_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T18_E228_actor_8_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T19_E225_actor_9_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T20_E225_actor_9_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T21_E228_actor_8_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T22_E228_actor_9_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T23_E228_actor_9_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T24_E229_actor_3_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T25_E235_actor_9_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T26_E226_actor_10_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T27_E226_actor_10_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T28_E228_actor_10_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T29_E227_actor_4_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T30_E227_actor_5_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T31_E228_actor_5_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T32_E228_actor_1_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T33_E222_actor_1_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T34_E228_actor_11_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M50_T34_E228_actor_11_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M50-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "run",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E222",
      "expires_as": "ix://agent-ix/ix-board/E228",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E228",
        "ix://agent-ix/ix-board/E227",
        "ix://agent-ix/ix-board/E229",
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "request",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E224",
      "expires_as": "ix://agent-ix/ix-board/E228",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E228",
        "ix://agent-ix/ix-board/E227",
        "ix://agent-ix/ix-board/E229",
        "ix://agent-ix/ix-board/E233"
      ]
    },
    {
      "id": "refresh_wait",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E440",
      "expires_as": "ix://agent-ix/ix-board/E441",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E228",
        "ix://agent-ix/ix-board/E227",
        "ix://agent-ix/ix-board/E229",
        "ix://agent-ix/ix-board/E233"
      ]
    }
  ]
}
---
# M50. Source operation

New SPEC for SWM-1560. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board source layer (`src/source/`). **Subject:** one external reading, identified by source run ID plus operation sequence. **Spec home:** `ix-board/spec/machines/source-operation/`. **Initial:** Requested. **Terminal:** FreshHit, Fresh, Held, Deferred, TimedOut, Failed, Incomplete.

A terminal state other than FreshHit or Fresh returns `Reading::Stale` when a complete earlier observation exists and the consumer's requirement permits it (T1 4.4), otherwise `Reading::Unavailable`. The returned value does not change the terminal state.

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> CacheLookup: E222
    Requested --> Deferred: E229
    CacheLookup --> FreshHit: E223 fresh
    CacheLookup --> Miss: E223 absent
    CacheLookup --> Expired: E223 expired
    CacheLookup --> Invalidated: E223 dirty or invalid
    CacheLookup --> Failed: E228
    Miss --> Admission
    Expired --> Admission
    Invalidated --> Admission
    Admission --> Admitted: E232
    Admission --> Held: E233
    Admission --> Deferred: E229
    Admitted --> Fetching: E224
    Admitted --> TimedOut: E228 deadline
    Fetching --> Fetching: E225 more pages
    Fetching --> Validating: E225 last page
    Fetching --> TimedOut: E228 deadline
    Fetching --> Failed: E228
    Fetching --> Incomplete: E228 gap
    Fetching --> Deferred: E229
    Validating --> Publishing: E226 complete
    Validating --> Incomplete: E226 partial
    Validating --> Failed: E228
    Publishing --> Fresh: E227 generation current
    Publishing --> Incomplete: E227 superseded
    Publishing --> Failed: E228
    FreshHit --> [*]
    Fresh --> [*]
    Held --> [*]
    Deferred --> [*]
    TimedOut --> [*]
    Failed --> [*]
    Incomplete --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M50-T01 | (none) | E222 `source.requested` | Board command | G50.1, G50.2 | Requested | Create `source_attempts` row | none |
| M50-T02 | (none) | E222 | Board command | G50.1 false (operation not in the command contract) | Failed | Record refusal; no dispatch | E228 (category `undeclared`) |
| M50-T03 | Requested | E222 accepted | Source layer | G50.3 | CacheLookup | Read cache key, no network | none |
| M50-T04 | Requested | E229 `source.deferred` | Budget controller | G50.3 false (run deadline passed or command ceiling already spent) | Deferred | Record unfinished work for continuation | E229 |
| M50-T05 | CacheLookup | E223 `cache.lookup_completed` | Cache (M51) | G50.4 | FreshHit | Return `Fresh`; charge no request | none |
| M50-T06 | CacheLookup | E223 | Cache | entry absent | Miss | none | none |
| M50-T07 | CacheLookup | E223 | Cache | entry present, G50.4 false by age or by requirement | Expired | Keep the old observation as the stale candidate | none |
| M50-T08 | CacheLookup | E223 | Cache | entry Dirty, wrong namespace, future timestamp or invalid generation | Invalidated | Old observation is not a stale candidate when it is invalid; a Dirty one may be shown only under `DisplayWithin` | none |
| M50-T09 | CacheLookup | E228 `source.failed` | Cache | cache unreadable | Failed | Return `Unavailable(Failed)` | E228 |
| M50-T10 | Miss, Expired, Invalidated | (internal, same step) | Source layer | G50.5 (policy allows a live read; a cache-only caller does not) | Admission | Ask M51 for the refresh claim, then M53 for a reservation | E440 through M51 |
| M50-T11 | Miss, Expired, Invalidated | E229 | Source layer | G50.5 false (cache-only policy, for example the controller's workspace read) | Deferred | Name the missing fact and the next eligible refresh | E229 |
| M50-T12 | Admission | E223 (second lookup) | Cache | another process published while this one waited for the claim (G51.2) and G50.4 | FreshHit | Release wait; no request | none |
| M50-T13 | Admission | E232 `quota.reserved` | Quota gate (M53) | G50.6 | Admitted | Hold reservation | none |
| M50-T14 | Admission | E233 `quota.held` | Quota gate | hold reason from M52 | Held | Return `Held` with retry time | none |
| M50-T15 | Admission | E229 | Budget controller | command ceiling for this source exhausted, or minimum cost exceeds remaining allowance | Deferred | Persist continuation or dirty work list | E229 |
| M50-T16 | Admission | E441 `cache.refresh_claim_ended` (wait bound reached) | Cache | claim not obtained within its bounded wait | Deferred | none | E229 |
| M50-T17 | Admitted | E224 `source.fetch_started` | Source adapter | G50.3 | Fetching | Dispatch exactly one request per reservation | E224 |
| M50-T18 | Admitted | E228 (category `deadline`) | Source adapter | G50.3 false before dispatch | TimedOut | Release reservation unspent (M53 Expired) | E228, E442 |
| M50-T19 | Fetching | E225 `source.page_received` | Provider adapter | continuation present, G50.7 | Fetching | New reservation per further page through M53; independently keyed positive facts may be stored (T1 4.4) | none |
| M50-T20 | Fetching | E225 | Provider adapter | no continuation | Validating | none | none |
| M50-T21 | Fetching | E228 (category `deadline`) | Source adapter | request or aggregate deadline expired | TimedOut | Cancel and reap the request; M53 settles it Uncertain | E228 |
| M50-T22 | Fetching | E228 (category `gap`) | Provider adapter | missing cursor, repeated cursor, page bound reached or missing alias | Incomplete | Never replace a complete cached snapshot | E228 |
| M50-T23 | Fetching | E228 (authentication, permission, transport, decode) | Provider adapter | none | Failed | none | E228 |
| M50-T24 | Fetching | E229 | Budget controller | G50.7 false (no budget for the next page) | Deferred | Store continuation separately from the last successful watermark | E229 |
| M50-T25 | Fetching | E235 `quota.backoff_started` | Provider adapter | provider rate limit on this request | Held | M52 enters ServerBackoff | E235 |
| M50-T26 | Validating | E226 `source.validated` | Source validator | coverage Complete | Publishing | none | none |
| M50-T27 | Validating | E226 | Source validator | coverage Partial | Incomplete | Per-entity results returned as a `Batch` with gaps named | E228 (category `gap`) |
| M50-T28 | Validating | E228 | Source validator | payload malformed | Failed | none | E228 |
| M50-T29 | Publishing | E227 `source.published` | Cache (M51) | G51.3 (generation unchanged) | Fresh | Return `Fresh` | E227 |
| M50-T30 | Publishing | E227 refused | Cache | G51.3 false (a writer advanced the generation) | Incomplete | Refuse cache publication and authoritative FreshComplete/FreshPositive return. Return Unavailable(Superseded); only DisplayWithin may receive explicitly dated stale history with generation conflict | E441 (superseded) |
| M50-T31 | Publishing | E228 | Cache | store write failed | Failed | Value is not returned as Fresh | E228 |
| M50-T32 | any non-terminal | E228 (category `cancelled`) | Board command | the run ended or was interrupted | Failed | Reap subprocess; settle or mark Uncertain in M53; release claim | E228 |
| M50-T33 | any terminal | E222 with the same run and sequence | Board command | duplicate | unchanged | Return the recorded result; no second dispatch | none |

| M50-T34 | Validating, Publishing | E228 recovery | Observation supervisor | interrupted run; no terminal result committed | Failed | Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery | E228 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G50.1 | The operation is declared in the run's command contract (T1 7.1) | Command contract registry, Board source layer | Refuse (T02) |
| G50.2 | Caller class is derived from parsed command and scheduling context, not from a label | `RunContext`, Board | Treat as background |
| G50.3 | The run's absolute deadline has not passed | Monotonic clock in `RunContext` | Treat as passed |
| G50.4 | Cached observation satisfies the declared requirement: `FreshComplete`, `FreshPositive` or `DisplayWithin(d)` (T1 5) | Cache row: time, coverage, generation; M51 | Treat as not satisfied |
| G50.5 | The caller's read policy allows a live refresh | Command contract | Cache-only |
| G50.6 | Reservation granted for every applicable quota dimension | M53 | Not granted |
| G50.7 | Remaining request permits and time cover the next page | `RunBudget` | Not covered |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Run deadline (one per command; T3 8.1 ceilings) | `RunContext` | E228 category `deadline` |
| Per-request timeout, shortened by the run deadline | Source adapter | E228 category `deadline` |
| Refresh-claim wait | M51 | E441 |

## Behavioral invariants

1. One reservation, one dispatch. Retries, 304 answers, authentication probes and child-process requests each need their own reservation.
2. A missing reading invalidates only the conclusions that depend on it.
3. An incomplete scan never replaces a complete cached snapshot.
4. A successful empty result is `Fresh` with complete coverage; it is distinct from a lookup that did not finish.
5. A deadline is never restarted per repository, page or retry.
6. No read continues after its command has returned.

## Existing code

| Code | Disposition |
|---|---|
| `linear.rs::request_within`, `GraphQl::call`, `BoundedLinear`, `ReadService` | Kept as the Linear transport behind `LinearSource` |
| `fleet/github.rs`, `fleet/github/changes.rs`, raw `gh --paginate` data calls | GitHub client kept as the single implementation; `gh` data subprocesses removed |
| `reconcile.rs` repository-wide branch listing | Removed (T1 6.4) |
| `fleet/live.rs::PromHttp`, `PrometheusSeries::host_series` | Changed: per-series results instead of `?` across a host |
| `program_store.rs`, `fleet/lane_scope.rs`, direct Redis reads | Kept behind `RelaySource`; batch reads decode each entry independently |
| `linear.rs::auth_status` raw `.send()` | Removed as a bypass; becomes a counted operation |
| `read_bound.rs` | Kept; supplies the deadline machinery |
| `request_runs` (audit 02 row 48, no requirement) | Becomes the `source_runs` and `source_attempts` contract |

The audit lists no implemented transitions for this part; it found criteria only.

## Checks

- Reachable: Requested T01; CacheLookup T03; FreshHit T05; Miss T06; Expired T07; Invalidated T08; Admission T10; Admitted T13; Fetching T17; Validating T20; Publishing T26; Fresh T29; Held T14; Deferred T04; TimedOut T18; Failed T09; Incomplete T22.
- Every non-terminal state has an exit, and T32 gives each one a cancellation exit.
- Events E222 to E230: E222 to E229 used. E230 `cache.invalidated` is consumed by M51; M50 sees its result through E223 (T08).
- Events used that T3 does not list for M50: E232, E235 (see register changes).



## Authority dispositions

D079–D081 decoding is defined in M55; M50 transports bytes and cannot derive authority from a successful read. An undeclared command operation is refused at G50.1. The sourced operation registry is [EVIDENCE-OPERATIONS](../contracts/EVIDENCE-OPERATIONS.md).

## Input and output closure

Catalogue events named in rows: E222, E223, E224, E225, E226, E227, E228, E229, E232, E233, E235, E440, E441, E442. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| source_run | String | 0..1 |  |
| operation_sequence | Integer | 0..1 | min: 0 |
| command_contract_revision | String | 0..1 |  |
| caller_class | String | 0..1 |  |
| absolute_deadline | Timestamp | 0..1 |  |
| remaining_source_permits | Integer | 0..1 | min: 0 |
| requirement | String | 0..1 |  |
| cache_key | String | 0..1 |  |
| reservation | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| eligible_M50_T01 | Boolean | 1..1 | |
| eligible_M50_T02 | Boolean | 1..1 | |
| eligible_M50_T03 | Boolean | 1..1 | |
| eligible_M50_T04 | Boolean | 1..1 | |
| eligible_M50_T05 | Boolean | 1..1 | |
| eligible_M50_T06 | Boolean | 1..1 | |
| eligible_M50_T07 | Boolean | 1..1 | |
| eligible_M50_T08 | Boolean | 1..1 | |
| eligible_M50_T09 | Boolean | 1..1 | |
| eligible_M50_T10 | Boolean | 1..1 | |
| eligible_M50_T11 | Boolean | 1..1 | |
| eligible_M50_T12 | Boolean | 1..1 | |
| eligible_M50_T13 | Boolean | 1..1 | |
| eligible_M50_T14 | Boolean | 1..1 | |
| eligible_M50_T15 | Boolean | 1..1 | |
| eligible_M50_T16 | Boolean | 1..1 | |
| eligible_M50_T17 | Boolean | 1..1 | |
| eligible_M50_T18 | Boolean | 1..1 | |
| eligible_M50_T19 | Boolean | 1..1 | |
| eligible_M50_T20 | Boolean | 1..1 | |
| eligible_M50_T21 | Boolean | 1..1 | |
| eligible_M50_T22 | Boolean | 1..1 | |
| eligible_M50_T23 | Boolean | 1..1 | |
| eligible_M50_T24 | Boolean | 1..1 | |
| eligible_M50_T25 | Boolean | 1..1 | |
| eligible_M50_T26 | Boolean | 1..1 | |
| eligible_M50_T27 | Boolean | 1..1 | |
| eligible_M50_T28 | Boolean | 1..1 | |
| eligible_M50_T29 | Boolean | 1..1 | |
| eligible_M50_T30 | Boolean | 1..1 | |
| eligible_M50_T31 | Boolean | 1..1 | |
| eligible_M50_T32 | Boolean | 1..1 | |
| eligible_M50_T33 | Boolean | 1..1 | |
| eligible_M50_T34 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M50_T01_E222_actor_1_0

Binding M50_T01_E222_actor_1_0 additionally requires the exact authenticated actor/event and source row M50_T01. eligible_M50_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T01 = true and self.current_state = "Requested" and self.resolved_target = "Requested" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T02_E222_actor_1_1

Binding M50_T02_E222_actor_1_1 additionally requires the exact authenticated actor/event and source row M50_T02. eligible_M50_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T02 = true and self.current_state = "Requested" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T03_E222_actor_2_2

Binding M50_T03_E222_actor_2_2 additionally requires the exact authenticated actor/event and source row M50_T03. eligible_M50_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T03 = true and self.current_state = "Requested" and self.resolved_target = "CacheLookup" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T04_E229_actor_3_3

Binding M50_T04_E229_actor_3_3 additionally requires the exact authenticated actor/event and source row M50_T04. eligible_M50_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T04 = true and self.current_state = "Requested" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T05_E223_actor_4_4

Binding M50_T05_E223_actor_4_4 additionally requires the exact authenticated actor/event and source row M50_T05. eligible_M50_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T05 = true and self.current_state = "CacheLookup" and self.resolved_target = "FreshHit" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T06_E223_actor_5_5

Binding M50_T06_E223_actor_5_5 additionally requires the exact authenticated actor/event and source row M50_T06. eligible_M50_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T06 = true and self.current_state = "CacheLookup" and self.resolved_target = "Miss" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T07_E223_actor_5_6

Binding M50_T07_E223_actor_5_6 additionally requires the exact authenticated actor/event and source row M50_T07. eligible_M50_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T07 = true and self.current_state = "CacheLookup" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T08_E223_actor_5_7

Binding M50_T08_E223_actor_5_7 additionally requires the exact authenticated actor/event and source row M50_T08. eligible_M50_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T08 = true and self.current_state = "CacheLookup" and self.resolved_target = "Invalidated" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T09_E228_actor_5_8

Binding M50_T09_E228_actor_5_8 additionally requires the exact authenticated actor/event and source row M50_T09. eligible_M50_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T09 = true and self.current_state = "CacheLookup" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T10_M50_internal_actor_2_9

Binding M50_T10_M50_internal_actor_2_9 additionally requires the exact authenticated actor/event and source row M50_T10. eligible_M50_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T10 = true and self.current_state = "Miss" and self.resolved_target = "Admission" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T10_M50_internal_actor_2_10

Binding M50_T10_M50_internal_actor_2_10 additionally requires the exact authenticated actor/event and source row M50_T10. eligible_M50_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T10 = true and self.current_state = "Expired" and self.resolved_target = "Admission" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T10_M50_internal_actor_2_11

Binding M50_T10_M50_internal_actor_2_11 additionally requires the exact authenticated actor/event and source row M50_T10. eligible_M50_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T10 = true and self.current_state = "Invalidated" and self.resolved_target = "Admission" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T11_E229_actor_2_12

Binding M50_T11_E229_actor_2_12 additionally requires the exact authenticated actor/event and source row M50_T11. eligible_M50_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T11 = true and self.current_state = "Miss" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T11_E229_actor_2_13

Binding M50_T11_E229_actor_2_13 additionally requires the exact authenticated actor/event and source row M50_T11. eligible_M50_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T11 = true and self.current_state = "Expired" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T11_E229_actor_2_14

Binding M50_T11_E229_actor_2_14 additionally requires the exact authenticated actor/event and source row M50_T11. eligible_M50_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T11 = true and self.current_state = "Invalidated" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T12_E223_actor_5_15

Binding M50_T12_E223_actor_5_15 additionally requires the exact authenticated actor/event and source row M50_T12. eligible_M50_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T12 = true and self.current_state = "Admission" and self.resolved_target = "FreshHit" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T13_E232_actor_6_16

Binding M50_T13_E232_actor_6_16 additionally requires the exact authenticated actor/event and source row M50_T13. eligible_M50_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T13 = true and self.current_state = "Admission" and self.resolved_target = "Admitted" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T14_E233_actor_7_17

Binding M50_T14_E233_actor_7_17 additionally requires the exact authenticated actor/event and source row M50_T14. eligible_M50_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T14 = true and self.current_state = "Admission" and self.resolved_target = "Held" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T15_E229_actor_3_18

Binding M50_T15_E229_actor_3_18 additionally requires the exact authenticated actor/event and source row M50_T15. eligible_M50_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T15 = true and self.current_state = "Admission" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T16_E441_actor_5_19

Binding M50_T16_E441_actor_5_19 additionally requires the exact authenticated actor/event and source row M50_T16. eligible_M50_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T16 = true and self.current_state = "Admission" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T17_E224_actor_8_20

Binding M50_T17_E224_actor_8_20 additionally requires the exact authenticated actor/event and source row M50_T17. eligible_M50_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T17 = true and self.current_state = "Admitted" and self.resolved_target = "Fetching" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T18_E228_actor_8_21

Binding M50_T18_E228_actor_8_21 additionally requires the exact authenticated actor/event and source row M50_T18. eligible_M50_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T18 = true and self.current_state = "Admitted" and self.resolved_target = "TimedOut" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T19_E225_actor_9_22

Binding M50_T19_E225_actor_9_22 additionally requires the exact authenticated actor/event and source row M50_T19. eligible_M50_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T19 = true and self.current_state = "Fetching" and self.resolved_target = "Fetching" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T20_E225_actor_9_23

Binding M50_T20_E225_actor_9_23 additionally requires the exact authenticated actor/event and source row M50_T20. eligible_M50_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T20 = true and self.current_state = "Fetching" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T21_E228_actor_8_24

Binding M50_T21_E228_actor_8_24 additionally requires the exact authenticated actor/event and source row M50_T21. eligible_M50_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T21 = true and self.current_state = "Fetching" and self.resolved_target = "TimedOut" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T22_E228_actor_9_25

Binding M50_T22_E228_actor_9_25 additionally requires the exact authenticated actor/event and source row M50_T22. eligible_M50_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T22 = true and self.current_state = "Fetching" and self.resolved_target = "Incomplete" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T23_E228_actor_9_26

Binding M50_T23_E228_actor_9_26 additionally requires the exact authenticated actor/event and source row M50_T23. eligible_M50_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T23 = true and self.current_state = "Fetching" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T24_E229_actor_3_27

Binding M50_T24_E229_actor_3_27 additionally requires the exact authenticated actor/event and source row M50_T24. eligible_M50_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T24 = true and self.current_state = "Fetching" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T25_E235_actor_9_28

Binding M50_T25_E235_actor_9_28 additionally requires the exact authenticated actor/event and source row M50_T25. eligible_M50_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T25 = true and self.current_state = "Fetching" and self.resolved_target = "Held" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T26_E226_actor_10_29

Binding M50_T26_E226_actor_10_29 additionally requires the exact authenticated actor/event and source row M50_T26. eligible_M50_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T26 = true and self.current_state = "Validating" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T27_E226_actor_10_30

Binding M50_T27_E226_actor_10_30 additionally requires the exact authenticated actor/event and source row M50_T27. eligible_M50_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T27 = true and self.current_state = "Validating" and self.resolved_target = "Incomplete" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T28_E228_actor_10_31

Binding M50_T28_E228_actor_10_31 additionally requires the exact authenticated actor/event and source row M50_T28. eligible_M50_T28 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T28 = true and self.current_state = "Validating" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T29_E227_actor_4_32

Binding M50_T29_E227_actor_4_32 additionally requires the exact authenticated actor/event and source row M50_T29. eligible_M50_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T29 = true and self.current_state = "Publishing" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T30_E227_actor_5_33

Binding M50_T30_E227_actor_5_33 additionally requires the exact authenticated actor/event and source row M50_T30. eligible_M50_T30 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T30 = true and self.current_state = "Publishing" and self.resolved_target = "Incomplete" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T31_E228_actor_5_34

Binding M50_T31_E228_actor_5_34 additionally requires the exact authenticated actor/event and source row M50_T31. eligible_M50_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T31 = true and self.current_state = "Publishing" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_35

Binding M50_T32_E228_actor_1_35 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Requested" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_36

Binding M50_T32_E228_actor_1_36 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "CacheLookup" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_37

Binding M50_T32_E228_actor_1_37 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Miss" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_38

Binding M50_T32_E228_actor_1_38 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Expired" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_39

Binding M50_T32_E228_actor_1_39 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Invalidated" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_40

Binding M50_T32_E228_actor_1_40 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Admission" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_41

Binding M50_T32_E228_actor_1_41 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Admitted" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_42

Binding M50_T32_E228_actor_1_42 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Fetching" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_43

Binding M50_T32_E228_actor_1_43 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Validating" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T32_E228_actor_1_44

Binding M50_T32_E228_actor_1_44 additionally requires the exact authenticated actor/event and source row M50_T32. eligible_M50_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T32 = true and self.current_state = "Publishing" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_45

Binding M50_T33_E222_actor_1_45 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "Deferred" and self.resolved_target = "Deferred" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_46

Binding M50_T33_E222_actor_1_46 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "FreshHit" and self.resolved_target = "FreshHit" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_47

Binding M50_T33_E222_actor_1_47 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_48

Binding M50_T33_E222_actor_1_48 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "Held" and self.resolved_target = "Held" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_49

Binding M50_T33_E222_actor_1_49 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "TimedOut" and self.resolved_target = "TimedOut" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_50

Binding M50_T33_E222_actor_1_50 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "Incomplete" and self.resolved_target = "Incomplete" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T33_E222_actor_1_51

Binding M50_T33_E222_actor_1_51 additionally requires the exact authenticated actor/event and source row M50_T33. eligible_M50_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T33 = true and self.current_state = "Fresh" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T34_E228_actor_11_52

Binding M50_T34_E228_actor_11_52 additionally requires the exact authenticated actor/event and source row M50_T34. eligible_M50_T34 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T34 = true and self.current_state = "Validating" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M50_T34_E228_actor_11_53

Binding M50_T34_E228_actor_11_53 additionally requires the exact authenticated actor/event and source row M50_T34. eligible_M50_T34 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M50_T34 = true and self.current_state = "Publishing" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

## Operations

### M50_T01_E222_actor_1_0

Source row M50-T01; event E222; actor Board command. Full guard: G50.1, G50.2. Effects: Create `source_attempts` row. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T01_E222_actor_1_0

### M50_T02_E222_actor_1_1

Source row M50-T02; event E222; actor Board command. Full guard: G50.1 false (operation not in the command contract). Effects: Record refusal; no dispatch. Emission: E228 (category `undeclared`). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T02_E222_actor_1_1

### M50_T03_E222_actor_2_2

Source row M50-T03; event E222; actor Source layer. Full guard: G50.3. Effects: Read cache key, no network. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T03_E222_actor_2_2

### M50_T04_E229_actor_3_3

Source row M50-T04; event E229; actor Budget controller. Full guard: G50.3 false (run deadline passed or command ceiling already spent). Effects: Record unfinished work for continuation. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T04_E229_actor_3_3

### M50_T05_E223_actor_4_4

Source row M50-T05; event E223; actor Cache (M51). Full guard: G50.4. Effects: Return `Fresh`; charge no request. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T05_E223_actor_4_4

### M50_T06_E223_actor_5_5

Source row M50-T06; event E223; actor Cache. Full guard: entry absent. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T06_E223_actor_5_5

### M50_T07_E223_actor_5_6

Source row M50-T07; event E223; actor Cache. Full guard: entry present, G50.4 false by age or by requirement. Effects: Keep the old observation as the stale candidate. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T07_E223_actor_5_6

### M50_T08_E223_actor_5_7

Source row M50-T08; event E223; actor Cache. Full guard: entry Dirty, wrong namespace, future timestamp or invalid generation. Effects: Old observation is not a stale candidate when it is invalid; a Dirty one may be shown only under `DisplayWithin`. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T08_E223_actor_5_7

### M50_T09_E228_actor_5_8

Source row M50-T09; event E228; actor Cache. Full guard: cache unreadable. Effects: Return `Unavailable(Failed)`. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T09_E228_actor_5_8

### M50_T10_M50_internal_actor_2_9

Source row M50-T10; event M50-internal; actor Source layer. Full guard: G50.5 (policy allows a live read; a cache-only caller does not). Effects: Ask M51 for the refresh claim, then M53 for a reservation. Emission: E440 through M51. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T10_M50_internal_actor_2_9

### M50_T10_M50_internal_actor_2_10

Source row M50-T10; event M50-internal; actor Source layer. Full guard: G50.5 (policy allows a live read; a cache-only caller does not). Effects: Ask M51 for the refresh claim, then M53 for a reservation. Emission: E440 through M51. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T10_M50_internal_actor_2_10

### M50_T10_M50_internal_actor_2_11

Source row M50-T10; event M50-internal; actor Source layer. Full guard: G50.5 (policy allows a live read; a cache-only caller does not). Effects: Ask M51 for the refresh claim, then M53 for a reservation. Emission: E440 through M51. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T10_M50_internal_actor_2_11

### M50_T11_E229_actor_2_12

Source row M50-T11; event E229; actor Source layer. Full guard: G50.5 false (cache-only policy, for example the controller's workspace read). Effects: Name the missing fact and the next eligible refresh. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T11_E229_actor_2_12

### M50_T11_E229_actor_2_13

Source row M50-T11; event E229; actor Source layer. Full guard: G50.5 false (cache-only policy, for example the controller's workspace read). Effects: Name the missing fact and the next eligible refresh. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T11_E229_actor_2_13

### M50_T11_E229_actor_2_14

Source row M50-T11; event E229; actor Source layer. Full guard: G50.5 false (cache-only policy, for example the controller's workspace read). Effects: Name the missing fact and the next eligible refresh. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T11_E229_actor_2_14

### M50_T12_E223_actor_5_15

Source row M50-T12; event E223; actor Cache. Full guard: another process published while this one waited for the claim (G51.2) and G50.4. Effects: Release wait; no request. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T12_E223_actor_5_15

### M50_T13_E232_actor_6_16

Source row M50-T13; event E232; actor Quota gate (M53). Full guard: G50.6. Effects: Hold reservation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T13_E232_actor_6_16

### M50_T14_E233_actor_7_17

Source row M50-T14; event E233; actor Quota gate. Full guard: hold reason from M52. Effects: Return `Held` with retry time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T14_E233_actor_7_17

### M50_T15_E229_actor_3_18

Source row M50-T15; event E229; actor Budget controller. Full guard: command ceiling for this source exhausted, or minimum cost exceeds remaining allowance. Effects: Persist continuation or dirty work list. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T15_E229_actor_3_18

### M50_T16_E441_actor_5_19

Source row M50-T16; event E441; actor Cache. Full guard: claim not obtained within its bounded wait. Effects: none. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T16_E441_actor_5_19

### M50_T17_E224_actor_8_20

Source row M50-T17; event E224; actor Source adapter. Full guard: G50.3. Effects: Dispatch exactly one request per reservation. Emission: E224. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T17_E224_actor_8_20

### M50_T18_E228_actor_8_21

Source row M50-T18; event E228; actor Source adapter. Full guard: G50.3 false before dispatch. Effects: Release reservation unspent (M53 Expired). Emission: E228, E442. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T18_E228_actor_8_21

### M50_T19_E225_actor_9_22

Source row M50-T19; event E225; actor Provider adapter. Full guard: continuation present, G50.7. Effects: New reservation per further page through M53; independently keyed positive facts may be stored (T1 4.4). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T19_E225_actor_9_22

### M50_T20_E225_actor_9_23

Source row M50-T20; event E225; actor Provider adapter. Full guard: no continuation. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T20_E225_actor_9_23

### M50_T21_E228_actor_8_24

Source row M50-T21; event E228; actor Source adapter. Full guard: request or aggregate deadline expired. Effects: Cancel and reap the request; M53 settles it Uncertain. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T21_E228_actor_8_24

### M50_T22_E228_actor_9_25

Source row M50-T22; event E228; actor Provider adapter. Full guard: missing cursor, repeated cursor, page bound reached or missing alias. Effects: Never replace a complete cached snapshot. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T22_E228_actor_9_25

### M50_T23_E228_actor_9_26

Source row M50-T23; event E228; actor Provider adapter. Full guard: none. Effects: none. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T23_E228_actor_9_26

### M50_T24_E229_actor_3_27

Source row M50-T24; event E229; actor Budget controller. Full guard: G50.7 false (no budget for the next page). Effects: Store continuation separately from the last successful watermark. Emission: E229. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T24_E229_actor_3_27

### M50_T25_E235_actor_9_28

Source row M50-T25; event E235; actor Provider adapter. Full guard: provider rate limit on this request. Effects: M52 enters ServerBackoff. Emission: E235. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T25_E235_actor_9_28

### M50_T26_E226_actor_10_29

Source row M50-T26; event E226; actor Source validator. Full guard: coverage Complete. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T26_E226_actor_10_29

### M50_T27_E226_actor_10_30

Source row M50-T27; event E226; actor Source validator. Full guard: coverage Partial. Effects: Per-entity results returned as a `Batch` with gaps named. Emission: E228 (category `gap`). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T27_E226_actor_10_30

### M50_T28_E228_actor_10_31

Source row M50-T28; event E228; actor Source validator. Full guard: payload malformed. Effects: none. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T28_E228_actor_10_31

### M50_T29_E227_actor_4_32

Source row M50-T29; event E227; actor Cache (M51). Full guard: G51.3 (generation unchanged). Effects: Return `Fresh`. Emission: E227. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T29_E227_actor_4_32

### M50_T30_E227_actor_5_33

Source row M50-T30; event E227; actor Cache. Full guard: G51.3 false (a writer advanced the generation). Effects: Refuse cache publication and authoritative FreshComplete/FreshPositive return. Return Unavailable(Superseded); only DisplayWithin may receive explicitly dated stale history with generation conflict. Emission: E441 (superseded). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T30_E227_actor_5_33

### M50_T31_E228_actor_5_34

Source row M50-T31; event E228; actor Cache. Full guard: store write failed. Effects: Value is not returned as Fresh. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T31_E228_actor_5_34

### M50_T32_E228_actor_1_35

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_35

### M50_T32_E228_actor_1_36

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_36

### M50_T32_E228_actor_1_37

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_37

### M50_T32_E228_actor_1_38

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_38

### M50_T32_E228_actor_1_39

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_39

### M50_T32_E228_actor_1_40

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_40

### M50_T32_E228_actor_1_41

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_41

### M50_T32_E228_actor_1_42

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_42

### M50_T32_E228_actor_1_43

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_43

### M50_T32_E228_actor_1_44

Source row M50-T32; event E228; actor Board command. Full guard: the run ended or was interrupted. Effects: Reap subprocess; settle or mark Uncertain in M53; release claim. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T32_E228_actor_1_44

### M50_T33_E222_actor_1_45

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_45

### M50_T33_E222_actor_1_46

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_46

### M50_T33_E222_actor_1_47

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_47

### M50_T33_E222_actor_1_48

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_48

### M50_T33_E222_actor_1_49

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_49

### M50_T33_E222_actor_1_50

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_50

### M50_T33_E222_actor_1_51

Source row M50-T33; event E222; actor Board command. Full guard: duplicate. Effects: Return the recorded result; no second dispatch. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T33_E222_actor_1_51

### M50_T34_E228_actor_11_52

Source row M50-T34; event E228; actor Observation supervisor. Full guard: interrupted run; no terminal result committed. Effects: Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T34_E228_actor_11_52

### M50_T34_E228_actor_11_53

Source row M50-T34; event E228; actor Observation supervisor. Full guard: interrupted run; no terminal result committed. Effects: Preserve attempt and claim evidence; release only proven unspent reservation; never dispatch on recovery. Emission: E228. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M50_T34_E228_actor_11_53

## States

| State | Description |
|---|---|
| Requested | Initial. Meaning and obligations defined by Transition decisions. |
| CacheLookup | Meaning and obligations defined by Transition decisions. |
| Deferred | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| FreshHit | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Miss | Meaning and obligations defined by Transition decisions. |
| Expired | Meaning and obligations defined by Transition decisions. |
| Invalidated | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Admission | Meaning and obligations defined by Transition decisions. |
| Admitted | Meaning and obligations defined by Transition decisions. |
| Held | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Fetching | Meaning and obligations defined by Transition decisions. |
| TimedOut | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Incomplete | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Publishing | Meaning and obligations defined by Transition decisions. |
| Fresh | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Requested | Requested | M50_T01_E222_actor_1_0 | Qualified_M50_T01_E222_actor_1_0 | |
| Requested | Failed | M50_T02_E222_actor_1_1 | Qualified_M50_T02_E222_actor_1_1 | |
| Requested | CacheLookup | M50_T03_E222_actor_2_2 | Qualified_M50_T03_E222_actor_2_2 | |
| Requested | Deferred | M50_T04_E229_actor_3_3 | Qualified_M50_T04_E229_actor_3_3 | |
| CacheLookup | FreshHit | M50_T05_E223_actor_4_4 | Qualified_M50_T05_E223_actor_4_4 | |
| CacheLookup | Miss | M50_T06_E223_actor_5_5 | Qualified_M50_T06_E223_actor_5_5 | |
| CacheLookup | Expired | M50_T07_E223_actor_5_6 | Qualified_M50_T07_E223_actor_5_6 | |
| CacheLookup | Invalidated | M50_T08_E223_actor_5_7 | Qualified_M50_T08_E223_actor_5_7 | |
| CacheLookup | Failed | M50_T09_E228_actor_5_8 | Qualified_M50_T09_E228_actor_5_8 | |
| Miss | Admission | M50_T10_M50_internal_actor_2_9 | Qualified_M50_T10_M50_internal_actor_2_9 | |
| Expired | Admission | M50_T10_M50_internal_actor_2_10 | Qualified_M50_T10_M50_internal_actor_2_10 | |
| Invalidated | Admission | M50_T10_M50_internal_actor_2_11 | Qualified_M50_T10_M50_internal_actor_2_11 | |
| Miss | Deferred | M50_T11_E229_actor_2_12 | Qualified_M50_T11_E229_actor_2_12 | |
| Expired | Deferred | M50_T11_E229_actor_2_13 | Qualified_M50_T11_E229_actor_2_13 | |
| Invalidated | Deferred | M50_T11_E229_actor_2_14 | Qualified_M50_T11_E229_actor_2_14 | |
| Admission | FreshHit | M50_T12_E223_actor_5_15 | Qualified_M50_T12_E223_actor_5_15 | |
| Admission | Admitted | M50_T13_E232_actor_6_16 | Qualified_M50_T13_E232_actor_6_16 | |
| Admission | Held | M50_T14_E233_actor_7_17 | Qualified_M50_T14_E233_actor_7_17 | |
| Admission | Deferred | M50_T15_E229_actor_3_18 | Qualified_M50_T15_E229_actor_3_18 | |
| Admission | Deferred | M50_T16_E441_actor_5_19 | Qualified_M50_T16_E441_actor_5_19 | |
| Admitted | Fetching | M50_T17_E224_actor_8_20 | Qualified_M50_T17_E224_actor_8_20 | |
| Admitted | TimedOut | M50_T18_E228_actor_8_21 | Qualified_M50_T18_E228_actor_8_21 | |
| Fetching | Fetching | M50_T19_E225_actor_9_22 | Qualified_M50_T19_E225_actor_9_22 | |
| Fetching | Validating | M50_T20_E225_actor_9_23 | Qualified_M50_T20_E225_actor_9_23 | |
| Fetching | TimedOut | M50_T21_E228_actor_8_24 | Qualified_M50_T21_E228_actor_8_24 | |
| Fetching | Incomplete | M50_T22_E228_actor_9_25 | Qualified_M50_T22_E228_actor_9_25 | |
| Fetching | Failed | M50_T23_E228_actor_9_26 | Qualified_M50_T23_E228_actor_9_26 | |
| Fetching | Deferred | M50_T24_E229_actor_3_27 | Qualified_M50_T24_E229_actor_3_27 | |
| Fetching | Held | M50_T25_E235_actor_9_28 | Qualified_M50_T25_E235_actor_9_28 | |
| Validating | Publishing | M50_T26_E226_actor_10_29 | Qualified_M50_T26_E226_actor_10_29 | |
| Validating | Incomplete | M50_T27_E226_actor_10_30 | Qualified_M50_T27_E226_actor_10_30 | |
| Validating | Failed | M50_T28_E228_actor_10_31 | Qualified_M50_T28_E228_actor_10_31 | |
| Publishing | Fresh | M50_T29_E227_actor_4_32 | Qualified_M50_T29_E227_actor_4_32 | |
| Publishing | Incomplete | M50_T30_E227_actor_5_33 | Qualified_M50_T30_E227_actor_5_33 | |
| Publishing | Failed | M50_T31_E228_actor_5_34 | Qualified_M50_T31_E228_actor_5_34 | |
| Requested | Failed | M50_T32_E228_actor_1_35 | Qualified_M50_T32_E228_actor_1_35 | |
| CacheLookup | Failed | M50_T32_E228_actor_1_36 | Qualified_M50_T32_E228_actor_1_36 | |
| Miss | Failed | M50_T32_E228_actor_1_37 | Qualified_M50_T32_E228_actor_1_37 | |
| Expired | Failed | M50_T32_E228_actor_1_38 | Qualified_M50_T32_E228_actor_1_38 | |
| Invalidated | Failed | M50_T32_E228_actor_1_39 | Qualified_M50_T32_E228_actor_1_39 | |
| Admission | Failed | M50_T32_E228_actor_1_40 | Qualified_M50_T32_E228_actor_1_40 | |
| Admitted | Failed | M50_T32_E228_actor_1_41 | Qualified_M50_T32_E228_actor_1_41 | |
| Fetching | Failed | M50_T32_E228_actor_1_42 | Qualified_M50_T32_E228_actor_1_42 | |
| Validating | Failed | M50_T32_E228_actor_1_43 | Qualified_M50_T32_E228_actor_1_43 | |
| Publishing | Failed | M50_T32_E228_actor_1_44 | Qualified_M50_T32_E228_actor_1_44 | |
| Deferred | Deferred | M50_T33_E222_actor_1_45 | Qualified_M50_T33_E222_actor_1_45 | |
| FreshHit | FreshHit | M50_T33_E222_actor_1_46 | Qualified_M50_T33_E222_actor_1_46 | |
| Failed | Failed | M50_T33_E222_actor_1_47 | Qualified_M50_T33_E222_actor_1_47 | |
| Held | Held | M50_T33_E222_actor_1_48 | Qualified_M50_T33_E222_actor_1_48 | |
| TimedOut | TimedOut | M50_T33_E222_actor_1_49 | Qualified_M50_T33_E222_actor_1_49 | |
| Incomplete | Incomplete | M50_T33_E222_actor_1_50 | Qualified_M50_T33_E222_actor_1_50 | |
| Fresh | Fresh | M50_T33_E222_actor_1_51 | Qualified_M50_T33_E222_actor_1_51 | |
| Validating | Failed | M50_T34_E228_actor_11_52 | Qualified_M50_T34_E228_actor_11_52 | |
| Publishing | Failed | M50_T34_E228_actor_11_53 | Qualified_M50_T34_E228_actor_11_53 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082 uses the ordinary SQLite ledger for Board source reads. D083 and D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 34 source decision rows, 17 states and 54 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Board command; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Source layer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Budget controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Cache (M51); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Cache; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Quota gate (M53); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Quota gate; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Source adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Provider adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Source validator; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_11: slot profile Observation supervisor; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
