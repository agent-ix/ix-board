---
id: M55
title: "Event ingestion and replay"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E002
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
    target: ix://agent-ix/ix-board/E228
  - type: consumes
    target: ix://agent-ix/ix-board/E237
  - type: consumes
    target: ix://agent-ix/ix-board/E238
  - type: consumes
    target: ix://agent-ix/ix-board/E239
  - type: consumes
    target: ix://agent-ix/ix-board/E240
  - type: consumes
    target: ix://agent-ix/ix-board/E241
  - type: consumes
    target: ix://agent-ix/dev-team/E243
  - type: consumes
    target: ix://agent-ix/dev-team/E244
  - type: consumes
    target: ix://agent-ix/dev-team/E248
  - type: consumes
    target: ix://agent-ix/ix-board/E444
  - type: consumes
    target: ix://agent-ix/ix-board/E445
  - type: consumes
    target: ix://agent-ix/ix-board/M55-internal
  - type: raises
    target: ix://agent-ix/dev-team/E003
  - type: consumes
    target: ix://agent-ix/ix-board/E161
  - type: consumes
    target: ix://agent-ix/dev-team/E211
  - type: raises
    target: ix://agent-ix/ix-board/E237
  - type: raises
    target: ix://agent-ix/ix-board/E238
  - type: raises
    target: ix://agent-ix/ix-board/E240
  - type: raises
    target: ix://agent-ix/ix-board/E241
  - type: raises
    target: ix://agent-ix/ix-board/E444
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M55-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Open",
  "terminal_states": [
    "Stopped"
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
      "id": "actor_12",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_13",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_14",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    },
    {
      "id": "actor_15",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M55_T01_E240_actor_1_0",
      "operation": "M55_T01_E240_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T01_E240_actor_1_1",
      "operation": "M55_T01_E240_actor_1_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T02_M55_internal_actor_1_2",
      "operation": "M55_T02_M55_internal_actor_1_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M55_T03_E238_actor_1_3",
      "operation": "M55_T03_E238_actor_1_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E238",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E238"
      ]
    },
    {
      "id": "M55_T04_M55_internal_actor_2_4",
      "operation": "M55_T04_M55_internal_actor_2_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T05_E444_actor_2_5",
      "operation": "M55_T05_E444_actor_2_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E444",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E444"
      ]
    },
    {
      "id": "M55_T06_E003_actor_2_6",
      "operation": "M55_T06_E003_actor_2_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E003",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M55_T07_M55_internal_actor_2_7",
      "operation": "M55_T07_M55_internal_actor_2_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_2",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M55_T08_M55_internal_actor_2_8",
      "operation": "M55_T08_M55_internal_actor_2_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E237"
      ]
    },
    {
      "id": "M55_T09_M55_internal_actor_2_9",
      "operation": "M55_T09_M55_internal_actor_2_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E240"
      ]
    },
    {
      "id": "M55_T10_M55_internal_actor_2_10",
      "operation": "M55_T10_M55_internal_actor_2_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T11_M55_internal_actor_3_11",
      "operation": "M55_T11_M55_internal_actor_3_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T12_M55_internal_actor_3_12",
      "operation": "M55_T12_M55_internal_actor_3_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T13_E237_actor_1_13",
      "operation": "M55_T13_E237_actor_1_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E237",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E237"
      ]
    },
    {
      "id": "M55_T14_M55_internal_actor_12_14",
      "operation": "M55_T14_M55_internal_actor_12_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T15_M55_internal_actor_1_15",
      "operation": "M55_T15_M55_internal_actor_1_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_1",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M55_T16_E239_actor_1_16",
      "operation": "M55_T16_E239_actor_1_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E239",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T17_E228_actor_5_17",
      "operation": "M55_T17_E228_actor_5_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T18_E009_actor_6_18",
      "operation": "M55_T18_E009_actor_6_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E009",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_7_19",
      "operation": "M55_T19_E445_actor_7_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_7_20",
      "operation": "M55_T19_E445_actor_7_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_8_21",
      "operation": "M55_T19_E445_actor_8_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_8_22",
      "operation": "M55_T19_E445_actor_8_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_9_23",
      "operation": "M55_T19_E445_actor_9_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T19_E445_actor_9_24",
      "operation": "M55_T19_E445_actor_9_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E445",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T20_E241_actor_2_25",
      "operation": "M55_T20_E241_actor_2_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E241",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E241"
      ]
    },
    {
      "id": "M55_T21_E238_actor_2_26",
      "operation": "M55_T21_E238_actor_2_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E238",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E241"
      ]
    },
    {
      "id": "M55_T22_M55_internal_actor_10_27",
      "operation": "M55_T22_M55_internal_actor_10_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M55-internal",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E004_actor_11_28",
      "operation": "M55_T23_E004_actor_11_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E004",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E004_actor_11_29",
      "operation": "M55_T23_E004_actor_11_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E004",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E005_actor_11_30",
      "operation": "M55_T23_E005_actor_11_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E005",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E005_actor_11_31",
      "operation": "M55_T23_E005_actor_11_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E005",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E006_actor_11_32",
      "operation": "M55_T23_E006_actor_11_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E006",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E006_actor_11_33",
      "operation": "M55_T23_E006_actor_11_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E006",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E007_actor_11_34",
      "operation": "M55_T23_E007_actor_11_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E007",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E007_actor_11_35",
      "operation": "M55_T23_E007_actor_11_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E007",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E008_actor_11_36",
      "operation": "M55_T23_E008_actor_11_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E008",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E008_actor_11_37",
      "operation": "M55_T23_E008_actor_11_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E008",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E001_actor_11_38",
      "operation": "M55_T23_E001_actor_11_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E001",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E001_actor_11_39",
      "operation": "M55_T23_E001_actor_11_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E001",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E002_actor_11_40",
      "operation": "M55_T23_E002_actor_11_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T23_E002_actor_11_41",
      "operation": "M55_T23_E002_actor_11_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E002",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T24_E240_actor_12_42",
      "operation": "M55_T24_E240_actor_12_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T24_E240_actor_12_43",
      "operation": "M55_T24_E240_actor_12_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_44",
      "operation": "M55_T25_E228_actor_13_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_45",
      "operation": "M55_T25_E228_actor_13_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_46",
      "operation": "M55_T25_E228_actor_13_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_47",
      "operation": "M55_T25_E228_actor_13_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_48",
      "operation": "M55_T25_E228_actor_13_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_13_49",
      "operation": "M55_T25_E228_actor_13_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_50",
      "operation": "M55_T25_E228_actor_14_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_51",
      "operation": "M55_T25_E228_actor_14_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_52",
      "operation": "M55_T25_E228_actor_14_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_53",
      "operation": "M55_T25_E228_actor_14_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_54",
      "operation": "M55_T25_E228_actor_14_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T25_E228_actor_14_55",
      "operation": "M55_T25_E228_actor_14_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E228",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_56",
      "operation": "M55_T26_E240_actor_2_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_57",
      "operation": "M55_T26_E240_actor_2_57",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_58",
      "operation": "M55_T26_E240_actor_2_58",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_59",
      "operation": "M55_T26_E240_actor_2_59",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_60",
      "operation": "M55_T26_E240_actor_2_60",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_61",
      "operation": "M55_T26_E240_actor_2_61",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_62",
      "operation": "M55_T26_E240_actor_2_62",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_63",
      "operation": "M55_T26_E240_actor_2_63",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_64",
      "operation": "M55_T26_E240_actor_2_64",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_65",
      "operation": "M55_T26_E240_actor_2_65",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_66",
      "operation": "M55_T26_E240_actor_2_66",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T26_E240_actor_2_67",
      "operation": "M55_T26_E240_actor_2_67",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_68",
      "operation": "M55_T27_E240_actor_15_68",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_69",
      "operation": "M55_T27_E240_actor_15_69",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_70",
      "operation": "M55_T27_E240_actor_15_70",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_71",
      "operation": "M55_T27_E240_actor_15_71",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_72",
      "operation": "M55_T27_E240_actor_15_72",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_73",
      "operation": "M55_T27_E240_actor_15_73",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_74",
      "operation": "M55_T27_E240_actor_15_74",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_75",
      "operation": "M55_T27_E240_actor_15_75",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_76",
      "operation": "M55_T27_E240_actor_15_76",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_77",
      "operation": "M55_T27_E240_actor_15_77",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_78",
      "operation": "M55_T27_E240_actor_15_78",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M55_T27_E240_actor_15_79",
      "operation": "M55_T27_E240_actor_15_79",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E240",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M55-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M55_T01_E240_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T01_E240_actor_1_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T02_M55_internal_actor_1_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T03_E238_actor_1_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T04_M55_internal_actor_2_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T05_E444_actor_2_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T06_E003_actor_2_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T07_M55_internal_actor_2_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T08_M55_internal_actor_2_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T09_M55_internal_actor_2_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T10_M55_internal_actor_2_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T11_M55_internal_actor_3_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M55-owner-disposition",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T12_M55_internal_actor_3_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M55-owner-disposition",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T13_E237_actor_1_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T14_M55_internal_actor_12_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T15_M55_internal_actor_1_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T16_E239_actor_1_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T17_E228_actor_5_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T18_E009_actor_6_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_7_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_7_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_8_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_8_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_9_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T19_E445_actor_9_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T20_E241_actor_2_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T21_E238_actor_2_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T22_M55_internal_actor_10_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E004_actor_11_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E004_actor_11_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E005_actor_11_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E005_actor_11_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E006_actor_11_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E006_actor_11_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E007_actor_11_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E007_actor_11_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E008_actor_11_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E008_actor_11_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E001_actor_11_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E001_actor_11_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E002_actor_11_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T23_E002_actor_11_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T24_E240_actor_12_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T24_E240_actor_12_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_13_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T25_E228_actor_14_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_57",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_58",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_59",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_60",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_61",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_62",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_63",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_64",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_65",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_66",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T26_E240_actor_2_67",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_68",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_69",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_70",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_71",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_72",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_73",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_74",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_75",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_76",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_77",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_78",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M55_T27_E240_actor_15_79",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M55-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "gap",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E238",
      "expires_as": "ix://agent-ix/dev-team/E248",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E239"
      ]
    },
    {
      "id": "ingest",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/dev-team/E243",
      "expires_as": "ix://agent-ix/dev-team/E244",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E239"
      ]
    }
  ]
}
---
# M55. Event ingestion and replay

