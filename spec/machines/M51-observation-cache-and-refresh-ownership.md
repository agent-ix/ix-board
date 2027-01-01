---
id: M51
title: "Observation cache and refresh ownership"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/dev-team/E006
  - type: consumes
    target: ix://agent-ix/dev-team/E008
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
    target: ix://agent-ix/ix-board/E440
  - type: consumes
    target: ix://agent-ix/ix-board/E441
  - type: raises
    target: ix://agent-ix/dev-team/E002
  - type: raises
    target: ix://agent-ix/ix-board/E227
  - type: raises
    target: ix://agent-ix/ix-board/E230
  - type: raises
    target: ix://agent-ix/ix-board/E440
  - type: raises
    target: ix://agent-ix/ix-board/E441
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M51-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Absent",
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
    },
    {
      "id": "actor_13",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_14",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M51_T01_E440_actor_1_0",
      "operation": "M51_T01_E440_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M51_T01_E440_actor_1_1",
      "operation": "M51_T01_E440_actor_1_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M51_T01_E440_actor_1_2",
      "operation": "M51_T01_E440_actor_1_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M51_T02_E440_actor_2_3",
      "operation": "M51_T02_E440_actor_2_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T02_E440_actor_2_4",
      "operation": "M51_T02_E440_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T02_E440_actor_2_5",
      "operation": "M51_T02_E440_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T03_E224_actor_3_6",
      "operation": "M51_T03_E224_actor_3_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E224",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T04_E441_actor_3_7",
      "operation": "M51_T04_E441_actor_3_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T04_E441_actor_8_8",
      "operation": "M51_T04_E441_actor_8_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T05_E441_actor_3_9",
      "operation": "M51_T05_E441_actor_3_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T05_E441_actor_8_10",
      "operation": "M51_T05_E441_actor_8_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T06_E225_actor_5_11",
      "operation": "M51_T06_E225_actor_5_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E225",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T07_E226_actor_6_12",
      "operation": "M51_T07_E226_actor_6_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T08_E226_actor_6_13",
      "operation": "M51_T08_E226_actor_6_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T09_E226_actor_6_14",
      "operation": "M51_T09_E226_actor_6_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T09_E226_actor_6_15",
      "operation": "M51_T09_E226_actor_6_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T10_E228_actor_7_16",
      "operation": "M51_T10_E228_actor_7_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T10_E229_actor_7_17",
      "operation": "M51_T10_E229_actor_7_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T11_E228_actor_7_18",
      "operation": "M51_T11_E228_actor_7_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T11_E229_actor_7_19",
      "operation": "M51_T11_E229_actor_7_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_20",
      "operation": "M51_T12_E441_actor_8_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_21",
      "operation": "M51_T12_E441_actor_8_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_22",
      "operation": "M51_T12_E441_actor_8_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_23",
      "operation": "M51_T12_E441_actor_8_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_24",
      "operation": "M51_T12_E441_actor_8_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T12_E441_actor_8_25",
      "operation": "M51_T12_E441_actor_8_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T13_E227_actor_9_26",
      "operation": "M51_T13_E227_actor_9_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E227"
      ]
    },
    {
      "id": "M51_T14_E002_actor_10_27",
      "operation": "M51_T14_E002_actor_10_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_10",
      "permitted_effects": [],
      "emitted_events": [
        "ix://agent-ix/dev-team/E002"
      ]
    },
    {
      "id": "M51_T15_E230_actor_11_28",
      "operation": "M51_T15_E230_actor_11_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T15_E230_actor_11_29",
      "operation": "M51_T15_E230_actor_11_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T15_E230_actor_11_30",
      "operation": "M51_T15_E230_actor_11_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T15_E230_actor_11_31",
      "operation": "M51_T15_E230_actor_11_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T15_E230_actor_11_32",
      "operation": "M51_T15_E230_actor_11_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T16_E006_actor_5_38",
      "operation": "M51_T16_E006_actor_5_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E006",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T16_E008_actor_5_39",
      "operation": "M51_T16_E008_actor_5_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E008",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T17_E226_actor_6_40",
      "operation": "M51_T17_E226_actor_6_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T18_E228_actor_7_41",
      "operation": "M51_T18_E228_actor_7_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T18_E229_actor_7_42",
      "operation": "M51_T18_E229_actor_7_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E229",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T19_E440_actor_2_43",
      "operation": "M51_T19_E440_actor_2_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E440",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E440"
      ]
    },
    {
      "id": "M51_T20_E441_actor_9_44",
      "operation": "M51_T20_E441_actor_9_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E441",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M51_T21_E230_actor_13_45",
      "operation": "M51_T21_E230_actor_13_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_46",
      "operation": "M51_T21_E230_actor_13_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_47",
      "operation": "M51_T21_E230_actor_13_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_48",
      "operation": "M51_T21_E230_actor_13_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_49",
      "operation": "M51_T21_E230_actor_13_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_50",
      "operation": "M51_T21_E230_actor_13_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_51",
      "operation": "M51_T21_E230_actor_13_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_52",
      "operation": "M51_T21_E230_actor_13_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_53",
      "operation": "M51_T21_E230_actor_13_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T21_E230_actor_13_54",
      "operation": "M51_T21_E230_actor_13_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E230",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "M51_T22_E227_actor_9_55",
      "operation": "M51_T22_E227_actor_9_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_56",
      "operation": "M51_T22_E227_actor_9_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_57",
      "operation": "M51_T22_E227_actor_9_57",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_58",
      "operation": "M51_T22_E227_actor_9_58",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_59",
      "operation": "M51_T22_E227_actor_9_59",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_60",
      "operation": "M51_T22_E227_actor_9_60",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_61",
      "operation": "M51_T22_E227_actor_9_61",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_62",
      "operation": "M51_T22_E227_actor_9_62",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_63",
      "operation": "M51_T22_E227_actor_9_63",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E227_actor_9_64",
      "operation": "M51_T22_E227_actor_9_64",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_65",
      "operation": "M51_T22_E226_actor_9_65",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_66",
      "operation": "M51_T22_E226_actor_9_66",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_67",
      "operation": "M51_T22_E226_actor_9_67",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_68",
      "operation": "M51_T22_E226_actor_9_68",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_69",
      "operation": "M51_T22_E226_actor_9_69",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_70",
      "operation": "M51_T22_E226_actor_9_70",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_71",
      "operation": "M51_T22_E226_actor_9_71",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_72",
      "operation": "M51_T22_E226_actor_9_72",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_73",
      "operation": "M51_T22_E226_actor_9_73",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T22_E226_actor_9_74",
      "operation": "M51_T22_E226_actor_9_74",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E226",
      "actor": "actor_9",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M51_T23_E228_actor_14_75",
      "operation": "M51_T23_E228_actor_14_75",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T23_E228_actor_14_76",
      "operation": "M51_T23_E228_actor_14_76",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T23_E228_actor_14_77",
      "operation": "M51_T23_E228_actor_14_77",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_78",
      "operation": "M51_T24_E227_actor_9_78",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_79",
      "operation": "M51_T24_E227_actor_9_79",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_80",
      "operation": "M51_T24_E227_actor_9_80",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_81",
      "operation": "M51_T24_E227_actor_9_81",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_82",
      "operation": "M51_T24_E227_actor_9_82",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_83",
      "operation": "M51_T24_E227_actor_9_83",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_84",
      "operation": "M51_T24_E227_actor_9_84",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_85",
      "operation": "M51_T24_E227_actor_9_85",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_86",
      "operation": "M51_T24_E227_actor_9_86",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    },
    {
      "id": "M51_T24_E227_actor_9_87",
      "operation": "M51_T24_E227_actor_9_87",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E227",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M51-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E441"
      ]
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M51_T01_E440_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T01_E440_actor_1_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T01_E440_actor_1_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T02_E440_actor_2_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T02_E440_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T02_E440_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T03_E224_actor_3_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T04_E441_actor_3_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T04_E441_actor_8_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T05_E441_actor_3_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T05_E441_actor_8_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T06_E225_actor_5_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T07_E226_actor_6_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T08_E226_actor_6_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T09_E226_actor_6_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T09_E226_actor_6_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T10_E228_actor_7_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T10_E229_actor_7_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T11_E228_actor_7_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T11_E229_actor_7_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T12_E441_actor_8_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T13_E227_actor_9_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T14_E002_actor_10_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T15_E230_actor_11_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T15_E230_actor_11_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T15_E230_actor_11_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T15_E230_actor_11_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T15_E230_actor_11_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T16_E006_actor_5_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T16_E008_actor_5_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T17_E226_actor_6_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T18_E228_actor_7_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T18_E229_actor_7_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T19_E440_actor_2_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T20_E441_actor_9_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T21_E230_actor_13_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_57",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_58",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_59",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_60",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_61",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_62",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_63",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E227_actor_9_64",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_65",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_66",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_67",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_68",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_69",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_70",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_71",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_72",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_73",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T22_E226_actor_9_74",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T23_E228_actor_14_75",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T23_E228_actor_14_76",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T23_E228_actor_14_77",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_78",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_79",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_80",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_81",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_82",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_83",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_84",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_85",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_86",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M51_T24_E227_actor_9_87",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M51-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "freshness",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E227",
      "expires_as": "ix://agent-ix/dev-team/E002",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E441",
        "ix://agent-ix/ix-board/E230"
      ]
    },
    {
      "id": "claim",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E440",
      "expires_as": "ix://agent-ix/ix-board/E441",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E441",
        "ix://agent-ix/ix-board/E230"
      ]
    }
  ]
}
---
# M51. Observation cache and refresh ownership