New SPEC for SWM-1565. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

**Owner:** Board factory journal (`factory/event.rs`, `model.rs`, `fold.rs`, `advance.rs`, `ingest/`). **Subject:** one source stream (plan, repo, tracker, review, build, token, lane, controller, factory, log; plus relay receipts, relay activity and ix-flow) or one replay interval. **Spec home:** `ix-board/spec/machines/event-journal/`. **Initial:** Open. **Terminal:** Stopped (a completed replay, or a retired stream).

The states Reading to Folding are the fixed order of work on one batch of input. Current is the resting state.

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Reading: input available
    Current --> Reading: input available
    Reading --> Validating: batch read
    Reading --> Gap: E238
    Validating --> Deduplicating: valid
    Validating --> Conflict: E003
    Validating --> Deduplicating: E444 rejected item skipped
    Deduplicating --> Appending: new events
    Deduplicating --> Current: all duplicates with committed projection/move receipts
    Appending --> Folding: E240
    Appending --> Current: append failed, cursor unchanged
    Folding --> Current: E237
    Gap --> Resuming: repair read
    Resuming --> Reading: E239
    Conflict --> Resuming: E009
    Current --> Replaying: E445
    Open --> Replaying: E445
    Replaying --> Stopped: E241
    Current --> Stopped: stream retired
    Stopped --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M55-T01 | Open, Current | any admitted catalogue domain fact/provider record, excluding E240 append receipts | Ingestion controller | stream cursor (M54) is Committed or Reading | Reading | Read one bounded batch from the cursor | none |
| M55-T02 | Reading | batch read | Ingestion controller | G55.3 | Validating | none | none |
| M55-T03 | Reading | E238 `source.gap_detected` | Ingestion controller | G55.3 false: sequence or interval missing, or the source read failed (E228) | Gap | Append the gap as a journal fact; dependent projections are marked incomplete for the interval; request append, with E240 issued solely by journal stage A | E238 |
| M55-T04 | Validating | (per event) | Journal | G55.1, G55.2, G55.5 | Deduplicating | Decode through the versioned decoder into the catalogue event (mapping below) | none |
| M55-T05 | Validating | E444 `journal.event_rejected` | Journal | G55.1 false (unknown kind for that source) or G55.2 false (producer not permitted for the kind) or G55.5 false (unknown model revision) | Deduplicating for the rest of the batch | The rejected record is kept in a rejected-input table with its cause; it is never appended and never moves a case | E444 |
| M55-T06 | Validating | E003 `evidence.conflicted` | Journal | same event ID with different content, or two sources disagree about one subject revision; preserve original conflict observation for M32 qualification | Conflict | Append the original conflict as a journal fact; stop only this stream prefix; supply original competing records to M32 for its separate classification/occurrence. M55 issues no E211; E240 remains solely stage A | E003 |
| M55-T07 | Deduplicating | (per event) | Journal | G55.4 (event ID not yet appended) | Appending | none | none |
| M55-T08 | Deduplicating | (per event) | Journal | All exact duplicates already have durable accepted/refused disposition checkpoints at their original model/evidence cuts | Current | Return existing append sequences and dispositions; advance cursor only under G55.6 stage C. A duplicate with missing stage B must enter Folding through T24 | E237 |
| M55-T09 | Appending | local append transaction committed | Journal | G55.6 stage A | Folding | Atomically append immutable batch facts, sequence, original model revision, original evidence cut and decision-input references. Do not move source cursor or case projection in stage A | E240 per original fact, from Journal only |
| M55-T10 | Appending | append transaction failed | Journal | none | Current | Cursor unchanged; the batch is read again next time | none |
| M55-T11 | Folding | (per appended event) | Journal fold | Original owning decision accepts at the original cut; original_owner_decision_current; G55.6 stage B; no journal disposition checkpoint already committed | Folding | Read the original owning decision/commit and, for a case move, original M29 E161/outbox identity; atomically checkpoint only its exact journal projection, original cut/source, pre/post case revision and move key. M31 proof is required only for its protected move. No case decision, second E161 or provider effect is issued by folding | none |
| M55-T12 | Folding | (per appended event) | Journal fold | Verified original owner disposition refuses, blocks or is unknown at its original cut; original_owner_refusal_current; G55.6 stage B | Folding | Atomically retain the fact and exact original owner refusal/block/unknown reason and cut in its journal disposition checkpoint; no case move or E211. Missing accepted-decision readback remains unresolved stage B, not this completed disposition; later evidence requires a new causal event | none |
| M55-T13 | Folding | E237 `source.cursor_committed` | Ingestion controller | G55.6 stage C: every fact in exact contiguous batch prefix has a durable stage-B disposition | Current | Atomically advance source cursor/checkpoint to that fully disposed prefix; no cursor can outrun a missing projection or refusal checkpoint | E237 |
| M55-T14 | Folding | process interrupted | Journal recovery | At the next start after interruption at any stage; recovery can read authoritative append/disposition/cursor checkpoints | Current | Resume A only for absent facts, B for appended-but-undisposed facts, C only for fully disposed prefix. A committed move/disposition is never applied twice | none |
| M55-T15 | Gap | repair read started (M54-T13 or T14) | Ingestion controller | none | Resuming | none | none |
| M55-T16 | Resuming | E239 `source.resumed` | Ingestion controller | authenticated M54 receipt for the original stream, scope, generation, repaired interval and watermark with complete A/B prefix | Reading | Retain the scoped receipt and clear only the matching interval | none |
| M55-T17 | Resuming | E228 | Source adapter | repair read failed | Gap | Gap stays open and visible | none |
| M55-T18 | Conflict | E009 `effect.reconciled` | Reconciliation controller (M32) | the conflict has a recorded verified outcome | Resuming | Append the outcome; resume from the conflicting position; request append, with E240 issued solely by journal stage A | none |
| M55-T19 | Open, Current | E445 `journal.replay_requested` | Operator, qualification harness (M76) or Ingestion controller | interval and model revision pinned; exact operator/M76 request or Board start-up trigger | Replaying | Read the journal only; build a separate projection; no live effect, no intent, no cursor change | none |
| M55-T20 | Replaying | E241 `journal.replay_completed` | Journal | whole interval read | Stopped | Return the projection and its coverage; compare with the live projection when asked | E241 |
| M55-T21 | Replaying | E238 or journal read failure | Journal | interval incomplete | Stopped | Result carries partial coverage; it is not a reproduced history | E241 with coverage partial |
| M55-T22 | Current | stream retired (source removed from the program) | Program owner | none | Stopped | Cursor kept as history | none |
| M55-T23 | Open, Current | E001 `evidence.observed`, E002, E004 to E008 | Owning adapters | as T04 | Reading | These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A | none |

| M55-T24 | Folding, Appending | E240 recovery | Journal recovery | Stage A append exists but any stage B disposition/case checkpoint is missing | Folding | Resume missing original-cut folds by immutable event/subject/move key; never skip projection because append identity already exists | none |
| M55-T25 | Reading, Validating, Deduplicating, Appending, Folding, Replaying | E228 cancelled | Ingestion supervisor or replay supervisor | explicit run cancellation | Current | Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage | none |
| M55-T26 | any | E240 concurrent writer | Journal | expected stream/case revision stale | unchanged | Refuse commit; reload committed facts before bounded retry; no overwrite | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G55.1 | The event kind is in the closed list for its source (`EventKind::parse(source, name)` today; the catalogue after decoding) | Model revision's event list | Reject (T05) |
| G55.2 | The producer identity is the one the catalogue names for that event | Event envelope (T3 4.2) | Reject |
| G55.3 | The batch continues the stream's order with no missing sequence or interval | Stream cursor (M54) | Gap |
| G55.4 | No event with this event ID is in the journal | Journal index | Treat as duplicate only on an exact content match; otherwise Conflict |
| G55.5 | The subject is exact (kind, ID, revision) and the model revision is known to this build | Envelope; built-in model list | Reject |
| G55.6 | Stages A/B/C below are atomic individually: A appends facts and original cuts; B atomically checkpoints the journal projection of a verified original owner disposition/move, never a second owning decision; C advances only a fully disposed contiguous prefix | Authoritative journal, case/checkpoint store; verified transactional/CAS adapter | Keep journal cursor/projection at its last checkpoints; the owning case may already have committed, so recover its original-key receipt without another decision |

## Decoding existing protocols into the catalogue

T3 6.14 says each existing protocol is kept and translated. This is the translation as far as the material decides it. "Discriminator" means the decoder needs a payload field to pick the event.

**Board `factory::EventKind` (48 kinds, `factory/model.rs`):**

| Source | Existing kind | Catalogue event | Note |
|---|---|---|---|
| plan | `item_added` | E026 `plan.item_added` | |
| plan | `activity_recorded` | E001 `evidence.observed` | fact key `plan.activity`; it records a fact and moves nothing |
| plan | `owner_recorded` | Retained M01 intake, M03 program, M04 validation or governing disposition, M05 claim or joint spend, or M06 Change original | The typed owner record and its exact ProgramStore reference publish atomically. Only the matching owner can issue it. An observation, ordinary activity, plan document or replay cannot grant authority or synthesize an original. The program pins the ordered owner record digest. Dispatch follows durable intent and recovery reads the original under the same key. Emission requires compatible program and journal readers. |
| plan | `handoff_recorded` | E001 | typed before/after is evidence; action/adoption mapping remains unqualified (D079) |
| plan | `moved` | original E161 `turn.move_recorded` readback only | Require exact original M29 decision/commit/outbox identity. A historic name/target state alone remains inert E001 until its actual owning legacy codec/receipt is qualified; never reconstruct or publish E161/E038–E049 |
| plan | `assigned` | E039 `change.assigned` | |
| plan | `order_set` | E027 `plan.order_set` | |
| plan | `waits_set` | E028 `plan.constraints_set` | discriminator: waits |
| plan | `radius_set` | E028 | discriminator: radius |
| plan | `verify_set` | E028 | discriminator: verification |
| plan | `dispatch_recorded` | E217 `batch.dispatched` | FR-088 binds batch, lane and stage; no child E154 (D080) |
| plan | `reconciled` | E009 `effect.reconciled` | |
| plan | `hold_set` | E030 `plan.hold_changed` | discriminator: set |
| plan | `hold_released` | E030 | discriminator: released |
| plan | `record_taken_back` | E049 `change.returned` | with E078 `assignment.withdrawn` when an assignment existed |
| repo | `pull_opened` | E185 | |
| repo | `draft_changed` | E186 | |
| repo | `pushed` | E187 | |
| repo | `pull_merged` | E201 | |
| repo | `pull_closed` | E188 `repo.status_changed` | discriminator: PR status closed |
| repo | `conflict_changed` | E188 | discriminator: conflict |
| repo | `checks_changed` | E188 | discriminator: checks |
| tracker | `ticket_state_changed` | E001 | typed tracker evidence |
| tracker | `blocker_added` | E028 | plan-constraint change |
| tracker | `blocker_removed` | E028 | plan-constraint change |
| tracker | `ticket_closed` | E205 | |
| review | `review_requested` | E189 | |
| review | `review_recorded` | E191 | |
| review | `disposition_recorded` | E193 or E195 | discriminator: exact current author capability and independent review owner evidence. Lead/coder proposal and reviewer disposition are existing profiles, not role-name tests; a proposal grant cannot dispose its own review |
| build | `queued` | E163 | |
| build | `admitted` | E164 | |
| build | `started` | E169 | |
| build | `ended` | E165 | keeps outcome and the ran flag |
| build | `capacity_sampled` | E080 | |
| token | `usage_recorded` | E260 `measurement.collected` | |
| lane | `assigned` | E073 `assignment.committed` | |
| lane | `turn_ended` | E068 | |
| lane | `went_quiet` | E070 `lane.activity_boundary` | |
| controller | `merge_observed` | E006 `effect.confirmed` | the merge fact itself is E201 from the repo source |
| controller | `close_observed` | E006 | the close fact itself is E205 from the tracker source |
| factory | `forecast_issued` | E257 | |
| factory | `operation_forecast_issued` | E257 | discriminator: operation forecast |
| factory | `forecast_voided` | E259 | |
| factory | `intervention_applied` | E268 | |
| factory | `intervention_outcome` | E270 or E269/E001 | helped -> E270 helped; did_not -> E270 did_not_help; not_yet_measurable -> E269 if complete measurement evidence, else inert E001; never terminal before declared window |
| factory | `round_recorded` | E269 or E001 | E269 only per identified measured intervention with complete evidence; otherwise inert E001; never an M07 pass receipt (D081) |
| log | `source_gap` | E238 | |
| log | `repo_disposition` | Protected operator record | Read back its exact authority and original marker. No E239 or freshness effect. FR-088-AC-32 gates the optional prospective section on the single aggregate Repo resume. |
| log | `source_resumed` | Projection of recovery | The aggregate Repo marker alone cannot establish scoped E239 authority. |
| log | `source_conflict` | E003 | |

**Relay receipts (`relay-core` receipts, ten outcomes):** Queued to E094; AttemptStarted to E096; Delivered to E098; Acknowledged to E102; Acted to E105; TimedOut to E103; Requeued to E100; Redelivered to E100 with the redelivery flag, same original message ID; DeadLettered to E104; Removed to E140.

**Relay activity (`ActivityKind`):** PreTool to E128; PostTool to E129; Prompt to E067; Blocked to E069 (open); Idle to E070; Stop to E209 and, when the turn ends, E068; SessionStart to E065; SessionEnd to E066.

**Build events:** as the build rows above. **ix-flow:** its ten kinds are E284 to E293 one to one. **Journal events:** the three `log` rows.

Decoders are versioned. A decoder may only produce an event the current model declares; a historic name with no current event decodes to E001 with a typed fact key, never to a move.

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Ingest schedule per stream | M57 cadence | E244, which leads to T01 |
| Open-gap age | M55 | E248 `schedule.overdue` to M14 when a gap outlives its declared bound |

## Behavioral invariants

1. Replaying an already processed event cannot spend another grant or repeat an effect (T3 4.2).
2. The journal is append-only; a correction is a new event.
3. The cursor advances only after the exact contiguous batch prefix has committed stage-A facts and every stage-B accepted/refused disposition. There is no claimed all-batch transaction spanning A/B/C. Each stage is atomic, and original accepted move receipts and their journal projection checkpoints share stage B; the owning case commit precedes its verified journal checkpoint.
4. Folding reads or routes the original causal request to the owning transition authority and has no independent case-selection/commit rules. Its projection cannot issue the owner's event.
5. A gap or conflict in one stream does not stop other streams and does not become empty history.
6. A replay has no authority to issue a live move.

## Existing code