New SPEC for SWM-1561. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board cache (`src/cache/`, SQLite `~/.cache/ix-board/linear.sqlite3`). **Subject:** one resource projection, keyed by source namespace, resource kind, resource ID and projection version. **Spec home:** `ix-board/spec/machines/observation-cache/`. **Initial:** Absent. **Terminal:** none for the resource. A refresh claim ends on publication, refusal, expiry or supersession.

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> RefreshClaimed: E440
    Fresh --> Expired: E002
    Fresh --> Dirty: E230
    Expired --> RefreshClaimed: E440
    Expired --> Dirty: E230
    Dirty --> Verifying: E006 or E008
    Dirty --> RefreshClaimed: E440 repair
    RefreshClaimed --> Refreshing: E224
    RefreshClaimed --> Absent: E441 no prior
    RefreshClaimed --> Expired: E441 prior kept
    RefreshClaimed --> Dirty: E230
    Refreshing --> Published: E226 same generation
    Refreshing --> Superseded: E226 generation moved
    Refreshing --> Unavailable: E228 no prior
    Refreshing --> Expired: E228 prior kept
    Verifying --> Published: E226
    Verifying --> Dirty: E228
    Published --> Fresh: E227
    Superseded --> Dirty: E441
    Unavailable --> RefreshClaimed: E440
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M51-T01 | Absent, Expired, Unavailable | E440 `cache.refresh_claimed` | Source layer for one run | G51.1 | RefreshClaimed | Insert `source_refresh_claims` row with owner, generation, expiry | E440 |
| M51-T02 | Absent, Expired, Unavailable | E440 attempted | Source layer | G51.1 false (another live claim) | unchanged | Caller waits, bounded; then re-reads the key (M50-T12) | none |
| M51-T03 | RefreshClaimed | E224 `source.fetch_started` | Claim owner | claim still owned and unexpired | Refreshing | Network read with no SQLite transaction open | none |
| M51-T04 | RefreshClaimed | E441 `cache.refresh_claim_ended` (released, held, deferred or expired before fetch) | Claim owner or claim clock | prior complete observation exists | Expired | Delete claim; prior observation stays | E441 |
| M51-T05 | RefreshClaimed | E441 | same | no prior observation | Absent | Delete claim | E441 |
| M51-T06 | Refreshing | E225 `source.page_received` | Provider adapter | independently keyed positive fact | Refreshing | Store that fact under its own key; enumeration stays incomplete | none |
| M51-T07 | Refreshing | E226 `source.validated` | Source validator | G51.3 and coverage Complete | Published | One transaction: write payload, provider revision, time, coverage; keep generation | none |
| M51-T08 | Refreshing | E226 | Source validator | G51.3 false | Superseded | Do not publish or return as authoritative Fresh. Only an explicitly dated DisplayWithin result may survive; current authority requires a new qualified generation read | E441 (superseded) |
| M51-T09 | Refreshing | E226 | Source validator | coverage Partial | Expired or Absent (as T04, T05) | No publication of the projection | E441 |
| M51-T10 | Refreshing | E228 `source.failed` or E229 `source.deferred` | Source adapter | prior complete observation exists | Expired | Record failed refresh and cause; prior keeps its original timestamp | E441 |
| M51-T11 | Refreshing | E228 or E229 | Source adapter | no prior observation, or cache error | Unavailable | Record cause | E441 |
| M51-T12 | Refreshing, RefreshClaimed | E441 (claim expired; owner process gone) | Claim clock | claim expiry passed | Expired, Absent or Unavailable by prior | Another process may claim | E441 |
| M51-T13 | Published | E227 `source.published` | Cache | transaction committed | Fresh | Delete claim | E227 |
| M51-T14 | Fresh | E002 `evidence.expired` | Source clock | age exceeds the projection's freshness policy | Expired | none | E002 |
| M51-T15 | Fresh, Expired, RefreshClaimed, Refreshing, Unavailable | E230 `cache.invalidated` | Authorized mutation adapter | G51.4; before the relevant mutation | Dirty | Generation becomes g+1 for this key and its derived facts only | E230 |
| M51-T16 | Dirty | E006 `effect.confirmed` or E008 `effect.uncertain` | Provider adapter | the mutation that dirtied the key has returned or its response was lost | Verifying | Start the bounded verification read (purpose Verification) | none |
| M51-T17 | Verifying | E226 | Source validator | read by immutable ID confirms the state; G51.3 | Published | Write verified generation | none |
| M51-T18 | Verifying | E228 or E229 | Source adapter | verification did not complete | Dirty | Record stays dirty; other keys stay usable | none |
| M51-T19 | Dirty | E440 (purpose Repair) | Source layer | G51.1; no mutation in flight for the key | RefreshClaimed | Bounded repair read | E440 |
| M51-T20 | Superseded | E441 | Cache | automatic, same step as T08 | Dirty | Delete claim | none |
| M51-T21 | any | E230 for a namespace, schema or credential change | Cache migration | none | Absent | Row unreadable under the new identity; never imported as fresh | E230 |
| M51-T22 | any | E227 or E226 repeated for an already published generation | Cache | duplicate | unchanged | none | none |

| M51-T23 | Verifying, RefreshClaimed, Refreshing | E228 interrupted | Claim owner recovery | current owner is proven gone or claim has expired | Dirty | Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh | E441 |
| M51-T24 | any | E227 stale claimant | Cache | claim generation, owner or revision differs | unchanged | Refuse publication; preserve current pointer and evidence | E441 |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G51.1 | No unexpired claim exists for the key | `source_refresh_claims`, in one short SQLite transaction | Treat as claimed |
| G51.2 | A complete observation with a newer time than the caller's request exists | Cache row | Not present |
| G51.3 | The key's generation equals the generation read when the refresh began | Cache row, checked inside the publishing transaction | Do not publish |
| G51.4 | The invalidation names a specific entity (issue, PR, lane key); a table-wide or unpredicated invalidation is refused | Mutation adapter call | Refuse |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Freshness policy per projection (workspace 300 s, review whole-set cache retired, lead evidence 60 s, others as T1 3) | M51 | E002 |
| Refresh claim expiry | M51 | E441 |
| Bounded wait for another process's claim | M51 | E441 to the waiter |

## Behavioral invariants

1. A refresh that began at generation g publishes only at generation g.
2. A writer invalidates only the affected key and its derived facts. No statement deletes a whole table of observations.
3. A failed or uncertain write leaves its key Dirty until a bounded repair read settles it.
4. A crashed claim owner cannot block another process past the claim's expiry.
5. Negative observations are stored only with an exact scope and complete coverage, and are invalidated by a new relevant record or membership change.
6. The cache never stores credentials; cache identity includes endpoint, credential namespace, workspace identity and schema version.

## Existing code