| Code | Disposition |
|---|---|
| `factory/event.rs`, `factory/model.rs` `EventKind` and event identity (audit 02 row 24: the only closed event list in the tool) | Kept; becomes the decoder table above |
| `factory/fold.rs`, `advance.rs`, replay (audit row 25: no machine, kb packs) | Kept as the deterministic mechanism; changed to call declared transition functions |
| `factory/ingest/` adapters and cursors (audit row 26) | Kept behind M54; raw `gh` calls gain the common budget |
| `ingest.rs` `Phase` (Queued, Admitted, Started, Ended) | Kept as the build-stream decoder input; it is not this machine's state |
| `factory/stream.rs` watched transactions | Kept; retries bounded |
| `coord-events` stream from Relay | Kept as an input stream |
| Flow check, snapshot, replay over rule packs | Kept; replay uses T19 to T21 |

## Checks

- Reachable: Open initial; Reading T01; Validating T02; Deduplicating T04; Appending T07; Folding T09; Current T13; Gap T03; Resuming T15; Conflict T06; Replaying T19; Stopped T20.
- Every non-terminal state has an exit.
- T3 lists E001 to E009, E237 to E242 and all domain receipts. Used: E001 to E009 (as inputs, T23; E003 and E009 also as moves), E237 to E241. E242 `observation.publication_decided` belongs to M56 and moves nothing here; drop it from this list.
- New: E444, E445.



## Authority dispositions

D079: FR-088 Kinds gives program-scoped editor, revision, typed before/after handoffs; it does not certify responsibility adoption. Decode as inert E001 with fact_key plan.handoff until a qualified versioned semantic action mapping supplies the exact authority and receipt for E073–E078/E105. D080: dispatch_recorded is explicitly batch, lane and stage(spec|code), legacy default code; decode E217, preserving stage. It never establishes E154 child custody. D081: factory.round_recorded is factory improvement-round evidence; decode E269 only for its explicitly identified intervention with before/after coverage, otherwise retain inert E001 round evidence; it never settles an M07 pass. D085: rejected input and conflicts supply original observations to M32, without a second operator surface. Only an actually qualified original M32 divergence record can supply E211; ordinary refusal/block/unknown is not divergence.

## Input and output closure

Catalogue events named in rows: E001, E002, E003, E004, E008, E009, E161, E211, E228, E237, E238, E239, E240, E241, E444, E445. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| batch_identity | String | 0..1 |  |
| append_checkpoint | String | 0..1 |  |
| projection_checkpoint | String | 0..1 |  |
| committed_cursor | String | 0..1 |  |
| accepted_move_receipts | String | 0..1 |  |
| original_owner_disposition | JsonObject | 0..1 | |
| original_owner_decision_current | Boolean | 1..1 | |
| original_owner_refusal_current | Boolean | 1..1 | |
| original_divergence_record | JsonObject | 0..1 | |
| pinned_model_revision | String | 0..1 |  |
| known_at | Timestamp | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| eligible_M55_T01 | Boolean | 1..1 | |
| eligible_M55_T02 | Boolean | 1..1 | |
| eligible_M55_T03 | Boolean | 1..1 | |
| eligible_M55_T04 | Boolean | 1..1 | |
| eligible_M55_T05 | Boolean | 1..1 | |
| eligible_M55_T06 | Boolean | 1..1 | |
| eligible_M55_T07 | Boolean | 1..1 | |
| eligible_M55_T08 | Boolean | 1..1 | |
| eligible_M55_T09 | Boolean | 1..1 | |
| eligible_M55_T10 | Boolean | 1..1 | |
| eligible_M55_T11 | Boolean | 1..1 | |
| eligible_M55_T12 | Boolean | 1..1 | |
| eligible_M55_T13 | Boolean | 1..1 | |
| eligible_M55_T14 | Boolean | 1..1 | |
| eligible_M55_T15 | Boolean | 1..1 | |
| eligible_M55_T16 | Boolean | 1..1 | |
| eligible_M55_T17 | Boolean | 1..1 | |
| eligible_M55_T18 | Boolean | 1..1 | |
| eligible_M55_T19 | Boolean | 1..1 | |
| eligible_M55_T20 | Boolean | 1..1 | |
| eligible_M55_T21 | Boolean | 1..1 | |
| eligible_M55_T22 | Boolean | 1..1 | |
| eligible_M55_T23 | Boolean | 1..1 | |
| eligible_M55_T24 | Boolean | 1..1 | |
| eligible_M55_T25 | Boolean | 1..1 | |
| eligible_M55_T26 | Boolean | 1..1 | |
| eligible_M55_T27 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M55_T01_E240_actor_1_0

Binding M55_T01_E240_actor_1_0 additionally requires the exact authenticated actor/event and source row M55_T01. eligible_M55_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T01 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T01_E240_actor_1_1

Binding M55_T01_E240_actor_1_1 additionally requires the exact authenticated actor/event and source row M55_T01. eligible_M55_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T01 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T02_M55_internal_actor_1_2

Binding M55_T02_M55_internal_actor_1_2 additionally requires the exact authenticated actor/event and source row M55_T02. eligible_M55_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T02 = true and self.current_state = "Reading" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T03_E238_actor_1_3

Binding M55_T03_E238_actor_1_3 additionally requires the exact authenticated actor/event and source row M55_T03. eligible_M55_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T03 = true and self.current_state = "Reading" and self.resolved_target = "Gap" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T04_M55_internal_actor_2_4

Binding M55_T04_M55_internal_actor_2_4 additionally requires the exact authenticated actor/event and source row M55_T04. eligible_M55_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T04 = true and self.current_state = "Validating" and self.resolved_target = "Deduplicating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T05_E444_actor_2_5

Binding M55_T05_E444_actor_2_5 additionally requires the exact authenticated actor/event and source row M55_T05. eligible_M55_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T05 = true and self.current_state = "Validating" and self.resolved_target = "Deduplicating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T06_E003_actor_2_6

Binding M55_T06_E003_actor_2_6 additionally requires the exact authenticated actor/event and source row M55_T06. eligible_M55_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T06 = true and self.current_state = "Validating" and self.resolved_target = "Conflict" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T07_M55_internal_actor_2_7

Binding M55_T07_M55_internal_actor_2_7 additionally requires the exact authenticated actor/event and source row M55_T07. eligible_M55_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T07 = true and self.current_state = "Deduplicating" and self.resolved_target = "Appending" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T08_M55_internal_actor_2_8

Binding M55_T08_M55_internal_actor_2_8 additionally requires the exact authenticated actor/event and source row M55_T08. eligible_M55_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T08 = true and self.current_state = "Deduplicating" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T09_M55_internal_actor_2_9

Binding M55_T09_M55_internal_actor_2_9 additionally requires the exact authenticated actor/event and source row M55_T09. eligible_M55_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T09 = true and self.current_state = "Appending" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T10_M55_internal_actor_2_10

Binding M55_T10_M55_internal_actor_2_10 additionally requires the exact authenticated actor/event and source row M55_T10. eligible_M55_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T10 = true and self.current_state = "Appending" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T11_M55_internal_actor_3_11

Binding M55_T11_M55_internal_actor_3_11 additionally requires the exact authenticated actor/event and source row M55_T11. eligible_M55_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.original_owner_decision_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T11 = true and self.current_state = "Folding" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T12_M55_internal_actor_3_12

Binding M55_T12_M55_internal_actor_3_12 additionally requires the exact authenticated actor/event and source row M55_T12. eligible_M55_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.original_owner_refusal_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T12 = true and self.current_state = "Folding" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T13_E237_actor_1_13

Binding M55_T13_E237_actor_1_13 additionally requires the exact authenticated actor/event and source row M55_T13. eligible_M55_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T13 = true and self.current_state = "Folding" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T14_M55_internal_actor_12_14

Binding M55_T14_M55_internal_actor_12_14 additionally requires the exact authenticated actor/event and source row M55_T14. eligible_M55_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T14 = true and self.current_state = "Folding" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T15_M55_internal_actor_1_15

Binding M55_T15_M55_internal_actor_1_15 additionally requires the exact authenticated actor/event and source row M55_T15. eligible_M55_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T15 = true and self.current_state = "Gap" and self.resolved_target = "Resuming" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T16_E239_actor_1_16

Binding M55_T16_E239_actor_1_16 additionally requires the exact authenticated actor/event and source row M55_T16. eligible_M55_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T16 = true and self.current_state = "Resuming" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T17_E228_actor_5_17

Binding M55_T17_E228_actor_5_17 additionally requires the exact authenticated actor/event and source row M55_T17. eligible_M55_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T17 = true and self.current_state = "Resuming" and self.resolved_target = "Gap" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T18_E009_actor_6_18

Binding M55_T18_E009_actor_6_18 additionally requires the exact authenticated actor/event and source row M55_T18. eligible_M55_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T18 = true and self.current_state = "Conflict" and self.resolved_target = "Resuming" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_7_19