| Code | Disposition |
|---|---|
| SQLite snapshot tables, migrations, workspace refresh lock | Kept |
| `workspace_review_records` whole-set review cache (#414) | Removed as the active read model; replaced by `review_comments`, `review_issue_state`, `review_pr_links` |
| `ControllerReviewCacheLock` (global lock across network I/O; `DELETE FROM workspace_review_records`) | Removed |
| `cache.rs` `RefreshOutcome`, `cache status` (audit 02 row 42) | Kept; outcomes become the rows above |
| `lead/evidence.rs`, `lead/reviews.rs` Relay-backed 60 s evidence | Changed: same generation rule; a transport failure is no longer returned as an absent value |
| `fleet/open_prs.rs` | Kept |

## Checks

- Reachable: Absent initial; RefreshClaimed T01; Refreshing T03; Published T07; Fresh T13; Expired T14; Dirty T15; Verifying T16; Superseded T08; Unavailable T11.
- Exits: every state has one; Published and Superseded leave in the same step that enters them.
- Events E223 to E230: E224 to E230 used. E223 `cache.lookup_completed` is this machine's output to M50 and moves nothing here.
- Not in T3's list for M51 and used: E002, E006, E008 (catalogue names M51 as an E002 consumer; E006 and E008 need M51 added), E440, E441.



## Authority dispositions

D086: protected mutation intent, execution, readback and success belong to M31. This cache only invalidates exact keys and accounts for observed generations. Claim expiry and wait bounds require a positive declared value no later than the run deadline; an absent bound forbids a refresh claim.

## Input and output closure

Catalogue events named in rows: E002, E006, E008, E224, E225, E226, E227, E228, E229, E230, E440, E441. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| cache_key | String | 0..1 |  |
| namespace | String | 0..1 |  |
| projection_version | String | 0..1 |  |
| generation | Integer | 0..1 | min: 0 |
| payload_reference | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| claim_owner | String | 0..1 |  |
| claim_expiry | Timestamp | 0..1 |  |
| mutation_in_flight | Boolean | 0..1 |  |
| eligible_M51_T01 | Boolean | 1..1 | |
| eligible_M51_T02 | Boolean | 1..1 | |
| eligible_M51_T03 | Boolean | 1..1 | |
| eligible_M51_T04 | Boolean | 1..1 | |
| eligible_M51_T05 | Boolean | 1..1 | |
| eligible_M51_T06 | Boolean | 1..1 | |
| eligible_M51_T07 | Boolean | 1..1 | |
| eligible_M51_T08 | Boolean | 1..1 | |
| eligible_M51_T09 | Boolean | 1..1 | |
| eligible_M51_T10 | Boolean | 1..1 | |
| eligible_M51_T11 | Boolean | 1..1 | |
| eligible_M51_T12 | Boolean | 1..1 | |
| eligible_M51_T13 | Boolean | 1..1 | |
| eligible_M51_T14 | Boolean | 1..1 | |
| eligible_M51_T15 | Boolean | 1..1 | |
| eligible_M51_T16 | Boolean | 1..1 | |
| eligible_M51_T17 | Boolean | 1..1 | |
| eligible_M51_T18 | Boolean | 1..1 | |
| eligible_M51_T19 | Boolean | 1..1 | |
| eligible_M51_T20 | Boolean | 1..1 | |
| eligible_M51_T21 | Boolean | 1..1 | |
| eligible_M51_T22 | Boolean | 1..1 | |
| eligible_M51_T23 | Boolean | 1..1 | |
| eligible_M51_T24 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M51_T01_E440_actor_1_0

Binding M51_T01_E440_actor_1_0 additionally requires the exact authenticated actor/event and source row M51_T01. eligible_M51_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T01 = true and self.current_state = "Absent" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T01_E440_actor_1_1

Binding M51_T01_E440_actor_1_1 additionally requires the exact authenticated actor/event and source row M51_T01. eligible_M51_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T01 = true and self.current_state = "Expired" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T01_E440_actor_1_2

Binding M51_T01_E440_actor_1_2 additionally requires the exact authenticated actor/event and source row M51_T01. eligible_M51_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T01 = true and self.current_state = "Unavailable" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T02_E440_actor_2_3

Binding M51_T02_E440_actor_2_3 additionally requires the exact authenticated actor/event and source row M51_T02. eligible_M51_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T02 = true and self.current_state = "Absent" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T02_E440_actor_2_4

Binding M51_T02_E440_actor_2_4 additionally requires the exact authenticated actor/event and source row M51_T02. eligible_M51_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T02 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T02_E440_actor_2_5

Binding M51_T02_E440_actor_2_5 additionally requires the exact authenticated actor/event and source row M51_T02. eligible_M51_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T02 = true and self.current_state = "Unavailable" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T03_E224_actor_3_6

Binding M51_T03_E224_actor_3_6 additionally requires the exact authenticated actor/event and source row M51_T03. eligible_M51_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T03 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Refreshing" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T04_E441_actor_3_7

Binding M51_T04_E441_actor_3_7 additionally requires the exact authenticated actor/event and source row M51_T04. eligible_M51_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T04 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T04_E441_actor_8_8

Binding M51_T04_E441_actor_8_8 additionally requires the exact authenticated actor/event and source row M51_T04. eligible_M51_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T04 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T05_E441_actor_3_9

Binding M51_T05_E441_actor_3_9 additionally requires the exact authenticated actor/event and source row M51_T05. eligible_M51_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T05 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T05_E441_actor_8_10

Binding M51_T05_E441_actor_8_10 additionally requires the exact authenticated actor/event and source row M51_T05. eligible_M51_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T05 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T06_E225_actor_5_11

Binding M51_T06_E225_actor_5_11 additionally requires the exact authenticated actor/event and source row M51_T06. eligible_M51_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T06 = true and self.current_state = "Refreshing" and self.resolved_target = "Refreshing" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T07_E226_actor_6_12

Binding M51_T07_E226_actor_6_12 additionally requires the exact authenticated actor/event and source row M51_T07. eligible_M51_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T07 = true and self.current_state = "Refreshing" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T08_E226_actor_6_13

Binding M51_T08_E226_actor_6_13 additionally requires the exact authenticated actor/event and source row M51_T08. eligible_M51_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T08 = true and self.current_state = "Refreshing" and self.resolved_target = "Superseded" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T09_E226_actor_6_14

Binding M51_T09_E226_actor_6_14 additionally requires the exact authenticated actor/event and source row M51_T09. eligible_M51_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T09 = true and self.current_state = "Refreshing" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T09_E226_actor_6_15

Binding M51_T09_E226_actor_6_15 additionally requires the exact authenticated actor/event and source row M51_T09. eligible_M51_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T09 = true and self.current_state = "Refreshing" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T10_E228_actor_7_16

Binding M51_T10_E228_actor_7_16 additionally requires the exact authenticated actor/event and source row M51_T10. eligible_M51_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T10 = true and self.current_state = "Refreshing" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T10_E229_actor_7_17

Binding M51_T10_E229_actor_7_17 additionally requires the exact authenticated actor/event and source row M51_T10. eligible_M51_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T10 = true and self.current_state = "Refreshing" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T11_E228_actor_7_18

Binding M51_T11_E228_actor_7_18 additionally requires the exact authenticated actor/event and source row M51_T11. eligible_M51_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T11 = true and self.current_state = "Refreshing" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T11_E229_actor_7_19

Binding M51_T11_E229_actor_7_19 additionally requires the exact authenticated actor/event and source row M51_T11. eligible_M51_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T11 = true and self.current_state = "Refreshing" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_20

Binding M51_T12_E441_actor_8_20 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_21

Binding M51_T12_E441_actor_8_21 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_22

Binding M51_T12_E441_actor_8_22 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_23

Binding M51_T12_E441_actor_8_23 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "Refreshing" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_24

Binding M51_T12_E441_actor_8_24 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "Refreshing" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T12_E441_actor_8_25

Binding M51_T12_E441_actor_8_25 additionally requires the exact authenticated actor/event and source row M51_T12. eligible_M51_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T12 = true and self.current_state = "Refreshing" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T13_E227_actor_9_26

Binding M51_T13_E227_actor_9_26 additionally requires the exact authenticated actor/event and source row M51_T13. eligible_M51_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T13 = true and self.current_state = "Published" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T14_E002_actor_10_27

Binding M51_T14_E002_actor_10_27 additionally requires the exact authenticated actor/event and source row M51_T14. eligible_M51_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T14 = true and self.current_state = "Fresh" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T15_E230_actor_11_28

Binding M51_T15_E230_actor_11_28 additionally requires the exact authenticated actor/event and source row M51_T15. eligible_M51_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T15 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T15_E230_actor_11_29

Binding M51_T15_E230_actor_11_29 additionally requires the exact authenticated actor/event and source row M51_T15. eligible_M51_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T15 = true and self.current_state = "Fresh" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T15_E230_actor_11_30

Binding M51_T15_E230_actor_11_30 additionally requires the exact authenticated actor/event and source row M51_T15. eligible_M51_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T15 = true and self.current_state = "Expired" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T15_E230_actor_11_31

Binding M51_T15_E230_actor_11_31 additionally requires the exact authenticated actor/event and source row M51_T15. eligible_M51_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T15 = true and self.current_state = "Refreshing" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T15_E230_actor_11_32

Binding M51_T15_E230_actor_11_32 additionally requires the exact authenticated actor/event and source row M51_T15. eligible_M51_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T15 = true and self.current_state = "Unavailable" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T16_E006_actor_5_38

Binding M51_T16_E006_actor_5_38 additionally requires the exact authenticated actor/event and source row M51_T16. eligible_M51_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T16 = true and self.current_state = "Dirty" and self.resolved_target = "Verifying" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T16_E008_actor_5_39

Binding M51_T16_E008_actor_5_39 additionally requires the exact authenticated actor/event and source row M51_T16. eligible_M51_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T16 = true and self.current_state = "Dirty" and self.resolved_target = "Verifying" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T17_E226_actor_6_40

Binding M51_T17_E226_actor_6_40 additionally requires the exact authenticated actor/event and source row M51_T17. eligible_M51_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T17 = true and self.current_state = "Verifying" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T18_E228_actor_7_41

Binding M51_T18_E228_actor_7_41 additionally requires the exact authenticated actor/event and source row M51_T18. eligible_M51_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T18 = true and self.current_state = "Verifying" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T18_E229_actor_7_42

Binding M51_T18_E229_actor_7_42 additionally requires the exact authenticated actor/event and source row M51_T18. eligible_M51_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T18 = true and self.current_state = "Verifying" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T19_E440_actor_2_43

Binding M51_T19_E440_actor_2_43 additionally requires the exact authenticated actor/event and source row M51_T19. eligible_M51_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T19 = true and self.current_state = "Dirty" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T20_E441_actor_9_44

Binding M51_T20_E441_actor_9_44 additionally requires the exact authenticated actor/event and source row M51_T20. eligible_M51_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T20 = true and self.current_state = "Superseded" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_45

Binding M51_T21_E230_actor_13_45 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Absent" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_46

Binding M51_T21_E230_actor_13_46 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_47

Binding M51_T21_E230_actor_13_47 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Fresh" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_48

Binding M51_T21_E230_actor_13_48 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Expired" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_49

Binding M51_T21_E230_actor_13_49 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Dirty" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_50

Binding M51_T21_E230_actor_13_50 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Verifying" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_51

Binding M51_T21_E230_actor_13_51 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Refreshing" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_52

Binding M51_T21_E230_actor_13_52 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Published" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_53

Binding M51_T21_E230_actor_13_53 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Superseded" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T21_E230_actor_13_54

Binding M51_T21_E230_actor_13_54 additionally requires the exact authenticated actor/event and source row M51_T21. eligible_M51_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T21 = true and self.current_state = "Unavailable" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_55

Binding M51_T22_E227_actor_9_55 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Absent" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_56

Binding M51_T22_E227_actor_9_56 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_57

Binding M51_T22_E227_actor_9_57 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Fresh" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_58

Binding M51_T22_E227_actor_9_58 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_59

Binding M51_T22_E227_actor_9_59 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Dirty" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_60

Binding M51_T22_E227_actor_9_60 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Verifying" and self.resolved_target = "Verifying" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_61

Binding M51_T22_E227_actor_9_61 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Refreshing" and self.resolved_target = "Refreshing" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_62

Binding M51_T22_E227_actor_9_62 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_63

Binding M51_T22_E227_actor_9_63 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Superseded" and self.resolved_target = "Superseded" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E227_actor_9_64

Binding M51_T22_E227_actor_9_64 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Unavailable" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_65

Binding M51_T22_E226_actor_9_65 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Absent" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_66

Binding M51_T22_E226_actor_9_66 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_67

Binding M51_T22_E226_actor_9_67 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Fresh" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_68

Binding M51_T22_E226_actor_9_68 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_69

Binding M51_T22_E226_actor_9_69 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Dirty" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_70

Binding M51_T22_E226_actor_9_70 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Verifying" and self.resolved_target = "Verifying" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_71

Binding M51_T22_E226_actor_9_71 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Refreshing" and self.resolved_target = "Refreshing" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_72

Binding M51_T22_E226_actor_9_72 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_73

Binding M51_T22_E226_actor_9_73 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Superseded" and self.resolved_target = "Superseded" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T22_E226_actor_9_74

Binding M51_T22_E226_actor_9_74 additionally requires the exact authenticated actor/event and source row M51_T22. eligible_M51_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T22 = true and self.current_state = "Unavailable" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T23_E228_actor_14_75

Binding M51_T23_E228_actor_14_75 additionally requires the exact authenticated actor/event and source row M51_T23. eligible_M51_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T23 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T23_E228_actor_14_76

Binding M51_T23_E228_actor_14_76 additionally requires the exact authenticated actor/event and source row M51_T23. eligible_M51_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T23 = true and self.current_state = "Verifying" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T23_E228_actor_14_77

Binding M51_T23_E228_actor_14_77 additionally requires the exact authenticated actor/event and source row M51_T23. eligible_M51_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T23 = true and self.current_state = "Refreshing" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_78

Binding M51_T24_E227_actor_9_78 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Absent" and self.resolved_target = "Absent" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_79

Binding M51_T24_E227_actor_9_79 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "RefreshClaimed" and self.resolved_target = "RefreshClaimed" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_80

Binding M51_T24_E227_actor_9_80 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Fresh" and self.resolved_target = "Fresh" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_81

Binding M51_T24_E227_actor_9_81 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_82

Binding M51_T24_E227_actor_9_82 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Dirty" and self.resolved_target = "Dirty" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_83

Binding M51_T24_E227_actor_9_83 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Verifying" and self.resolved_target = "Verifying" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_84

Binding M51_T24_E227_actor_9_84 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Refreshing" and self.resolved_target = "Refreshing" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_85

Binding M51_T24_E227_actor_9_85 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_86

Binding M51_T24_E227_actor_9_86 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Superseded" and self.resolved_target = "Superseded" and self.expected_revision = self.subject_revision
```

### Qualified_M51_T24_E227_actor_9_87

Binding M51_T24_E227_actor_9_87 additionally requires the exact authenticated actor/event and source row M51_T24. eligible_M51_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M51_T24 = true and self.current_state = "Unavailable" and self.resolved_target = "Unavailable" and self.expected_revision = self.subject_revision
```

## Operations

### M51_T01_E440_actor_1_0

Source row M51-T01; event E440; actor Source layer for one run. Full guard: G51.1. Effects: Insert `source_refresh_claims` row with owner, generation, expiry. Emission: E440. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T01_E440_actor_1_0

### M51_T01_E440_actor_1_1

Source row M51-T01; event E440; actor Source layer for one run. Full guard: G51.1. Effects: Insert `source_refresh_claims` row with owner, generation, expiry. Emission: E440. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T01_E440_actor_1_1

### M51_T01_E440_actor_1_2

Source row M51-T01; event E440; actor Source layer for one run. Full guard: G51.1. Effects: Insert `source_refresh_claims` row with owner, generation, expiry. Emission: E440. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T01_E440_actor_1_2

### M51_T02_E440_actor_2_3

Source row M51-T02; event E440; actor Source layer. Full guard: G51.1 false (another live claim). Effects: Caller waits, bounded; then re-reads the key (M50-T12). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T02_E440_actor_2_3

### M51_T02_E440_actor_2_4

Source row M51-T02; event E440; actor Source layer. Full guard: G51.1 false (another live claim). Effects: Caller waits, bounded; then re-reads the key (M50-T12). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T02_E440_actor_2_4

### M51_T02_E440_actor_2_5

Source row M51-T02; event E440; actor Source layer. Full guard: G51.1 false (another live claim). Effects: Caller waits, bounded; then re-reads the key (M50-T12). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T02_E440_actor_2_5

### M51_T03_E224_actor_3_6

Source row M51-T03; event E224; actor Claim owner. Full guard: claim still owned and unexpired. Effects: Network read with no SQLite transaction open. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T03_E224_actor_3_6

### M51_T04_E441_actor_3_7

Source row M51-T04; event E441; actor Claim owner. Full guard: prior complete observation exists. Effects: Delete claim; prior observation stays. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T04_E441_actor_3_7

### M51_T04_E441_actor_8_8

Source row M51-T04; event E441; actor Claim clock. Full guard: prior complete observation exists. Effects: Delete claim; prior observation stays. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T04_E441_actor_8_8

### M51_T05_E441_actor_3_9

Source row M51-T05; event E441; actor Claim owner. Full guard: no prior observation. Effects: Delete claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T05_E441_actor_3_9

### M51_T05_E441_actor_8_10

Source row M51-T05; event E441; actor Claim clock. Full guard: no prior observation. Effects: Delete claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T05_E441_actor_8_10

### M51_T06_E225_actor_5_11

Source row M51-T06; event E225; actor Provider adapter. Full guard: independently keyed positive fact. Effects: Store that fact under its own key; enumeration stays incomplete. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T06_E225_actor_5_11

### M51_T07_E226_actor_6_12

Source row M51-T07; event E226; actor Source validator. Full guard: G51.3 and coverage Complete. Effects: One transaction: write payload, provider revision, time, coverage; keep generation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T07_E226_actor_6_12

### M51_T08_E226_actor_6_13

Source row M51-T08; event E226; actor Source validator. Full guard: G51.3 false. Effects: Do not publish or return as authoritative Fresh. Only an explicitly dated DisplayWithin result may survive; current authority requires a new qualified generation read. Emission: E441 (superseded). Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T08_E226_actor_6_13

### M51_T09_E226_actor_6_14

Source row M51-T09; event E226; actor Source validator. Full guard: coverage Partial. Effects: No publication of the projection. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T09_E226_actor_6_14

### M51_T09_E226_actor_6_15

Source row M51-T09; event E226; actor Source validator. Full guard: coverage Partial. Effects: No publication of the projection. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T09_E226_actor_6_15

### M51_T10_E228_actor_7_16

Source row M51-T10; event E228; actor Source adapter. Full guard: prior complete observation exists. Effects: Record failed refresh and cause; prior keeps its original timestamp. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T10_E228_actor_7_16

### M51_T10_E229_actor_7_17

Source row M51-T10; event E229; actor Source adapter. Full guard: prior complete observation exists. Effects: Record failed refresh and cause; prior keeps its original timestamp. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T10_E229_actor_7_17

### M51_T11_E228_actor_7_18

Source row M51-T11; event E228; actor Source adapter. Full guard: no prior observation, or cache error. Effects: Record cause. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T11_E228_actor_7_18

### M51_T11_E229_actor_7_19

Source row M51-T11; event E229; actor Source adapter. Full guard: no prior observation, or cache error. Effects: Record cause. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T11_E229_actor_7_19

### M51_T12_E441_actor_8_20

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_20

### M51_T12_E441_actor_8_21

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_21

### M51_T12_E441_actor_8_22

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_22

### M51_T12_E441_actor_8_23

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_23

### M51_T12_E441_actor_8_24

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_24

### M51_T12_E441_actor_8_25

Source row M51-T12; event E441; actor Claim clock. Full guard: claim expiry passed. Effects: Another process may claim. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T12_E441_actor_8_25

### M51_T13_E227_actor_9_26

Source row M51-T13; event E227; actor Cache. Full guard: transaction committed. Effects: Delete claim. Emission: E227. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T13_E227_actor_9_26

### M51_T14_E002_actor_10_27

Source row M51-T14; event E002; actor Source clock. Full guard: age exceeds the projection's freshness policy. Effects: none. Emission: E002. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T14_E002_actor_10_27

### M51_T15_E230_actor_11_28

Source row M51-T15; event E230; actor Authorized mutation adapter. Full guard: G51.4; before the relevant mutation. Effects: Generation becomes g+1 for this key and its derived facts only. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T15_E230_actor_11_28

### M51_T15_E230_actor_11_29

Source row M51-T15; event E230; actor Authorized mutation adapter. Full guard: G51.4; before the relevant mutation. Effects: Generation becomes g+1 for this key and its derived facts only. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T15_E230_actor_11_29

### M51_T15_E230_actor_11_30

Source row M51-T15; event E230; actor Authorized mutation adapter. Full guard: G51.4; before the relevant mutation. Effects: Generation becomes g+1 for this key and its derived facts only. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T15_E230_actor_11_30

### M51_T15_E230_actor_11_31

Source row M51-T15; event E230; actor Authorized mutation adapter. Full guard: G51.4; before the relevant mutation. Effects: Generation becomes g+1 for this key and its derived facts only. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T15_E230_actor_11_31

### M51_T15_E230_actor_11_32

Source row M51-T15; event E230; actor Authorized mutation adapter. Full guard: G51.4; before the relevant mutation. Effects: Generation becomes g+1 for this key and its derived facts only. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T15_E230_actor_11_32

### M51_T16_E006_actor_5_38

Source row M51-T16; event E006; actor Provider adapter. Full guard: the mutation that dirtied the key has returned or its response was lost. Effects: Start the bounded verification read (purpose Verification). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T16_E006_actor_5_38

### M51_T16_E008_actor_5_39

Source row M51-T16; event E008; actor Provider adapter. Full guard: the mutation that dirtied the key has returned or its response was lost. Effects: Start the bounded verification read (purpose Verification). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T16_E008_actor_5_39

### M51_T17_E226_actor_6_40

Source row M51-T17; event E226; actor Source validator. Full guard: read by immutable ID confirms the state; G51.3. Effects: Write verified generation. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T17_E226_actor_6_40

### M51_T18_E228_actor_7_41

Source row M51-T18; event E228; actor Source adapter. Full guard: verification did not complete. Effects: Record stays dirty; other keys stay usable. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T18_E228_actor_7_41

### M51_T18_E229_actor_7_42

Source row M51-T18; event E229; actor Source adapter. Full guard: verification did not complete. Effects: Record stays dirty; other keys stay usable. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T18_E229_actor_7_42

### M51_T19_E440_actor_2_43

Source row M51-T19; event E440; actor Source layer. Full guard: G51.1; no mutation in flight for the key. Effects: Bounded repair read. Emission: E440. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T19_E440_actor_2_43

### M51_T20_E441_actor_9_44

Source row M51-T20; event E441; actor Cache. Full guard: automatic, same step as T08. Effects: Delete claim. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T20_E441_actor_9_44

### M51_T21_E230_actor_13_45

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_45

### M51_T21_E230_actor_13_46

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_46

### M51_T21_E230_actor_13_47

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_47

### M51_T21_E230_actor_13_48

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_48

### M51_T21_E230_actor_13_49

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_49

### M51_T21_E230_actor_13_50

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_50

### M51_T21_E230_actor_13_51

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_51

### M51_T21_E230_actor_13_52

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_52

### M51_T21_E230_actor_13_53

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_53

### M51_T21_E230_actor_13_54

Source row M51-T21; event E230; actor Cache migration. Full guard: none. Effects: Row unreadable under the new identity; never imported as fresh. Emission: E230. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T21_E230_actor_13_54

### M51_T22_E227_actor_9_55

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_55

### M51_T22_E227_actor_9_56

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_56

### M51_T22_E227_actor_9_57

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_57

### M51_T22_E227_actor_9_58

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_58

### M51_T22_E227_actor_9_59

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_59

### M51_T22_E227_actor_9_60

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_60

### M51_T22_E227_actor_9_61

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_61

### M51_T22_E227_actor_9_62

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_62

### M51_T22_E227_actor_9_63

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_63

### M51_T22_E227_actor_9_64

Source row M51-T22; event E227; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E227_actor_9_64

### M51_T22_E226_actor_9_65

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_65

### M51_T22_E226_actor_9_66

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_66

### M51_T22_E226_actor_9_67

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_67

### M51_T22_E226_actor_9_68

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_68

### M51_T22_E226_actor_9_69

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_69

### M51_T22_E226_actor_9_70

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_70

### M51_T22_E226_actor_9_71

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_71

### M51_T22_E226_actor_9_72

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_72

### M51_T22_E226_actor_9_73

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_73

### M51_T22_E226_actor_9_74

Source row M51-T22; event E226; actor Cache. Full guard: duplicate. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T22_E226_actor_9_74

### M51_T23_E228_actor_14_75

Source row M51-T23; event E228; actor Claim owner recovery. Full guard: current owner is proven gone or claim has expired. Effects: Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T23_E228_actor_14_75

### M51_T23_E228_actor_14_76

Source row M51-T23; event E228; actor Claim owner recovery. Full guard: current owner is proven gone or claim has expired. Effects: Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T23_E228_actor_14_76

### M51_T23_E228_actor_14_77

Source row M51-T23; event E228; actor Claim owner recovery. Full guard: current owner is proven gone or claim has expired. Effects: Preserve generation and old complete payload as dated evidence; release the expired claim; require repair before Fresh. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T23_E228_actor_14_77

### M51_T24_E227_actor_9_78

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_78

### M51_T24_E227_actor_9_79

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_79

### M51_T24_E227_actor_9_80

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_80

### M51_T24_E227_actor_9_81

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_81

### M51_T24_E227_actor_9_82

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_82

### M51_T24_E227_actor_9_83

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_83

### M51_T24_E227_actor_9_84

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_84

### M51_T24_E227_actor_9_85

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_85

### M51_T24_E227_actor_9_86

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_86

### M51_T24_E227_actor_9_87

Source row M51-T24; event E227; actor Cache. Full guard: claim generation, owner or revision differs. Effects: Refuse publication; preserve current pointer and evidence. Emission: E441. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M51_T24_E227_actor_9_87

## States

| State | Description |
|---|---|
| Absent | Initial. Meaning and obligations defined by Transition decisions. |
| RefreshClaimed | Meaning and obligations defined by Transition decisions. |
| Fresh | Meaning and obligations defined by Transition decisions. |
| Expired | Meaning and obligations defined by Transition decisions. |
| Dirty | Meaning and obligations defined by Transition decisions. |
| Verifying | Meaning and obligations defined by Transition decisions. |
| Refreshing | Meaning and obligations defined by Transition decisions. |
| Published | Meaning and obligations defined by Transition decisions. |
| Superseded | Meaning and obligations defined by Transition decisions. |
| Unavailable | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Absent | RefreshClaimed | M51_T01_E440_actor_1_0 | Qualified_M51_T01_E440_actor_1_0 | |
| Expired | RefreshClaimed | M51_T01_E440_actor_1_1 | Qualified_M51_T01_E440_actor_1_1 | |
| Unavailable | RefreshClaimed | M51_T01_E440_actor_1_2 | Qualified_M51_T01_E440_actor_1_2 | |
| Absent | Absent | M51_T02_E440_actor_2_3 | Qualified_M51_T02_E440_actor_2_3 | |
| Expired | Expired | M51_T02_E440_actor_2_4 | Qualified_M51_T02_E440_actor_2_4 | |
| Unavailable | Unavailable | M51_T02_E440_actor_2_5 | Qualified_M51_T02_E440_actor_2_5 | |
| RefreshClaimed | Refreshing | M51_T03_E224_actor_3_6 | Qualified_M51_T03_E224_actor_3_6 | |
| RefreshClaimed | Expired | M51_T04_E441_actor_3_7 | Qualified_M51_T04_E441_actor_3_7 | |
| RefreshClaimed | Expired | M51_T04_E441_actor_8_8 | Qualified_M51_T04_E441_actor_8_8 | |
| RefreshClaimed | Absent | M51_T05_E441_actor_3_9 | Qualified_M51_T05_E441_actor_3_9 | |
| RefreshClaimed | Absent | M51_T05_E441_actor_8_10 | Qualified_M51_T05_E441_actor_8_10 | |
| Refreshing | Refreshing | M51_T06_E225_actor_5_11 | Qualified_M51_T06_E225_actor_5_11 | |
| Refreshing | Published | M51_T07_E226_actor_6_12 | Qualified_M51_T07_E226_actor_6_12 | |
| Refreshing | Superseded | M51_T08_E226_actor_6_13 | Qualified_M51_T08_E226_actor_6_13 | |
| Refreshing | Absent | M51_T09_E226_actor_6_14 | Qualified_M51_T09_E226_actor_6_14 | |
| Refreshing | Expired | M51_T09_E226_actor_6_15 | Qualified_M51_T09_E226_actor_6_15 | |
| Refreshing | Expired | M51_T10_E228_actor_7_16 | Qualified_M51_T10_E228_actor_7_16 | |
| Refreshing | Expired | M51_T10_E229_actor_7_17 | Qualified_M51_T10_E229_actor_7_17 | |
| Refreshing | Unavailable | M51_T11_E228_actor_7_18 | Qualified_M51_T11_E228_actor_7_18 | |
| Refreshing | Unavailable | M51_T11_E229_actor_7_19 | Qualified_M51_T11_E229_actor_7_19 | |
| RefreshClaimed | Absent | M51_T12_E441_actor_8_20 | Qualified_M51_T12_E441_actor_8_20 | |
| RefreshClaimed | Expired | M51_T12_E441_actor_8_21 | Qualified_M51_T12_E441_actor_8_21 | |
| RefreshClaimed | Unavailable | M51_T12_E441_actor_8_22 | Qualified_M51_T12_E441_actor_8_22 | |
| Refreshing | Absent | M51_T12_E441_actor_8_23 | Qualified_M51_T12_E441_actor_8_23 | |
| Refreshing | Expired | M51_T12_E441_actor_8_24 | Qualified_M51_T12_E441_actor_8_24 | |
| Refreshing | Unavailable | M51_T12_E441_actor_8_25 | Qualified_M51_T12_E441_actor_8_25 | |
| Published | Fresh | M51_T13_E227_actor_9_26 | Qualified_M51_T13_E227_actor_9_26 | |
| Fresh | Expired | M51_T14_E002_actor_10_27 | Qualified_M51_T14_E002_actor_10_27 | |
| RefreshClaimed | Dirty | M51_T15_E230_actor_11_28 | Qualified_M51_T15_E230_actor_11_28 | |
| Fresh | Dirty | M51_T15_E230_actor_11_29 | Qualified_M51_T15_E230_actor_11_29 | |
| Expired | Dirty | M51_T15_E230_actor_11_30 | Qualified_M51_T15_E230_actor_11_30 | |
| Refreshing | Dirty | M51_T15_E230_actor_11_31 | Qualified_M51_T15_E230_actor_11_31 | |
| Unavailable | Dirty | M51_T15_E230_actor_11_32 | Qualified_M51_T15_E230_actor_11_32 | |
| Dirty | Verifying | M51_T16_E006_actor_5_38 | Qualified_M51_T16_E006_actor_5_38 | |
| Dirty | Verifying | M51_T16_E008_actor_5_39 | Qualified_M51_T16_E008_actor_5_39 | |
| Verifying | Published | M51_T17_E226_actor_6_40 | Qualified_M51_T17_E226_actor_6_40 | |
| Verifying | Dirty | M51_T18_E228_actor_7_41 | Qualified_M51_T18_E228_actor_7_41 | |
| Verifying | Dirty | M51_T18_E229_actor_7_42 | Qualified_M51_T18_E229_actor_7_42 | |
| Dirty | RefreshClaimed | M51_T19_E440_actor_2_43 | Qualified_M51_T19_E440_actor_2_43 | |
| Superseded | Dirty | M51_T20_E441_actor_9_44 | Qualified_M51_T20_E441_actor_9_44 | |
| Absent | Absent | M51_T21_E230_actor_13_45 | Qualified_M51_T21_E230_actor_13_45 | |
| RefreshClaimed | Absent | M51_T21_E230_actor_13_46 | Qualified_M51_T21_E230_actor_13_46 | |
| Fresh | Absent | M51_T21_E230_actor_13_47 | Qualified_M51_T21_E230_actor_13_47 | |
| Expired | Absent | M51_T21_E230_actor_13_48 | Qualified_M51_T21_E230_actor_13_48 | |
| Dirty | Absent | M51_T21_E230_actor_13_49 | Qualified_M51_T21_E230_actor_13_49 | |
| Verifying | Absent | M51_T21_E230_actor_13_50 | Qualified_M51_T21_E230_actor_13_50 | |
| Refreshing | Absent | M51_T21_E230_actor_13_51 | Qualified_M51_T21_E230_actor_13_51 | |
| Published | Absent | M51_T21_E230_actor_13_52 | Qualified_M51_T21_E230_actor_13_52 | |
| Superseded | Absent | M51_T21_E230_actor_13_53 | Qualified_M51_T21_E230_actor_13_53 | |
| Unavailable | Absent | M51_T21_E230_actor_13_54 | Qualified_M51_T21_E230_actor_13_54 | |
| Absent | Absent | M51_T22_E227_actor_9_55 | Qualified_M51_T22_E227_actor_9_55 | |
| RefreshClaimed | RefreshClaimed | M51_T22_E227_actor_9_56 | Qualified_M51_T22_E227_actor_9_56 | |
| Fresh | Fresh | M51_T22_E227_actor_9_57 | Qualified_M51_T22_E227_actor_9_57 | |
| Expired | Expired | M51_T22_E227_actor_9_58 | Qualified_M51_T22_E227_actor_9_58 | |
| Dirty | Dirty | M51_T22_E227_actor_9_59 | Qualified_M51_T22_E227_actor_9_59 | |
| Verifying | Verifying | M51_T22_E227_actor_9_60 | Qualified_M51_T22_E227_actor_9_60 | |
| Refreshing | Refreshing | M51_T22_E227_actor_9_61 | Qualified_M51_T22_E227_actor_9_61 | |
| Published | Published | M51_T22_E227_actor_9_62 | Qualified_M51_T22_E227_actor_9_62 | |
| Superseded | Superseded | M51_T22_E227_actor_9_63 | Qualified_M51_T22_E227_actor_9_63 | |
| Unavailable | Unavailable | M51_T22_E227_actor_9_64 | Qualified_M51_T22_E227_actor_9_64 | |
| Absent | Absent | M51_T22_E226_actor_9_65 | Qualified_M51_T22_E226_actor_9_65 | |
| RefreshClaimed | RefreshClaimed | M51_T22_E226_actor_9_66 | Qualified_M51_T22_E226_actor_9_66 | |
| Fresh | Fresh | M51_T22_E226_actor_9_67 | Qualified_M51_T22_E226_actor_9_67 | |
| Expired | Expired | M51_T22_E226_actor_9_68 | Qualified_M51_T22_E226_actor_9_68 | |
| Dirty | Dirty | M51_T22_E226_actor_9_69 | Qualified_M51_T22_E226_actor_9_69 | |
| Verifying | Verifying | M51_T22_E226_actor_9_70 | Qualified_M51_T22_E226_actor_9_70 | |
| Refreshing | Refreshing | M51_T22_E226_actor_9_71 | Qualified_M51_T22_E226_actor_9_71 | |
| Published | Published | M51_T22_E226_actor_9_72 | Qualified_M51_T22_E226_actor_9_72 | |
| Superseded | Superseded | M51_T22_E226_actor_9_73 | Qualified_M51_T22_E226_actor_9_73 | |
| Unavailable | Unavailable | M51_T22_E226_actor_9_74 | Qualified_M51_T22_E226_actor_9_74 | |
| RefreshClaimed | Dirty | M51_T23_E228_actor_14_75 | Qualified_M51_T23_E228_actor_14_75 | |
| Verifying | Dirty | M51_T23_E228_actor_14_76 | Qualified_M51_T23_E228_actor_14_76 | |
| Refreshing | Dirty | M51_T23_E228_actor_14_77 | Qualified_M51_T23_E228_actor_14_77 | |
| Absent | Absent | M51_T24_E227_actor_9_78 | Qualified_M51_T24_E227_actor_9_78 | |
| RefreshClaimed | RefreshClaimed | M51_T24_E227_actor_9_79 | Qualified_M51_T24_E227_actor_9_79 | |
| Fresh | Fresh | M51_T24_E227_actor_9_80 | Qualified_M51_T24_E227_actor_9_80 | |
| Expired | Expired | M51_T24_E227_actor_9_81 | Qualified_M51_T24_E227_actor_9_81 | |
| Dirty | Dirty | M51_T24_E227_actor_9_82 | Qualified_M51_T24_E227_actor_9_82 | |
| Verifying | Verifying | M51_T24_E227_actor_9_83 | Qualified_M51_T24_E227_actor_9_83 | |
| Refreshing | Refreshing | M51_T24_E227_actor_9_84 | Qualified_M51_T24_E227_actor_9_84 | |
| Published | Published | M51_T24_E227_actor_9_85 | Qualified_M51_T24_E227_actor_9_85 | |
| Superseded | Superseded | M51_T24_E227_actor_9_86 | Qualified_M51_T24_E227_actor_9_86 | |
| Unavailable | Unavailable | M51_T24_E227_actor_9_87 | Qualified_M51_T24_E227_actor_9_87 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082 uses the ordinary SQLite ledger for Board source reads. D083 and D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 24 source decision rows, 10 states and 88 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Actor names and authority resolution

- actor_1: slot profile Source layer for one run; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Source layer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Claim owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Provider adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Source validator; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Source adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Claim clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Cache; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Source clock; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_11: slot profile Authorized mutation adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_13: slot profile Cache migration; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_14: slot profile Claim owner recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.