Binding M55_T19_E445_actor_7_19 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Open" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_7_20

Binding M55_T19_E445_actor_7_20 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Current" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_8_21

Binding M55_T19_E445_actor_8_21 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Open" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_8_22

Binding M55_T19_E445_actor_8_22 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Current" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_9_23

Binding M55_T19_E445_actor_9_23 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Open" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T19_E445_actor_9_24

Binding M55_T19_E445_actor_9_24 additionally requires the exact authenticated actor/event and source row M55_T19. eligible_M55_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T19 = true and self.current_state = "Current" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T20_E241_actor_2_25

Binding M55_T20_E241_actor_2_25 additionally requires the exact authenticated actor/event and source row M55_T20. eligible_M55_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T20 = true and self.current_state = "Replaying" and self.resolved_target = "Stopped" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T21_E238_actor_2_26

Binding M55_T21_E238_actor_2_26 additionally requires the exact authenticated actor/event and source row M55_T21. eligible_M55_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T21 = true and self.current_state = "Replaying" and self.resolved_target = "Stopped" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T22_M55_internal_actor_10_27

Binding M55_T22_M55_internal_actor_10_27 additionally requires the exact authenticated actor/event and source row M55_T22. eligible_M55_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T22 = true and self.current_state = "Current" and self.resolved_target = "Stopped" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E004_actor_11_28

Binding M55_T23_E004_actor_11_28 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E004_actor_11_29

Binding M55_T23_E004_actor_11_29 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E005_actor_11_30

Binding M55_T23_E005_actor_11_30 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E005_actor_11_31

Binding M55_T23_E005_actor_11_31 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E006_actor_11_32

Binding M55_T23_E006_actor_11_32 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E006_actor_11_33

Binding M55_T23_E006_actor_11_33 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E007_actor_11_34

Binding M55_T23_E007_actor_11_34 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E007_actor_11_35

Binding M55_T23_E007_actor_11_35 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E008_actor_11_36

Binding M55_T23_E008_actor_11_36 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E008_actor_11_37

Binding M55_T23_E008_actor_11_37 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E001_actor_11_38

Binding M55_T23_E001_actor_11_38 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E001_actor_11_39

Binding M55_T23_E001_actor_11_39 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E002_actor_11_40

Binding M55_T23_E002_actor_11_40 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Open" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T23_E002_actor_11_41

Binding M55_T23_E002_actor_11_41 additionally requires the exact authenticated actor/event and source row M55_T23. eligible_M55_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T23 = true and self.current_state = "Current" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T24_E240_actor_12_42

Binding M55_T24_E240_actor_12_42 additionally requires the exact authenticated actor/event and source row M55_T24. eligible_M55_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T24 = true and self.current_state = "Appending" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T24_E240_actor_12_43

Binding M55_T24_E240_actor_12_43 additionally requires the exact authenticated actor/event and source row M55_T24. eligible_M55_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T24 = true and self.current_state = "Folding" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_44

Binding M55_T25_E228_actor_13_44 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Reading" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_45

Binding M55_T25_E228_actor_13_45 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Validating" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_46

Binding M55_T25_E228_actor_13_46 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Deduplicating" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_47

Binding M55_T25_E228_actor_13_47 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Appending" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_48

Binding M55_T25_E228_actor_13_48 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Folding" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_13_49

Binding M55_T25_E228_actor_13_49 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_13" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Replaying" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_50

Binding M55_T25_E228_actor_14_50 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Reading" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_51

Binding M55_T25_E228_actor_14_51 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Validating" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_52

Binding M55_T25_E228_actor_14_52 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Deduplicating" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_53

Binding M55_T25_E228_actor_14_53 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Appending" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_54

Binding M55_T25_E228_actor_14_54 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Folding" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T25_E228_actor_14_55

Binding M55_T25_E228_actor_14_55 additionally requires the exact authenticated actor/event and source row M55_T25. eligible_M55_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_14" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T25 = true and self.current_state = "Replaying" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_56

Binding M55_T26_E240_actor_2_56 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_57

Binding M55_T26_E240_actor_2_57 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Reading" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_58

Binding M55_T26_E240_actor_2_58 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Current" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_59

Binding M55_T26_E240_actor_2_59 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Validating" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_60

Binding M55_T26_E240_actor_2_60 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Gap" and self.resolved_target = "Gap" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_61

Binding M55_T26_E240_actor_2_61 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Deduplicating" and self.resolved_target = "Deduplicating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_62

Binding M55_T26_E240_actor_2_62 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Conflict" and self.resolved_target = "Conflict" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_63

Binding M55_T26_E240_actor_2_63 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Appending" and self.resolved_target = "Appending" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_64

Binding M55_T26_E240_actor_2_64 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Folding" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_65

Binding M55_T26_E240_actor_2_65 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Resuming" and self.resolved_target = "Resuming" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_66

Binding M55_T26_E240_actor_2_66 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Replaying" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T26_E240_actor_2_67

Binding M55_T26_E240_actor_2_67 additionally requires the exact authenticated actor/event and source row M55_T26. eligible_M55_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T26 = true and self.current_state = "Stopped" and self.resolved_target = "Stopped" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_68

Binding M55_T27_E240_actor_15_68 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Open" and self.resolved_target = "Open" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_69

Binding M55_T27_E240_actor_15_69 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Reading" and self.resolved_target = "Reading" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_70

Binding M55_T27_E240_actor_15_70 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Current" and self.resolved_target = "Current" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_71

Binding M55_T27_E240_actor_15_71 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Validating" and self.resolved_target = "Validating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_72

Binding M55_T27_E240_actor_15_72 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Gap" and self.resolved_target = "Gap" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_73

Binding M55_T27_E240_actor_15_73 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Deduplicating" and self.resolved_target = "Deduplicating" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_74

Binding M55_T27_E240_actor_15_74 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Conflict" and self.resolved_target = "Conflict" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_75

Binding M55_T27_E240_actor_15_75 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Appending" and self.resolved_target = "Appending" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_76

Binding M55_T27_E240_actor_15_76 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Folding" and self.resolved_target = "Folding" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_77

Binding M55_T27_E240_actor_15_77 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Resuming" and self.resolved_target = "Resuming" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_78

Binding M55_T27_E240_actor_15_78 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Replaying" and self.resolved_target = "Replaying" and self.expected_revision = self.subject_revision
```

### Qualified_M55_T27_E240_actor_15_79

Binding M55_T27_E240_actor_15_79 additionally requires the exact authenticated actor/event and source row M55_T27. eligible_M55_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.selected_authority_slot = "actor_15" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M55_T27 = true and self.current_state = "Stopped" and self.resolved_target = "Stopped" and self.expected_revision = self.subject_revision
```

## Operations

### M55_T01_E240_actor_1_0

Source row M55-T01; event E240; actor Ingestion controller. Full guard: stream cursor (M54) is Committed or Reading. Effects: Read one bounded batch from the cursor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T01_E240_actor_1_0

### M55_T01_E240_actor_1_1

Source row M55-T01; event E240; actor Ingestion controller. Full guard: stream cursor (M54) is Committed or Reading. Effects: Read one bounded batch from the cursor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T01_E240_actor_1_1

### M55_T02_M55_internal_actor_1_2

Source row M55-T02; event M55-internal; actor Ingestion controller. Full guard: G55.3. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T02_M55_internal_actor_1_2

### M55_T03_E238_actor_1_3

Source row M55-T03; event E238; actor Ingestion controller. Full guard: G55.3 false: sequence or interval missing, or the source read failed (E228). Effects: Append the gap as a journal fact; dependent projections are marked incomplete for the interval; request append, with E240 issued solely by journal stage A. Emission: E238. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T03_E238_actor_1_3

### M55_T04_M55_internal_actor_2_4

Source row M55-T04; event M55-internal; actor Journal. Full guard: G55.1, G55.2, G55.5. Effects: Decode through the versioned decoder into the catalogue event (mapping below). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T04_M55_internal_actor_2_4

### M55_T05_E444_actor_2_5

Source row M55-T05; event E444; actor Journal. Full guard: G55.1 false (unknown kind for that source) or G55.2 false (producer not permitted for the kind) or G55.5 false (unknown model revision). Effects: The rejected record is kept in a rejected-input table with its cause; it is never appended and never moves a case. Emission: E444. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T05_E444_actor_2_5

### M55_T06_E003_actor_2_6

Source row M55-T06; event E003; actor Journal. Full guard: same event ID with different content, or two sources disagree about one subject revision; preserve original conflict observation for M32 qualification. Effects: Append the original conflict as a journal fact; stop only this stream prefix; supply original competing records to M32 for its separate classification/occurrence. M55 issues no E211; E240 remains solely stage A. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T06_E003_actor_2_6

### M55_T07_M55_internal_actor_2_7

Source row M55-T07; event M55-internal; actor Journal. Full guard: G55.4 (event ID not yet appended). Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T07_M55_internal_actor_2_7

### M55_T08_M55_internal_actor_2_8

Source row M55-T08; event M55-internal; actor Journal. Full guard: All exact duplicates already have durable accepted/refused disposition checkpoints at their original model/evidence cuts. Effects: Return existing append sequences and dispositions; advance cursor only under G55.6 stage C. A duplicate with missing stage B must enter Folding through T24. Emission: E237. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T08_M55_internal_actor_2_8

### M55_T09_M55_internal_actor_2_9

Source row M55-T09; event M55-internal; actor Journal. Full guard: G55.6 stage A. Effects: Atomically append immutable batch facts, sequence, original model revision, original evidence cut and decision-input references. Do not move source cursor or case projection in stage A. Emission: E240 per original fact, from Journal only. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T09_M55_internal_actor_2_9

### M55_T10_M55_internal_actor_2_10

Source row M55-T10; event M55-internal; actor Journal. Full guard: none. Effects: Cursor unchanged; the batch is read again next time. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T10_M55_internal_actor_2_10

### M55_T11_M55_internal_actor_3_11

Source row M55-T11; event M55-internal; actor Journal fold. Full guard: Original owning decision accepts at the original cut; original_owner_decision_current; G55.6 stage B; no journal disposition checkpoint already committed. Effects: Read the original owning decision/commit and, for a case move, original M29 E161/outbox identity; atomically checkpoint only its exact journal projection, original cut/source, pre/post case revision and move key. M31 proof is required only for its protected move. No case decision, second E161 or provider effect is issued by folding. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T11_M55_internal_actor_3_11

### M55_T12_M55_internal_actor_3_12

Source row M55-T12; event M55-internal; actor Journal fold. Full guard: Verified original owner disposition refuses, blocks or is unknown at its original cut; original_owner_refusal_current; G55.6 stage B. Effects: Atomically retain the fact and exact original owner refusal/block/unknown reason and cut in its journal disposition checkpoint; no case move or E211. Missing accepted-decision readback remains unresolved stage B, not this completed disposition; later evidence requires a new causal event. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T12_M55_internal_actor_3_12

### M55_T13_E237_actor_1_13

Source row M55-T13; event E237; actor Ingestion controller. Full guard: G55.6 stage C: every fact in exact contiguous batch prefix has a durable stage-B disposition. Effects: Atomically advance source cursor/checkpoint to that fully disposed prefix; no cursor can outrun a missing projection or refusal checkpoint. Emission: E237. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T13_E237_actor_1_13

### M55_T14_M55_internal_actor_12_14

Source row M55-T14; event M55-internal; actor Journal recovery. Full guard: At the next start after interruption at any stage; recovery can read authoritative append/disposition/cursor checkpoints. Effects: Resume A only for absent facts, B for appended-but-undisposed facts, C only for fully disposed prefix. A committed move/disposition is never applied twice. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T14_M55_internal_actor_12_14

### M55_T15_M55_internal_actor_1_15

Source row M55-T15; event M55-internal; actor Ingestion controller. Full guard: none. Effects: none. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T15_M55_internal_actor_1_15

### M55_T16_E239_actor_1_16

Source row M55-T16; event E239; actor Ingestion controller. Full guard: authenticated M54 receipt for the original stream, scope, generation, repaired interval and watermark with complete A/B prefix. Effects: Retain the scoped receipt and clear only the matching interval. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T16_E239_actor_1_16

### M55_T17_E228_actor_5_17

Source row M55-T17; event E228; actor Source adapter. Full guard: repair read failed. Effects: Gap stays open and visible. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T17_E228_actor_5_17

### M55_T18_E009_actor_6_18

Source row M55-T18; event E009; actor Reconciliation controller (M32). Full guard: the conflict has a recorded verified outcome. Effects: Append the outcome; resume from the conflicting position; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T18_E009_actor_6_18

### M55_T19_E445_actor_7_19

Source row M55-T19; event E445; actor Operator. Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_7_19

### M55_T19_E445_actor_7_20

Source row M55-T19; event E445; actor Operator. Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_7_20

### M55_T19_E445_actor_8_21

Source row M55-T19; event E445; actor qualification harness (M76). Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_8_21

### M55_T19_E445_actor_8_22

Source row M55-T19; event E445; actor qualification harness (M76). Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_8_22

### M55_T19_E445_actor_9_23

Source row M55-T19; event E445; actor Ingestion controller. Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_9_23

### M55_T19_E445_actor_9_24

Source row M55-T19; event E445; actor Ingestion controller. Full guard: interval and model revision pinned; exact operator/M76 request or Board start-up trigger. Effects: Read the journal only; build a separate projection; no live effect, no intent, no cursor change. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T19_E445_actor_9_24

### M55_T20_E241_actor_2_25

Source row M55-T20; event E241; actor Journal. Full guard: whole interval read. Effects: Return the projection and its coverage; compare with the live projection when asked. Emission: E241. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T20_E241_actor_2_25

### M55_T21_E238_actor_2_26

Source row M55-T21; event E238; actor Journal. Full guard: interval incomplete. Effects: Result carries partial coverage; it is not a reproduced history. Emission: E241 with coverage partial. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T21_E238_actor_2_26

### M55_T22_M55_internal_actor_10_27

Source row M55-T22; event M55-internal; actor Program owner. Full guard: none. Effects: Cursor kept as history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T22_M55_internal_actor_10_27

### M55_T23_E004_actor_11_28

Source row M55-T23; event E004; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E004_actor_11_28

### M55_T23_E004_actor_11_29

Source row M55-T23; event E004; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E004_actor_11_29

### M55_T23_E005_actor_11_30

Source row M55-T23; event E005; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E005_actor_11_30

### M55_T23_E005_actor_11_31

Source row M55-T23; event E005; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E005_actor_11_31

### M55_T23_E006_actor_11_32

Source row M55-T23; event E006; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E006_actor_11_32

### M55_T23_E006_actor_11_33

Source row M55-T23; event E006; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E006_actor_11_33

### M55_T23_E007_actor_11_34

Source row M55-T23; event E007; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E007_actor_11_34

### M55_T23_E007_actor_11_35

Source row M55-T23; event E007; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E007_actor_11_35

### M55_T23_E008_actor_11_36

Source row M55-T23; event E008; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E008_actor_11_36

### M55_T23_E008_actor_11_37

Source row M55-T23; event E008; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E008_actor_11_37

### M55_T23_E001_actor_11_38

Source row M55-T23; event E001; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E001_actor_11_38

### M55_T23_E001_actor_11_39

Source row M55-T23; event E001; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E001_actor_11_39

### M55_T23_E002_actor_11_40

Source row M55-T23; event E002; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E002_actor_11_40

### M55_T23_E002_actor_11_41

Source row M55-T23; event E002; actor Owning adapters. Full guard: as T04. Effects: These are appended like any other event; E004 to E008 are folded by M31; request append, with E240 issued solely by journal stage A. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T23_E002_actor_11_41

### M55_T24_E240_actor_12_42

Source row M55-T24; event E240; actor Journal recovery. Full guard: Stage A append exists but any stage B disposition/case checkpoint is missing. Effects: Resume missing original-cut folds by immutable event/subject/move key; never skip projection because append identity already exists. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T24_E240_actor_12_42

### M55_T24_E240_actor_12_43

Source row M55-T24; event E240; actor Journal recovery. Full guard: Stage A append exists but any stage B disposition/case checkpoint is missing. Effects: Resume missing original-cut folds by immutable event/subject/move key; never skip projection because append identity already exists. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T24_E240_actor_12_43

### M55_T25_E228_actor_13_44

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_44

### M55_T25_E228_actor_13_45

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_45

### M55_T25_E228_actor_13_46

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_46

### M55_T25_E228_actor_13_47

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_47

### M55_T25_E228_actor_13_48

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_48

### M55_T25_E228_actor_13_49

Source row M55-T25; event E228; actor Ingestion supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_13_49

### M55_T25_E228_actor_14_50

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_50

### M55_T25_E228_actor_14_51

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_51

### M55_T25_E228_actor_14_52

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_52

### M55_T25_E228_actor_14_53

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_53

### M55_T25_E228_actor_14_54

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_54

### M55_T25_E228_actor_14_55

Source row M55-T25; event E228; actor Replay supervisor. Full guard: explicit run cancellation. Effects: Keep committed journal and checkpoints; no partial replay claims; return cancelled with named coverage. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T25_E228_actor_14_55

### M55_T26_E240_actor_2_56

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_56

### M55_T26_E240_actor_2_57

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_57

### M55_T26_E240_actor_2_58

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_58

### M55_T26_E240_actor_2_59

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_59

### M55_T26_E240_actor_2_60

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_60

### M55_T26_E240_actor_2_61

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_61

### M55_T26_E240_actor_2_62

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_62

### M55_T26_E240_actor_2_63

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_63

### M55_T26_E240_actor_2_64

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_64

### M55_T26_E240_actor_2_65

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_65

### M55_T26_E240_actor_2_66

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_66

### M55_T26_E240_actor_2_67

Source row M55-T26; event E240; actor Journal. Full guard: expected stream/case revision stale. Effects: Refuse commit; reload committed facts before bounded retry; no overwrite. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T26_E240_actor_2_67

### M55_T27_E240_actor_15_68

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_68

### M55_T27_E240_actor_15_69

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_69

### M55_T27_E240_actor_15_70

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_70

### M55_T27_E240_actor_15_71

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_71

### M55_T27_E240_actor_15_72

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_72

### M55_T27_E240_actor_15_73

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_73

### M55_T27_E240_actor_15_74

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_74

### M55_T27_E240_actor_15_75

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_75

### M55_T27_E240_actor_15_76

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_76

### M55_T27_E240_actor_15_77

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_77

### M55_T27_E240_actor_15_78

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_78

### M55_T27_E240_actor_15_79

Source row M55-T27; event E240; actor Journal receipt consumer. Full guard: original fact/sequence and stage-A record match. Effects: Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M55_T27_E240_actor_15_79

## States

| State | Description |
|---|---|
| Open | Initial. Meaning and obligations defined by Transition decisions. |
| Reading | Meaning and obligations defined by Transition decisions. |
| Current | Meaning and obligations defined by Transition decisions. |
| Validating | Meaning and obligations defined by Transition decisions. |
| Gap | Meaning and obligations defined by Transition decisions. |
| Deduplicating | Meaning and obligations defined by Transition decisions. |
| Conflict | Meaning and obligations defined by Transition decisions. |
| Appending | Meaning and obligations defined by Transition decisions. |
| Folding | Meaning and obligations defined by Transition decisions. |
| Resuming | Meaning and obligations defined by Transition decisions. |
| Replaying | Meaning and obligations defined by Transition decisions. |
| Stopped | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Open | Reading | M55_T01_E240_actor_1_0 | Qualified_M55_T01_E240_actor_1_0 | |
| Current | Reading | M55_T01_E240_actor_1_1 | Qualified_M55_T01_E240_actor_1_1 | |
| Reading | Validating | M55_T02_M55_internal_actor_1_2 | Qualified_M55_T02_M55_internal_actor_1_2 | |
| Reading | Gap | M55_T03_E238_actor_1_3 | Qualified_M55_T03_E238_actor_1_3 | |
| Validating | Deduplicating | M55_T04_M55_internal_actor_2_4 | Qualified_M55_T04_M55_internal_actor_2_4 | |
| Validating | Deduplicating | M55_T05_E444_actor_2_5 | Qualified_M55_T05_E444_actor_2_5 | |
| Validating | Conflict | M55_T06_E003_actor_2_6 | Qualified_M55_T06_E003_actor_2_6 | |
| Deduplicating | Appending | M55_T07_M55_internal_actor_2_7 | Qualified_M55_T07_M55_internal_actor_2_7 | |
| Deduplicating | Current | M55_T08_M55_internal_actor_2_8 | Qualified_M55_T08_M55_internal_actor_2_8 | |
| Appending | Folding | M55_T09_M55_internal_actor_2_9 | Qualified_M55_T09_M55_internal_actor_2_9 | |
| Appending | Current | M55_T10_M55_internal_actor_2_10 | Qualified_M55_T10_M55_internal_actor_2_10 | |
| Folding | Folding | M55_T11_M55_internal_actor_3_11 | Qualified_M55_T11_M55_internal_actor_3_11 | |
| Folding | Folding | M55_T12_M55_internal_actor_3_12 | Qualified_M55_T12_M55_internal_actor_3_12 | |
| Folding | Current | M55_T13_E237_actor_1_13 | Qualified_M55_T13_E237_actor_1_13 | |
| Folding | Current | M55_T14_M55_internal_actor_12_14 | Qualified_M55_T14_M55_internal_actor_12_14 | |
| Gap | Resuming | M55_T15_M55_internal_actor_1_15 | Qualified_M55_T15_M55_internal_actor_1_15 | |
| Resuming | Reading | M55_T16_E239_actor_1_16 | Qualified_M55_T16_E239_actor_1_16 | |
| Resuming | Gap | M55_T17_E228_actor_5_17 | Qualified_M55_T17_E228_actor_5_17 | |
| Conflict | Resuming | M55_T18_E009_actor_6_18 | Qualified_M55_T18_E009_actor_6_18 | |
| Open | Replaying | M55_T19_E445_actor_7_19 | Qualified_M55_T19_E445_actor_7_19 | |
| Current | Replaying | M55_T19_E445_actor_7_20 | Qualified_M55_T19_E445_actor_7_20 | |
| Open | Replaying | M55_T19_E445_actor_8_21 | Qualified_M55_T19_E445_actor_8_21 | |
| Current | Replaying | M55_T19_E445_actor_8_22 | Qualified_M55_T19_E445_actor_8_22 | |
| Open | Replaying | M55_T19_E445_actor_9_23 | Qualified_M55_T19_E445_actor_9_23 | |
| Current | Replaying | M55_T19_E445_actor_9_24 | Qualified_M55_T19_E445_actor_9_24 | |
| Replaying | Stopped | M55_T20_E241_actor_2_25 | Qualified_M55_T20_E241_actor_2_25 | |
| Replaying | Stopped | M55_T21_E238_actor_2_26 | Qualified_M55_T21_E238_actor_2_26 | |
| Current | Stopped | M55_T22_M55_internal_actor_10_27 | Qualified_M55_T22_M55_internal_actor_10_27 | |
| Open | Reading | M55_T23_E004_actor_11_28 | Qualified_M55_T23_E004_actor_11_28 | |
| Current | Reading | M55_T23_E004_actor_11_29 | Qualified_M55_T23_E004_actor_11_29 | |
| Open | Reading | M55_T23_E005_actor_11_30 | Qualified_M55_T23_E005_actor_11_30 | |
| Current | Reading | M55_T23_E005_actor_11_31 | Qualified_M55_T23_E005_actor_11_31 | |
| Open | Reading | M55_T23_E006_actor_11_32 | Qualified_M55_T23_E006_actor_11_32 | |
| Current | Reading | M55_T23_E006_actor_11_33 | Qualified_M55_T23_E006_actor_11_33 | |
| Open | Reading | M55_T23_E007_actor_11_34 | Qualified_M55_T23_E007_actor_11_34 | |
| Current | Reading | M55_T23_E007_actor_11_35 | Qualified_M55_T23_E007_actor_11_35 | |
| Open | Reading | M55_T23_E008_actor_11_36 | Qualified_M55_T23_E008_actor_11_36 | |
| Current | Reading | M55_T23_E008_actor_11_37 | Qualified_M55_T23_E008_actor_11_37 | |
| Open | Reading | M55_T23_E001_actor_11_38 | Qualified_M55_T23_E001_actor_11_38 | |
| Current | Reading | M55_T23_E001_actor_11_39 | Qualified_M55_T23_E001_actor_11_39 | |
| Open | Reading | M55_T23_E002_actor_11_40 | Qualified_M55_T23_E002_actor_11_40 | |
| Current | Reading | M55_T23_E002_actor_11_41 | Qualified_M55_T23_E002_actor_11_41 | |
| Appending | Folding | M55_T24_E240_actor_12_42 | Qualified_M55_T24_E240_actor_12_42 | |
| Folding | Folding | M55_T24_E240_actor_12_43 | Qualified_M55_T24_E240_actor_12_43 | |
| Reading | Current | M55_T25_E228_actor_13_44 | Qualified_M55_T25_E228_actor_13_44 | |
| Validating | Current | M55_T25_E228_actor_13_45 | Qualified_M55_T25_E228_actor_13_45 | |
| Deduplicating | Current | M55_T25_E228_actor_13_46 | Qualified_M55_T25_E228_actor_13_46 | |
| Appending | Current | M55_T25_E228_actor_13_47 | Qualified_M55_T25_E228_actor_13_47 | |
| Folding | Current | M55_T25_E228_actor_13_48 | Qualified_M55_T25_E228_actor_13_48 | |
| Replaying | Current | M55_T25_E228_actor_13_49 | Qualified_M55_T25_E228_actor_13_49 | |
| Reading | Current | M55_T25_E228_actor_14_50 | Qualified_M55_T25_E228_actor_14_50 | |
| Validating | Current | M55_T25_E228_actor_14_51 | Qualified_M55_T25_E228_actor_14_51 | |
| Deduplicating | Current | M55_T25_E228_actor_14_52 | Qualified_M55_T25_E228_actor_14_52 | |
| Appending | Current | M55_T25_E228_actor_14_53 | Qualified_M55_T25_E228_actor_14_53 | |
| Folding | Current | M55_T25_E228_actor_14_54 | Qualified_M55_T25_E228_actor_14_54 | |
| Replaying | Current | M55_T25_E228_actor_14_55 | Qualified_M55_T25_E228_actor_14_55 | |
| Open | Open | M55_T26_E240_actor_2_56 | Qualified_M55_T26_E240_actor_2_56 | |
| Reading | Reading | M55_T26_E240_actor_2_57 | Qualified_M55_T26_E240_actor_2_57 | |
| Current | Current | M55_T26_E240_actor_2_58 | Qualified_M55_T26_E240_actor_2_58 | |
| Validating | Validating | M55_T26_E240_actor_2_59 | Qualified_M55_T26_E240_actor_2_59 | |
| Gap | Gap | M55_T26_E240_actor_2_60 | Qualified_M55_T26_E240_actor_2_60 | |
| Deduplicating | Deduplicating | M55_T26_E240_actor_2_61 | Qualified_M55_T26_E240_actor_2_61 | |
| Conflict | Conflict | M55_T26_E240_actor_2_62 | Qualified_M55_T26_E240_actor_2_62 | |
| Appending | Appending | M55_T26_E240_actor_2_63 | Qualified_M55_T26_E240_actor_2_63 | |
| Folding | Folding | M55_T26_E240_actor_2_64 | Qualified_M55_T26_E240_actor_2_64 | |
| Resuming | Resuming | M55_T26_E240_actor_2_65 | Qualified_M55_T26_E240_actor_2_65 | |
| Replaying | Replaying | M55_T26_E240_actor_2_66 | Qualified_M55_T26_E240_actor_2_66 | |
| Stopped | Stopped | M55_T26_E240_actor_2_67 | Qualified_M55_T26_E240_actor_2_67 | |
| Open | Open | M55_T27_E240_actor_15_68 | Qualified_M55_T27_E240_actor_15_68 | |
| Reading | Reading | M55_T27_E240_actor_15_69 | Qualified_M55_T27_E240_actor_15_69 | |
| Current | Current | M55_T27_E240_actor_15_70 | Qualified_M55_T27_E240_actor_15_70 | |
| Validating | Validating | M55_T27_E240_actor_15_71 | Qualified_M55_T27_E240_actor_15_71 | |
| Gap | Gap | M55_T27_E240_actor_15_72 | Qualified_M55_T27_E240_actor_15_72 | |
| Deduplicating | Deduplicating | M55_T27_E240_actor_15_73 | Qualified_M55_T27_E240_actor_15_73 | |
| Conflict | Conflict | M55_T27_E240_actor_15_74 | Qualified_M55_T27_E240_actor_15_74 | |
| Appending | Appending | M55_T27_E240_actor_15_75 | Qualified_M55_T27_E240_actor_15_75 | |
| Folding | Folding | M55_T27_E240_actor_15_76 | Qualified_M55_T27_E240_actor_15_76 | |
| Resuming | Resuming | M55_T27_E240_actor_15_77 | Qualified_M55_T27_E240_actor_15_77 | |
| Replaying | Replaying | M55_T27_E240_actor_15_78 | Qualified_M55_T27_E240_actor_15_78 | |
| Stopped | Stopped | M55_T27_E240_actor_15_79 | Qualified_M55_T27_E240_actor_15_79 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082 uses the ordinary SQLite ledger for Board source reads. D083 and D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 27 source decision rows, 12 states and 80 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Durable journal stages

Stage A stores each immutable original fact plus source sequence, original model revision and immutable decision evidence cut/reference set. Stage B processes those facts in replay order and reads the original owning decision/source/cut first. For a case acceptance, join the original M29 commit and stable E161 outbox/move identity, plus M31 proof only where protected. Only its journal projection, original move receipt and disposition checkpoint commit atomically here. The independent owner commit is not part of a claimed cross-store transaction; recovery reads its original key rather than reissuing the decision or E161. An append without stage B is recoverable work, never a completed duplicate. Stage C stores only the last contiguous fully disposed cursor prefix; crash before C repeats checkpoints, not moves. A conflict blocks that stream prefix pending M32 while unrelated streams continue. Recovery never reevaluates the old fact using new truth; new truth is a newly identified causal event. E240 is an out-of-band receipt for stage A, keyed to the original fact/sequence; E240 itself is not recursively appended as another domain fact. Fold/replay has no permission to invoke external effects.

## Partial Repo batches

Under T03, admit independently verified positives through the same validation, deduplication and stage A transaction as the gap transition. Record each missing interval and facet against its original M54 cut even while the program's Repo gap is already open. A partial read permits no coverage advance or resume.

Confirm stage A against the complete admitted batch, including derived markers. Match exact program stream positions and canonical record bytes, including original observation times, after success or a lost reply. Resolve duplicates and repeated conflicts to their original records and positions. A repeated conflict remains unresolved pending M32. Counts, IDs alone and a matching subset cannot establish success. On uncertainty retain pending work, withhold checkpoint and resume, and reconcile the original intent before retry.

T14 and T24 recover missing stages. T15 can begin repair while dispositions are incomplete. Require verified stage A and durable original T11/T12 owner dispositions for the contiguous admitted prefix before T13 advances the cursor or T16 publishes recovery. A recorded owner unknown differs from an unreadable disposition. Atomically compare the current program scope revision, cut, stream and prior checkpoint with expected values at commit. On contention reread and revalidate. Consume M54’s E239 only for its authenticated stream and repaired interval.

For FR-088-AC-32, authenticate the protected operator disposition and exact legacy marker as separate inputs to prospective publication. T16 never consumes either as a repair receipt. Verify the new post-action cut through the same stages and compare the original records and current authority in the atomic publication transaction. Retain the boundary on replay and leave the historical gap incomplete.

## Append receipt input

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M55-T27 | any | E240 journal append receipt | Journal receipt consumer | original fact/sequence and stage-A record match | unchanged | Acknowledge append intent only; never append E240 recursively or reevaluate an accepted move | none |

## Actor names and authority resolution

The review decoder's proposal/disposition branch resolves the original owning review operation and its immutable owner receipt, not the author's display role. It verifies the exact operation-specific propose or dispose capability and the governing independent reviewer/owner relation. Lead/coder/reviewer are initial profiles; a new role with the required checked capability can use the same branch. Verified proposal and disposition arms are disjoint for one original operation; unknown/conflicting operation kind or authority remains unqualified. A proposal grant cannot supply review disposition authority, and replay never reselects a branch using a later role/grant.

- actor_1: slot profile Ingestion controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Journal; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Journal fold; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Source adapter; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Reconciliation controller (M32); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Operator; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile qualification harness (M76); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Ingestion controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Program owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_11: slot profile Owning adapters; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_12: slot profile Journal recovery; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_13: slot profile Ingestion supervisor; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_14: slot profile Replay supervisor; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_15: slot profile Journal receipt consumer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.

## Original owner decision and divergence authority

[M55-owner-disposition](ix://agent-ix/ix-board/M55-owner-disposition) is mandatory for T11/T12 and checkpoint recovery. original_owner_decision_current and original_owner_refusal_current are disjoint, independently derived joins to the actual original owner result/source/model/cut/subject, not caller flags or later reevaluation. A case acceptance verifies original M29 E161 and stable outbox identity before checkpointing; M31 evidence is conditional on a protected move. An ordinary owner refusal/block/unknown retains its original disposition with no E211. T06 supplies E003/competing facts to M32; only its authentic original divergence record may be consumed as E211. Neither M55 fold, recovery nor replay raises E161/E211. Unreadable acceptance/commit keeps stage B unresolved and the cursor behind that prefix; replay cannot choose another move.
