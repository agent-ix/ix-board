---
id: M64
title: "Measurement and publishing"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E240
  - type: consumes
    target: ix://agent-ix/dev-team/E079
  - type: consumes
    target: ix://agent-ix/dev-team/E080
  - type: consumes
    target: ix://agent-ix/dev-team/E081
  - type: consumes
    target: ix://agent-ix/dev-team/E082
  - type: consumes
    target: ix://agent-ix/dev-team/E083
  - type: consumes
    target: ix://agent-ix/ix-board/E243
  - type: consumes
    target: ix://agent-ix/ix-board/E244
  - type: consumes
    target: ix://agent-ix/ix-board/E245
  - type: consumes
    target: ix://agent-ix/ix-board/E246
  - type: consumes
    target: ix://agent-ix/ix-board/E247
  - type: consumes
    target: ix://agent-ix/ix-board/E248
  - type: consumes
    target: ix://agent-ix/ix-build/E253
  - type: consumes
    target: ix://agent-ix/ix-build/E254
  - type: consumes
    target: ix://agent-ix/ix-build/E255
  - type: consumes
    target: ix://agent-ix/ix-build/E256
  - type: consumes
    target: ix://agent-ix/ix-board/E260
  - type: consumes
    target: ix://agent-ix/ix-board/E261
  - type: consumes
    target: ix://agent-ix/ix-board/E262
  - type: consumes
    target: ix://agent-ix/ix-board/E482
  - type: consumes
    target: ix://agent-ix/ix-board/E483
  - type: consumes
    target: ix://agent-ix/ix-board/E484
  - type: consumes
    target: ix://agent-ix/ix-board/M64-internal
  - type: raises
    target: ix://agent-ix/dev-team/E003
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M64-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "pending-approved-revision; reviewed-draft:2e72f7cbee97e5135a7c0db2da60fccd33b204ea",
  "initial_state": "Scheduled",
  "terminal_states": [
    "Failed",
    "Expired"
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
    },
    {
      "id": "actor_16",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY"
    }
  ],
  "transitions": [
    {
      "id": "M64_T01_E243_actor_1_0",
      "operation": "M64_T01_E243_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E243",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T01_E243_actor_2_1",
      "operation": "M64_T01_E243_actor_2_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E243",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T02_E246_actor_3_2",
      "operation": "M64_T02_E246_actor_3_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T03_E079_actor_4_3",
      "operation": "M64_T03_E079_actor_4_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E079",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E260_actor_5_4",
      "operation": "M64_T04_E260_actor_5_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E080_actor_5_5",
      "operation": "M64_T04_E080_actor_5_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E254_actor_5_6",
      "operation": "M64_T04_E254_actor_5_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E256_actor_5_7",
      "operation": "M64_T04_E256_actor_5_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E260_actor_6_8",
      "operation": "M64_T04_E260_actor_6_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E080_actor_6_9",
      "operation": "M64_T04_E080_actor_6_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E254_actor_6_10",
      "operation": "M64_T04_E254_actor_6_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E256_actor_6_11",
      "operation": "M64_T04_E256_actor_6_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E260_actor_7_12",
      "operation": "M64_T04_E260_actor_7_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E080_actor_7_13",
      "operation": "M64_T04_E080_actor_7_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E254_actor_7_14",
      "operation": "M64_T04_E254_actor_7_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E256_actor_7_15",
      "operation": "M64_T04_E256_actor_7_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E260_actor_8_16",
      "operation": "M64_T04_E260_actor_8_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E080_actor_8_17",
      "operation": "M64_T04_E080_actor_8_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E254_actor_8_18",
      "operation": "M64_T04_E254_actor_8_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T04_E256_actor_8_19",
      "operation": "M64_T04_E256_actor_8_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T05_E260_actor_5_20",
      "operation": "M64_T05_E260_actor_5_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E080_actor_5_21",
      "operation": "M64_T05_E080_actor_5_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E254_actor_5_22",
      "operation": "M64_T05_E254_actor_5_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E256_actor_5_23",
      "operation": "M64_T05_E256_actor_5_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E260_actor_6_24",
      "operation": "M64_T05_E260_actor_6_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E080_actor_6_25",
      "operation": "M64_T05_E080_actor_6_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E254_actor_6_26",
      "operation": "M64_T05_E254_actor_6_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E256_actor_6_27",
      "operation": "M64_T05_E256_actor_6_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E260_actor_7_28",
      "operation": "M64_T05_E260_actor_7_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E080_actor_7_29",
      "operation": "M64_T05_E080_actor_7_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E254_actor_7_30",
      "operation": "M64_T05_E254_actor_7_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E256_actor_7_31",
      "operation": "M64_T05_E256_actor_7_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E260_actor_8_32",
      "operation": "M64_T05_E260_actor_8_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E080_actor_8_33",
      "operation": "M64_T05_E080_actor_8_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E254_actor_8_34",
      "operation": "M64_T05_E254_actor_8_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T05_E256_actor_8_35",
      "operation": "M64_T05_E256_actor_8_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/dev-team/E003"
      ]
    },
    {
      "id": "M64_T06_E260_actor_5_36",
      "operation": "M64_T06_E260_actor_5_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E080_actor_5_37",
      "operation": "M64_T06_E080_actor_5_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E254_actor_5_38",
      "operation": "M64_T06_E254_actor_5_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E256_actor_5_39",
      "operation": "M64_T06_E256_actor_5_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E260_actor_6_40",
      "operation": "M64_T06_E260_actor_6_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E080_actor_6_41",
      "operation": "M64_T06_E080_actor_6_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E254_actor_6_42",
      "operation": "M64_T06_E254_actor_6_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E256_actor_6_43",
      "operation": "M64_T06_E256_actor_6_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E260_actor_7_44",
      "operation": "M64_T06_E260_actor_7_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E080_actor_7_45",
      "operation": "M64_T06_E080_actor_7_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E254_actor_7_46",
      "operation": "M64_T06_E254_actor_7_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E256_actor_7_47",
      "operation": "M64_T06_E256_actor_7_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E260_actor_8_48",
      "operation": "M64_T06_E260_actor_8_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E260",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E080_actor_8_49",
      "operation": "M64_T06_E080_actor_8_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E080",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E254_actor_8_50",
      "operation": "M64_T06_E254_actor_8_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E254",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T06_E256_actor_8_51",
      "operation": "M64_T06_E256_actor_8_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E256",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T07_E482_actor_9_52",
      "operation": "M64_T07_E482_actor_9_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T07_E083_actor_9_53",
      "operation": "M64_T07_E083_actor_9_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E083",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T07_E482_actor_10_54",
      "operation": "M64_T07_E482_actor_10_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T07_E083_actor_10_55",
      "operation": "M64_T07_E083_actor_10_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E083",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T08_E482_actor_9_56",
      "operation": "M64_T08_E482_actor_9_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T08_E083_actor_9_57",
      "operation": "M64_T08_E083_actor_9_57",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E083",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T08_E482_actor_10_58",
      "operation": "M64_T08_E482_actor_10_58",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T08_E083_actor_10_59",
      "operation": "M64_T08_E083_actor_10_59",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E083",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T09_E247_actor_3_60",
      "operation": "M64_T09_E247_actor_3_60",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T10_E247_actor_3_61",
      "operation": "M64_T10_E247_actor_3_61",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T10_E247_actor_3_62",
      "operation": "M64_T10_E247_actor_3_62",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T10_E482_actor_3_63",
      "operation": "M64_T10_E482_actor_3_63",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T10_E482_actor_3_64",
      "operation": "M64_T10_E482_actor_3_64",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E482",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T11_E248_actor_11_65",
      "operation": "M64_T11_E248_actor_11_65",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E248",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T11_E248_actor_11_66",
      "operation": "M64_T11_E248_actor_11_66",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E248",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T12_E483_actor_12_67",
      "operation": "M64_T12_E483_actor_12_67",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E483",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T13_E483_actor_12_68",
      "operation": "M64_T13_E483_actor_12_68",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E483",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T14_E261_actor_12_69",
      "operation": "M64_T14_E261_actor_12_69",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E261",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T15_E484_actor_12_70",
      "operation": "M64_T15_E484_actor_12_70",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E484",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T16_E484_actor_12_71",
      "operation": "M64_T16_E484_actor_12_71",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E484",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T17_E262_actor_13_72",
      "operation": "M64_T17_E262_actor_13_72",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T18_E262_actor_13_73",
      "operation": "M64_T18_E262_actor_13_73",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T18_E262_actor_13_74",
      "operation": "M64_T18_E262_actor_13_74",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T18_E262_actor_13_75",
      "operation": "M64_T18_E262_actor_13_75",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T19_E262_actor_13_76",
      "operation": "M64_T19_E262_actor_13_76",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T19_E262_actor_13_77",
      "operation": "M64_T19_E262_actor_13_77",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E262",
      "actor": "actor_13",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_78",
      "operation": "M64_T20_E081_actor_14_78",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_79",
      "operation": "M64_T20_E081_actor_14_79",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_80",
      "operation": "M64_T20_E081_actor_14_80",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_81",
      "operation": "M64_T20_E081_actor_14_81",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_82",
      "operation": "M64_T20_E081_actor_14_82",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E081_actor_14_83",
      "operation": "M64_T20_E081_actor_14_83",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E081",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_84",
      "operation": "M64_T20_E082_actor_14_84",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_85",
      "operation": "M64_T20_E082_actor_14_85",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_86",
      "operation": "M64_T20_E082_actor_14_86",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_87",
      "operation": "M64_T20_E082_actor_14_87",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_88",
      "operation": "M64_T20_E082_actor_14_88",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E082_actor_14_89",
      "operation": "M64_T20_E082_actor_14_89",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E082",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_90",
      "operation": "M64_T20_E253_actor_14_90",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_91",
      "operation": "M64_T20_E253_actor_14_91",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_92",
      "operation": "M64_T20_E253_actor_14_92",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_93",
      "operation": "M64_T20_E253_actor_14_93",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_94",
      "operation": "M64_T20_E253_actor_14_94",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E253_actor_14_95",
      "operation": "M64_T20_E253_actor_14_95",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E253",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_96",
      "operation": "M64_T20_E255_actor_14_96",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_97",
      "operation": "M64_T20_E255_actor_14_97",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_98",
      "operation": "M64_T20_E255_actor_14_98",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_99",
      "operation": "M64_T20_E255_actor_14_99",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_100",
      "operation": "M64_T20_E255_actor_14_100",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E255_actor_14_101",
      "operation": "M64_T20_E255_actor_14_101",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-build/E255",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_102",
      "operation": "M64_T20_E244_actor_14_102",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_103",
      "operation": "M64_T20_E244_actor_14_103",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_104",
      "operation": "M64_T20_E244_actor_14_104",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_105",
      "operation": "M64_T20_E244_actor_14_105",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_106",
      "operation": "M64_T20_E244_actor_14_106",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E244_actor_14_107",
      "operation": "M64_T20_E244_actor_14_107",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E244",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_108",
      "operation": "M64_T20_E245_actor_14_108",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_109",
      "operation": "M64_T20_E245_actor_14_109",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_110",
      "operation": "M64_T20_E245_actor_14_110",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_111",
      "operation": "M64_T20_E245_actor_14_111",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_112",
      "operation": "M64_T20_E245_actor_14_112",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T20_E245_actor_14_113",
      "operation": "M64_T20_E245_actor_14_113",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_14",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T21_E246_actor_3_114",
      "operation": "M64_T21_E246_actor_3_114",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_115",
      "operation": "M64_T22_E246_actor_3_115",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_116",
      "operation": "M64_T22_E246_actor_3_116",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_117",
      "operation": "M64_T22_E246_actor_3_117",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_118",
      "operation": "M64_T22_E246_actor_3_118",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_119",
      "operation": "M64_T22_E246_actor_3_119",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_120",
      "operation": "M64_T22_E246_actor_3_120",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_121",
      "operation": "M64_T22_E246_actor_3_121",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E246_actor_3_122",
      "operation": "M64_T22_E246_actor_3_122",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E246",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_123",
      "operation": "M64_T22_E245_actor_3_123",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_124",
      "operation": "M64_T22_E245_actor_3_124",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_125",
      "operation": "M64_T22_E245_actor_3_125",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_126",
      "operation": "M64_T22_E245_actor_3_126",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_127",
      "operation": "M64_T22_E245_actor_3_127",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_128",
      "operation": "M64_T22_E245_actor_3_128",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_129",
      "operation": "M64_T22_E245_actor_3_129",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T22_E245_actor_3_130",
      "operation": "M64_T22_E245_actor_3_130",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E245",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T23_M64_internal_actor_15_131",
      "operation": "M64_T23_M64_internal_actor_15_131",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T23_M64_internal_actor_15_132",
      "operation": "M64_T23_M64_internal_actor_15_132",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_133",
      "operation": "M64_T24_M64_internal_actor_15_133",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_134",
      "operation": "M64_T24_M64_internal_actor_15_134",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_135",
      "operation": "M64_T24_M64_internal_actor_15_135",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_136",
      "operation": "M64_T24_M64_internal_actor_15_136",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_137",
      "operation": "M64_T24_M64_internal_actor_15_137",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_138",
      "operation": "M64_T24_M64_internal_actor_15_138",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_139",
      "operation": "M64_T24_M64_internal_actor_15_139",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T24_M64_internal_actor_15_140",
      "operation": "M64_T24_M64_internal_actor_15_140",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M64-internal",
      "actor": "actor_15",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M64_T25_E247_actor_3_141",
      "operation": "M64_T25_E247_actor_3_141",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T25_E247_actor_3_142",
      "operation": "M64_T25_E247_actor_3_142",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T25_E247_actor_3_143",
      "operation": "M64_T25_E247_actor_3_143",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T25_E247_actor_3_144",
      "operation": "M64_T25_E247_actor_3_144",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M64_T26_E247_actor_16_145",
      "operation": "M64_T26_E247_actor_16_145",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E247",
      "actor": "actor_16",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M64-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M64_T01_E243_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T01_E243_actor_2_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T02_E246_actor_3_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T03_E079_actor_4_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E260_actor_5_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E080_actor_5_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E254_actor_5_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E256_actor_5_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E260_actor_6_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E080_actor_6_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E254_actor_6_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E256_actor_6_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E260_actor_7_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E080_actor_7_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E254_actor_7_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E256_actor_7_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E260_actor_8_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E080_actor_8_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E254_actor_8_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T04_E256_actor_8_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E260_actor_5_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E080_actor_5_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E254_actor_5_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E256_actor_5_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E260_actor_6_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E080_actor_6_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E254_actor_6_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E256_actor_6_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E260_actor_7_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E080_actor_7_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E254_actor_7_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E256_actor_7_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E260_actor_8_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E080_actor_8_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E254_actor_8_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T05_E256_actor_8_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E260_actor_5_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E080_actor_5_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E254_actor_5_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E256_actor_5_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E260_actor_6_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E080_actor_6_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E254_actor_6_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E256_actor_6_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E260_actor_7_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E080_actor_7_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E254_actor_7_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E256_actor_7_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E260_actor_8_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E080_actor_8_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E254_actor_8_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T06_E256_actor_8_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T07_E482_actor_9_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T07_E083_actor_9_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T07_E482_actor_10_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T07_E083_actor_10_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T08_E482_actor_9_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T08_E083_actor_9_57",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T08_E482_actor_10_58",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T08_E083_actor_10_59",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T09_E247_actor_3_60",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T10_E247_actor_3_61",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T10_E247_actor_3_62",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T10_E482_actor_3_63",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T10_E482_actor_3_64",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T11_E248_actor_11_65",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T11_E248_actor_11_66",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T12_E483_actor_12_67",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T13_E483_actor_12_68",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T14_E261_actor_12_69",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T15_E484_actor_12_70",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T16_E484_actor_12_71",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T17_E262_actor_13_72",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T18_E262_actor_13_73",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T18_E262_actor_13_74",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T18_E262_actor_13_75",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T19_E262_actor_13_76",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T19_E262_actor_13_77",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_78",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_79",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_80",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_81",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_82",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E081_actor_14_83",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_84",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_85",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_86",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_87",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_88",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E082_actor_14_89",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_90",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_91",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_92",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_93",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_94",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E253_actor_14_95",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_96",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_97",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_98",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_99",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_100",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E255_actor_14_101",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_102",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_103",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_104",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_105",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_106",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E244_actor_14_107",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_108",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_109",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_110",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_111",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_112",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T20_E245_actor_14_113",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T21_E246_actor_3_114",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_115",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_116",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_117",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_118",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_119",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_120",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_121",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E246_actor_3_122",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_123",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_124",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_125",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_126",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_127",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_128",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_129",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T22_E245_actor_3_130",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T23_M64_internal_actor_15_131",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T23_M64_internal_actor_15_132",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_133",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_134",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_135",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_136",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_137",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_138",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_139",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T24_M64_internal_actor_15_140",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T25_E247_actor_3_141",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T25_E247_actor_3_142",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T25_E247_actor_3_143",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T25_E247_actor_3_144",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M64_T26_E247_actor_16_145",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M64-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "period",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E243",
      "expires_as": "ix://agent-ix/ix-board/E482",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E262"
      ]
    },
    {
      "id": "freshness",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/E260",
      "expires_as": "ix://agent-ix/ix-board/E262",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E262"
      ]
    }
  ]
}
---
# M64. Measurement and publishing

New SPEC for SWM-1618. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

## Header

- Owner: each measurement producer for its own series (ix-build metrics and capacity samples, relay OTLP push and fleet collector, `ix-team-exporter`, Board saturation collector, trace extraction, session cost, review statistics). Board owns the analytical projections.
- Subject: one series for one publication period. Identity: series id plus period, with the run id of M57 (identity 33 for source runs where a provider is read).
- Spec home: the producer's repository, `spec/machines/measurement/`; the shared table is defined once in `ix-board/spec/machines/measurement/` and referenced.
- Initial state: Scheduled.
- Terminal states for the period: Published then Expired, Failed, Expired.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Scheduled: E243 schedule.declared
    Scheduled --> Collecting: E246 run started or E079 discovery started
    Collecting --> Collecting: E260, E080, E254, E256 sample accepted
    Collecting --> Complete: E482 or E083, full coverage
    Collecting --> Partial: E482 or E083, incomplete coverage
    Collecting --> Failed: E247 run failed
    Complete --> Publishing: E483
    Partial --> Publishing: E483
    Publishing --> Published: E261
    Publishing --> Failed: E484 certain failure
    Published --> Expired: E262
    Complete --> Expired: E262
    Partial --> Expired: E262
    Scheduled --> Expired: E262
    Failed --> [*]
    Expired --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M64-T01 | (none) | E243 `schedule.declared` | Service or program owner | G64-1 | Scheduled | Register the series, its source, period and freshness limit | none |
| M64-T02 | Scheduled | E246 `schedule.started` | Scheduled worker | G64-2 | Collecting | Open the period's sample set under the run id | none |
| M64-T03 | Scheduled | E079 `capacity.discovery_started` | Capacity controller | G64-2 | Collecting | Same, for a capacity campaign | none |
| M64-T04 | Collecting | E260 `measurement.collected`, E080 `capacity.sampled`, E254 `probe.finished`, E256 `cache.publication_finished` | Exporter, host metrics producer, probe worker, cache publisher | G64-3, G64-4 | Collecting | Append the samples | none |
| M64-T05 | Collecting | same four | same | G64-3 or G64-4 false | Collecting | Refuse the samples; count the refusal in coverage | E003 |
| M64-T06 | Collecting | same four | same | G64-4 unknown (no usable timestamp) | Collecting | Do not append; record a coverage gap | none |
| M64-T07 | Collecting | E482 `measurement.period_closed`, or E083 `capacity.discovery_ended` | Measurement producer, capacity controller | G64-5 true | Complete | Seal the sample set | none |
| M64-T08 | Collecting | E482 or E083 | same | G64-5 false | Partial | Seal the sample set with its named gaps | none |
| M64-T09 | Collecting | E247 `schedule.finished`, result failed | Scheduled worker | none | Failed | Keep any samples as evidence, not as a result | none |
| M64-T10 | Collecting | E247, result success, no E482 seen | Scheduled worker | G64-5 evaluated now | Complete or Partial | Seal as T07 or T08 | none |
| M64-T11 | Scheduled, Collecting | E248 `schedule.overdue` | Scheduler | none | same | No move. M14 opens the intervention for the series owner | none |
| M64-T12 | Complete | E483 `measurement.publication_started` | Publisher | G64-6 | Publishing | Persist immutable publication_attempt binding series, period, sealed sample_set_revision, evidence cut, original collected_at/expires_at, exact target and target ordering/CAS revision | none |
| M64-T13 | Partial | E483 | Publisher | G64-6, G64-7 | Publishing | Same exact attempt binding as T12; preserve Partial status and named gaps | none |
| M64-T14 | Publishing | E261 `measurement.published` | Publisher | G64-8 exact readback matches attempt/sealed revision/cut/target and original data age | Published | Record target receipt for this immutable attempt; historical publication cannot replace a newer current period or refresh collected_at/expires_at; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 | none |
| M64-T15 | Publishing | E484 `measurement.publication_failed`, certain | Publisher | none | Failed | Record the cause; the sealed samples stay available for a new attempt identity | none |
| M64-T16 | Publishing | E484, uncertain | Publisher | none | Publishing | Read the exact attempt target/version/sealed payload back; only exact G64-8 can complete. Unknown/conflict stays Publishing and prohibits a second write | none |
| M64-T17 | Published | E262 `measurement.expired` | Measurement clock | none | Expired | Mark the period no longer current; the data stays readable as history | none |
| M64-T18 | Scheduled, Complete, Partial | E262 | Measurement clock | none | Expired | Record that the period was never published | none |
| M64-T19 | Collecting, Publishing | E262 | Measurement clock | none | same | No move; the run still owns the period. The reading shows as stale to consumers (M65) | none |
| M64-T20 | any non-terminal | E081 `capacity.changed`, E082 `capacity.overload_detected`, E253 `probe.started`, E255 `cache.publication_requested`, E244, E245 | their producers | none | same | Annotate the series; no state change. E244 and E245 move M57, not this machine | none |
| M64-T21 | Collecting | E246 with the same run id after a collector restart | Scheduled worker | G64-2 | Collecting | Resume the same sample set | none |
| M64-T22 | any | E246 or E245 from a second run for the same period while one is live | Scheduled worker | none | same | Refuse; M57's claim is exclusive | none |
| M64-T23 | Failed, Expired | any sample or publication event | any | none | same | Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period | none |
| M64-T24 | any | any event already processed | any | duplicate | same | None | none |

| M64-T25 | Scheduled, Collecting, Complete, Partial | E247 cancelled | Scheduled worker | exact run claim; explicit cancellation | Failed | Preserve samples as evidence; record cancelled cause; new attempt needs new run identity | none |
| M64-T26 | Publishing | E247 interrupted | Scheduled worker recovery | publication outcome unknown | Publishing | Read target by publication identity before any rewrite; never infer absent from timeout | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G64-1 declared source | The series names its producer, source, labels, period and freshness limit | The producer's schedule declaration | Refuse |
| G64-2 run owns the period | The run holds M57's exclusive claim for this job and period | M57 record | Refuse |
| G64-3 series identity | Sample labels match the declared series | Declaration | Refuse sample |
| G64-4 valid sample time | The sample has a producer timestamp inside the period | The sample | Do not append; gap recorded |
| G64-5 coverage | Every declared source and host reported for the period | Sample set against the declaration | Treated as false: Partial |
| G64-6 sealed | The sample set is sealed and unchanged since | Sample set revision | Refuse |
| G64-7 partial labelled | The published form states the coverage and gaps | Publication payload | Refuse |
| G64-8 publication readback | Readback exactly matches series, period, publication_attempt, sealed sample_set_revision/evidence cut, payload reference, target identity and original collected_at/expiry. Current-slot CAS succeeds only when no newer period/cut owns it | Authenticated target receipt bound to immutable attempt | Stay Publishing; no overwrite or second write |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Period end | Measurement producer | E482 |
| Freshness limit of a series | Measurement clock of the producer | E262 |
| Run deadline | M57 scheduler | E248 (no move here) |

## Behavioral invariants

1. A published figure names its series, period, coverage and the time it was collected.
2. A Partial period is never published as complete.
3. One run owns a period's collection at a time.
4. A measurement never moves a case. Consumers (M13 capacity, M65 views, M66 improvement) read it as evidence.

## Existing code

| Existing | Disposition |
|---|---|
| ix-build metrics, events and capacity samples; sizing and memory history | Kept as producers (E080, E260) |
| Relay OTLP push and fleet collector (audit 03 row 37) | Kept; it has no state today. It gains the period, coverage and publication outcome |
| `ix-team-exporter`, team metrics, review statistics, session cost, retro cost and delta | Kept as series producers |
| Board saturation collector, trace extraction, flow reports | Kept; registered as declared schedules (T3 9.7). Audit 04 lists them failing or exiting 1 today with nothing recording it; here that is E247 failed or E248, visible per period |
| Scheduled display publishers (`ix-display-flow`, `-flow-feed`, `-round`) | Kept as publishers (E483, E261, E484) |
| Block-reason sets in ix-build `config.rs` and `metrics.rs` | One declared enumeration (T3 10.4); outside this machine |

No implemented transition list exists in the audits for these parts: they are "criteria only" or "none".

## Checks

- Reachable: Scheduled (T01); Collecting (T02, T03); Complete (T07); Partial (T08); Publishing (T12, T13); Published (T14); Failed (T09, T15); Expired (T17, T18).
- Exits: Scheduled T02, T03, T18; Collecting T07 to T10; Complete T12, T18; Partial T13, T18; Publishing T14, T15; Published T17.
- T3 events: E079, E080, E081, E082, E083, E243 to E248, E253 to E256, E260, E261, E262 all used.
- Missing from the catalogue: period close (E482), publication start (E483), publication failure (E484).

## Changes to T3's register

Published is listed by T3 as terminal for the period; this table lets Published move to Expired, which T3 also lists as terminal. Both stay terminal in the sense that no further work happens on the period. No state added or removed.



## Authority dispositions

D101: durable per-period series records are required for capacity, saturation, quota, forecast inputs and status figures consumed by decisions. Other exporters may use M57 run outcomes. D102 remains OWNER/series-owner policy: no freshness default. Missing freshness prevents G64-1 registration as decision-readable, and historical records cannot become current through an assumed age. Other services' declarations remain their owners' work.

## Input and output closure

Catalogue events named in rows: E003, E079, E080, E081, E082, E083, E240, E243, E244, E245, E246, E247, E248, E253, E254, E255, E256, E260, E261, E262, E482, E483, E484. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| series | String | 0..1 |  |
| period | String | 0..1 |  |
| source_run | String | 0..1 |  |
| producer | String | 0..1 |  |
| sample_set_revision | Integer | 0..1 | min: 0 |
| coverage | JsonObject | 0..1 |  |
| publication_attempt | String | 0..1 |  |
| target | String | 0..1 |  |
| publication_receipt | String | 0..1 |  |
| freshness_policy_revision | String | 0..1 |  |
| eligible_M64_T01 | Boolean | 1..1 | |
| eligible_M64_T02 | Boolean | 1..1 | |
| eligible_M64_T03 | Boolean | 1..1 | |
| eligible_M64_T04 | Boolean | 1..1 | |
| eligible_M64_T05 | Boolean | 1..1 | |
| eligible_M64_T06 | Boolean | 1..1 | |
| eligible_M64_T07 | Boolean | 1..1 | |
| eligible_M64_T08 | Boolean | 1..1 | |
| eligible_M64_T09 | Boolean | 1..1 | |
| eligible_M64_T10 | Boolean | 1..1 | |
| eligible_M64_T11 | Boolean | 1..1 | |
| eligible_M64_T12 | Boolean | 1..1 | |
| eligible_M64_T13 | Boolean | 1..1 | |
| eligible_M64_T14 | Boolean | 1..1 | |
| eligible_M64_T15 | Boolean | 1..1 | |
| eligible_M64_T16 | Boolean | 1..1 | |
| eligible_M64_T17 | Boolean | 1..1 | |
| eligible_M64_T18 | Boolean | 1..1 | |
| eligible_M64_T19 | Boolean | 1..1 | |
| eligible_M64_T20 | Boolean | 1..1 | |
| eligible_M64_T21 | Boolean | 1..1 | |
| eligible_M64_T22 | Boolean | 1..1 | |
| eligible_M64_T23 | Boolean | 1..1 | |
| eligible_M64_T24 | Boolean | 1..1 | |
| eligible_M64_T25 | Boolean | 1..1 | |
| eligible_M64_T26 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### Qualified_M64_T01_E243_actor_1_0

Binding M64_T01_E243_actor_1_0 additionally requires the exact authenticated actor/event and source row M64_T01. eligible_M64_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T01 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T01_E243_actor_2_1

Binding M64_T01_E243_actor_2_1 additionally requires the exact authenticated actor/event and source row M64_T01. eligible_M64_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T01 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T02_E246_actor_3_2

Binding M64_T02_E246_actor_3_2 additionally requires the exact authenticated actor/event and source row M64_T02. eligible_M64_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T02 = true and self.current_state = "Scheduled" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T03_E079_actor_4_3

Binding M64_T03_E079_actor_4_3 additionally requires the exact authenticated actor/event and source row M64_T03. eligible_M64_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T03 = true and self.current_state = "Scheduled" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E260_actor_5_4

Binding M64_T04_E260_actor_5_4 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E080_actor_5_5

Binding M64_T04_E080_actor_5_5 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E254_actor_5_6

Binding M64_T04_E254_actor_5_6 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E256_actor_5_7

Binding M64_T04_E256_actor_5_7 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E260_actor_6_8

Binding M64_T04_E260_actor_6_8 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E080_actor_6_9

Binding M64_T04_E080_actor_6_9 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E254_actor_6_10

Binding M64_T04_E254_actor_6_10 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E256_actor_6_11

Binding M64_T04_E256_actor_6_11 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E260_actor_7_12

Binding M64_T04_E260_actor_7_12 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E080_actor_7_13

Binding M64_T04_E080_actor_7_13 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E254_actor_7_14

Binding M64_T04_E254_actor_7_14 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E256_actor_7_15

Binding M64_T04_E256_actor_7_15 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E260_actor_8_16

Binding M64_T04_E260_actor_8_16 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E080_actor_8_17

Binding M64_T04_E080_actor_8_17 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E254_actor_8_18

Binding M64_T04_E254_actor_8_18 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T04_E256_actor_8_19

Binding M64_T04_E256_actor_8_19 additionally requires the exact authenticated actor/event and source row M64_T04. eligible_M64_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T04 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E260_actor_5_20

Binding M64_T05_E260_actor_5_20 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E080_actor_5_21

Binding M64_T05_E080_actor_5_21 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E254_actor_5_22

Binding M64_T05_E254_actor_5_22 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E256_actor_5_23

Binding M64_T05_E256_actor_5_23 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E260_actor_6_24

Binding M64_T05_E260_actor_6_24 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E080_actor_6_25

Binding M64_T05_E080_actor_6_25 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E254_actor_6_26

Binding M64_T05_E254_actor_6_26 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E256_actor_6_27

Binding M64_T05_E256_actor_6_27 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E260_actor_7_28

Binding M64_T05_E260_actor_7_28 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E080_actor_7_29

Binding M64_T05_E080_actor_7_29 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E254_actor_7_30

Binding M64_T05_E254_actor_7_30 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E256_actor_7_31

Binding M64_T05_E256_actor_7_31 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E260_actor_8_32

Binding M64_T05_E260_actor_8_32 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E080_actor_8_33

Binding M64_T05_E080_actor_8_33 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E254_actor_8_34

Binding M64_T05_E254_actor_8_34 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T05_E256_actor_8_35

Binding M64_T05_E256_actor_8_35 additionally requires the exact authenticated actor/event and source row M64_T05. eligible_M64_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T05 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E260_actor_5_36

Binding M64_T06_E260_actor_5_36 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E080_actor_5_37

Binding M64_T06_E080_actor_5_37 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E254_actor_5_38

Binding M64_T06_E254_actor_5_38 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E256_actor_5_39

Binding M64_T06_E256_actor_5_39 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E260_actor_6_40

Binding M64_T06_E260_actor_6_40 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E080_actor_6_41

Binding M64_T06_E080_actor_6_41 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E254_actor_6_42

Binding M64_T06_E254_actor_6_42 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E256_actor_6_43

Binding M64_T06_E256_actor_6_43 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E260_actor_7_44

Binding M64_T06_E260_actor_7_44 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E080_actor_7_45

Binding M64_T06_E080_actor_7_45 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E254_actor_7_46

Binding M64_T06_E254_actor_7_46 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E256_actor_7_47

Binding M64_T06_E256_actor_7_47 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E260_actor_8_48

Binding M64_T06_E260_actor_8_48 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E080_actor_8_49

Binding M64_T06_E080_actor_8_49 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E254_actor_8_50

Binding M64_T06_E254_actor_8_50 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T06_E256_actor_8_51

Binding M64_T06_E256_actor_8_51 additionally requires the exact authenticated actor/event and source row M64_T06. eligible_M64_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T06 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T07_E482_actor_9_52

Binding M64_T07_E482_actor_9_52 additionally requires the exact authenticated actor/event and source row M64_T07. eligible_M64_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T07 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T07_E083_actor_9_53

Binding M64_T07_E083_actor_9_53 additionally requires the exact authenticated actor/event and source row M64_T07. eligible_M64_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T07 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T07_E482_actor_10_54

Binding M64_T07_E482_actor_10_54 additionally requires the exact authenticated actor/event and source row M64_T07. eligible_M64_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T07 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T07_E083_actor_10_55

Binding M64_T07_E083_actor_10_55 additionally requires the exact authenticated actor/event and source row M64_T07. eligible_M64_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T07 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T08_E482_actor_9_56

Binding M64_T08_E482_actor_9_56 additionally requires the exact authenticated actor/event and source row M64_T08. eligible_M64_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T08 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T08_E083_actor_9_57

Binding M64_T08_E083_actor_9_57 additionally requires the exact authenticated actor/event and source row M64_T08. eligible_M64_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T08 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T08_E482_actor_10_58

Binding M64_T08_E482_actor_10_58 additionally requires the exact authenticated actor/event and source row M64_T08. eligible_M64_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T08 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T08_E083_actor_10_59

Binding M64_T08_E083_actor_10_59 additionally requires the exact authenticated actor/event and source row M64_T08. eligible_M64_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T08 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T09_E247_actor_3_60

Binding M64_T09_E247_actor_3_60 additionally requires the exact authenticated actor/event and source row M64_T09. eligible_M64_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T09 = true and self.current_state = "Collecting" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T10_E247_actor_3_61

Binding M64_T10_E247_actor_3_61 additionally requires the exact authenticated actor/event and source row M64_T10. eligible_M64_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T10 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T10_E247_actor_3_62

Binding M64_T10_E247_actor_3_62 additionally requires the exact authenticated actor/event and source row M64_T10. eligible_M64_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T10 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T10_E482_actor_3_63

Binding M64_T10_E482_actor_3_63 additionally requires the exact authenticated actor/event and source row M64_T10. eligible_M64_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T10 = true and self.current_state = "Collecting" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T10_E482_actor_3_64

Binding M64_T10_E482_actor_3_64 additionally requires the exact authenticated actor/event and source row M64_T10. eligible_M64_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T10 = true and self.current_state = "Collecting" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T11_E248_actor_11_65

Binding M64_T11_E248_actor_11_65 additionally requires the exact authenticated actor/event and source row M64_T11. eligible_M64_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T11 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T11_E248_actor_11_66

Binding M64_T11_E248_actor_11_66 additionally requires the exact authenticated actor/event and source row M64_T11. eligible_M64_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T11 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T12_E483_actor_12_67

Binding M64_T12_E483_actor_12_67 additionally requires the exact authenticated actor/event and source row M64_T12. eligible_M64_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T12 = true and self.current_state = "Complete" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T13_E483_actor_12_68

Binding M64_T13_E483_actor_12_68 additionally requires the exact authenticated actor/event and source row M64_T13. eligible_M64_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T13 = true and self.current_state = "Partial" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T14_E261_actor_12_69

Binding M64_T14_E261_actor_12_69 additionally requires the exact authenticated actor/event and source row M64_T14. eligible_M64_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T14 = true and self.current_state = "Publishing" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T15_E484_actor_12_70

Binding M64_T15_E484_actor_12_70 additionally requires the exact authenticated actor/event and source row M64_T15. eligible_M64_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T15 = true and self.current_state = "Publishing" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T16_E484_actor_12_71

Binding M64_T16_E484_actor_12_71 additionally requires the exact authenticated actor/event and source row M64_T16. eligible_M64_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T16 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T17_E262_actor_13_72

Binding M64_T17_E262_actor_13_72 additionally requires the exact authenticated actor/event and source row M64_T17. eligible_M64_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T17 = true and self.current_state = "Published" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T18_E262_actor_13_73

Binding M64_T18_E262_actor_13_73 additionally requires the exact authenticated actor/event and source row M64_T18. eligible_M64_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T18 = true and self.current_state = "Scheduled" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T18_E262_actor_13_74

Binding M64_T18_E262_actor_13_74 additionally requires the exact authenticated actor/event and source row M64_T18. eligible_M64_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T18 = true and self.current_state = "Complete" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T18_E262_actor_13_75

Binding M64_T18_E262_actor_13_75 additionally requires the exact authenticated actor/event and source row M64_T18. eligible_M64_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T18 = true and self.current_state = "Partial" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T19_E262_actor_13_76

Binding M64_T19_E262_actor_13_76 additionally requires the exact authenticated actor/event and source row M64_T19. eligible_M64_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T19 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T19_E262_actor_13_77

Binding M64_T19_E262_actor_13_77 additionally requires the exact authenticated actor/event and source row M64_T19. eligible_M64_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T19 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_78

Binding M64_T20_E081_actor_14_78 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_79

Binding M64_T20_E081_actor_14_79 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_80

Binding M64_T20_E081_actor_14_80 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_81

Binding M64_T20_E081_actor_14_81 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_82

Binding M64_T20_E081_actor_14_82 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E081_actor_14_83

Binding M64_T20_E081_actor_14_83 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_84

Binding M64_T20_E082_actor_14_84 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_85

Binding M64_T20_E082_actor_14_85 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_86

Binding M64_T20_E082_actor_14_86 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_87

Binding M64_T20_E082_actor_14_87 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_88

Binding M64_T20_E082_actor_14_88 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E082_actor_14_89

Binding M64_T20_E082_actor_14_89 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_90

Binding M64_T20_E253_actor_14_90 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_91

Binding M64_T20_E253_actor_14_91 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_92

Binding M64_T20_E253_actor_14_92 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_93

Binding M64_T20_E253_actor_14_93 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_94

Binding M64_T20_E253_actor_14_94 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E253_actor_14_95

Binding M64_T20_E253_actor_14_95 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_96

Binding M64_T20_E255_actor_14_96 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_97

Binding M64_T20_E255_actor_14_97 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_98

Binding M64_T20_E255_actor_14_98 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_99

Binding M64_T20_E255_actor_14_99 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_100

Binding M64_T20_E255_actor_14_100 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E255_actor_14_101

Binding M64_T20_E255_actor_14_101 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_102

Binding M64_T20_E244_actor_14_102 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_103

Binding M64_T20_E244_actor_14_103 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_104

Binding M64_T20_E244_actor_14_104 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_105

Binding M64_T20_E244_actor_14_105 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_106

Binding M64_T20_E244_actor_14_106 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E244_actor_14_107

Binding M64_T20_E244_actor_14_107 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_108

Binding M64_T20_E245_actor_14_108 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_109

Binding M64_T20_E245_actor_14_109 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_110

Binding M64_T20_E245_actor_14_110 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_111

Binding M64_T20_E245_actor_14_111 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_112

Binding M64_T20_E245_actor_14_112 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T20_E245_actor_14_113

Binding M64_T20_E245_actor_14_113 additionally requires the exact authenticated actor/event and source row M64_T20. eligible_M64_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T20 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T21_E246_actor_3_114

Binding M64_T21_E246_actor_3_114 additionally requires the exact authenticated actor/event and source row M64_T21. eligible_M64_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T21 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_115

Binding M64_T22_E246_actor_3_115 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_116

Binding M64_T22_E246_actor_3_116 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_117

Binding M64_T22_E246_actor_3_117 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_118

Binding M64_T22_E246_actor_3_118 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_119

Binding M64_T22_E246_actor_3_119 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_120

Binding M64_T22_E246_actor_3_120 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_121

Binding M64_T22_E246_actor_3_121 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E246_actor_3_122

Binding M64_T22_E246_actor_3_122 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_123

Binding M64_T22_E245_actor_3_123 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_124

Binding M64_T22_E245_actor_3_124 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_125

Binding M64_T22_E245_actor_3_125 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_126

Binding M64_T22_E245_actor_3_126 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_127

Binding M64_T22_E245_actor_3_127 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_128

Binding M64_T22_E245_actor_3_128 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_129

Binding M64_T22_E245_actor_3_129 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T22_E245_actor_3_130

Binding M64_T22_E245_actor_3_130 additionally requires the exact authenticated actor/event and source row M64_T22. eligible_M64_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T22 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T23_M64_internal_actor_15_131

Binding M64_T23_M64_internal_actor_15_131 additionally requires the exact authenticated actor/event and source row M64_T23. eligible_M64_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T23 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T23_M64_internal_actor_15_132

Binding M64_T23_M64_internal_actor_15_132 additionally requires the exact authenticated actor/event and source row M64_T23. eligible_M64_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T23 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_133

Binding M64_T24_M64_internal_actor_15_133 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_134

Binding M64_T24_M64_internal_actor_15_134 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Collecting" and self.resolved_target = "Collecting" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_135

Binding M64_T24_M64_internal_actor_15_135 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Complete" and self.resolved_target = "Complete" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_136

Binding M64_T24_M64_internal_actor_15_136 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Partial" and self.resolved_target = "Partial" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_137

Binding M64_T24_M64_internal_actor_15_137 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Failed" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_138

Binding M64_T24_M64_internal_actor_15_138 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_139

Binding M64_T24_M64_internal_actor_15_139 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Published" and self.resolved_target = "Published" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T24_M64_internal_actor_15_140

Binding M64_T24_M64_internal_actor_15_140 additionally requires the exact authenticated actor/event and source row M64_T24. eligible_M64_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T24 = true and self.current_state = "Expired" and self.resolved_target = "Expired" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T25_E247_actor_3_141

Binding M64_T25_E247_actor_3_141 additionally requires the exact authenticated actor/event and source row M64_T25. eligible_M64_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T25 = true and self.current_state = "Scheduled" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T25_E247_actor_3_142

Binding M64_T25_E247_actor_3_142 additionally requires the exact authenticated actor/event and source row M64_T25. eligible_M64_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T25 = true and self.current_state = "Collecting" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T25_E247_actor_3_143

Binding M64_T25_E247_actor_3_143 additionally requires the exact authenticated actor/event and source row M64_T25. eligible_M64_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T25 = true and self.current_state = "Complete" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T25_E247_actor_3_144

Binding M64_T25_E247_actor_3_144 additionally requires the exact authenticated actor/event and source row M64_T25. eligible_M64_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T25 = true and self.current_state = "Partial" and self.resolved_target = "Failed" and self.expected_revision = self.subject_revision
```

### Qualified_M64_T26_E247_actor_16_145

Binding M64_T26_E247_actor_16_145 additionally requires the exact authenticated actor/event and source row M64_T26. eligible_M64_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.eligible_M64_T26 = true and self.current_state = "Publishing" and self.resolved_target = "Publishing" and self.expected_revision = self.subject_revision
```

## Operations

### M64_T01_E243_actor_1_0

Source row M64-T01; event E243; actor Service. Full guard: G64-1. Effects: Register the series, its source, period and freshness limit. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T01_E243_actor_1_0

### M64_T01_E243_actor_2_1

Source row M64-T01; event E243; actor program owner. Full guard: G64-1. Effects: Register the series, its source, period and freshness limit. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T01_E243_actor_2_1

### M64_T02_E246_actor_3_2

Source row M64-T02; event E246; actor Scheduled worker. Full guard: G64-2. Effects: Open the period's sample set under the run id. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T02_E246_actor_3_2

### M64_T03_E079_actor_4_3

Source row M64-T03; event E079; actor Capacity controller. Full guard: G64-2. Effects: Same, for a capacity campaign. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T03_E079_actor_4_3

### M64_T04_E260_actor_5_4

Source row M64-T04; event E260; actor Exporter. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E260_actor_5_4

### M64_T04_E080_actor_5_5

Source row M64-T04; event E080; actor Exporter. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E080_actor_5_5

### M64_T04_E254_actor_5_6

Source row M64-T04; event E254; actor Exporter. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E254_actor_5_6

### M64_T04_E256_actor_5_7

Source row M64-T04; event E256; actor Exporter. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E256_actor_5_7

### M64_T04_E260_actor_6_8

Source row M64-T04; event E260; actor host metrics producer. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E260_actor_6_8

### M64_T04_E080_actor_6_9

Source row M64-T04; event E080; actor host metrics producer. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E080_actor_6_9

### M64_T04_E254_actor_6_10

Source row M64-T04; event E254; actor host metrics producer. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E254_actor_6_10

### M64_T04_E256_actor_6_11

Source row M64-T04; event E256; actor host metrics producer. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E256_actor_6_11

### M64_T04_E260_actor_7_12

Source row M64-T04; event E260; actor probe worker. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E260_actor_7_12

### M64_T04_E080_actor_7_13

Source row M64-T04; event E080; actor probe worker. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E080_actor_7_13

### M64_T04_E254_actor_7_14

Source row M64-T04; event E254; actor probe worker. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E254_actor_7_14

### M64_T04_E256_actor_7_15

Source row M64-T04; event E256; actor probe worker. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E256_actor_7_15

### M64_T04_E260_actor_8_16

Source row M64-T04; event E260; actor cache publisher. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E260_actor_8_16

### M64_T04_E080_actor_8_17

Source row M64-T04; event E080; actor cache publisher. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E080_actor_8_17

### M64_T04_E254_actor_8_18

Source row M64-T04; event E254; actor cache publisher. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E254_actor_8_18

### M64_T04_E256_actor_8_19

Source row M64-T04; event E256; actor cache publisher. Full guard: G64-3, G64-4. Effects: Append the samples. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T04_E256_actor_8_19

### M64_T05_E260_actor_5_20

Source row M64-T05; event E260; actor Exporter. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E260_actor_5_20

### M64_T05_E080_actor_5_21

Source row M64-T05; event E080; actor Exporter. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E080_actor_5_21

### M64_T05_E254_actor_5_22

Source row M64-T05; event E254; actor Exporter. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E254_actor_5_22

### M64_T05_E256_actor_5_23

Source row M64-T05; event E256; actor Exporter. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E256_actor_5_23

### M64_T05_E260_actor_6_24

Source row M64-T05; event E260; actor host metrics producer. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E260_actor_6_24

### M64_T05_E080_actor_6_25

Source row M64-T05; event E080; actor host metrics producer. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E080_actor_6_25

### M64_T05_E254_actor_6_26

Source row M64-T05; event E254; actor host metrics producer. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E254_actor_6_26

### M64_T05_E256_actor_6_27

Source row M64-T05; event E256; actor host metrics producer. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E256_actor_6_27

### M64_T05_E260_actor_7_28

Source row M64-T05; event E260; actor probe worker. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E260_actor_7_28

### M64_T05_E080_actor_7_29

Source row M64-T05; event E080; actor probe worker. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E080_actor_7_29

### M64_T05_E254_actor_7_30

Source row M64-T05; event E254; actor probe worker. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E254_actor_7_30

### M64_T05_E256_actor_7_31

Source row M64-T05; event E256; actor probe worker. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E256_actor_7_31

### M64_T05_E260_actor_8_32

Source row M64-T05; event E260; actor cache publisher. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E260_actor_8_32

### M64_T05_E080_actor_8_33

Source row M64-T05; event E080; actor cache publisher. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E080_actor_8_33

### M64_T05_E254_actor_8_34

Source row M64-T05; event E254; actor cache publisher. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E254_actor_8_34

### M64_T05_E256_actor_8_35

Source row M64-T05; event E256; actor cache publisher. Full guard: G64-3 or G64-4 false. Effects: Refuse the samples; count the refusal in coverage. Emission: E003. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T05_E256_actor_8_35

### M64_T06_E260_actor_5_36

Source row M64-T06; event E260; actor Exporter. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E260_actor_5_36

### M64_T06_E080_actor_5_37

Source row M64-T06; event E080; actor Exporter. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E080_actor_5_37

### M64_T06_E254_actor_5_38

Source row M64-T06; event E254; actor Exporter. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E254_actor_5_38

### M64_T06_E256_actor_5_39

Source row M64-T06; event E256; actor Exporter. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E256_actor_5_39

### M64_T06_E260_actor_6_40

Source row M64-T06; event E260; actor host metrics producer. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E260_actor_6_40

### M64_T06_E080_actor_6_41

Source row M64-T06; event E080; actor host metrics producer. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E080_actor_6_41

### M64_T06_E254_actor_6_42

Source row M64-T06; event E254; actor host metrics producer. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E254_actor_6_42

### M64_T06_E256_actor_6_43

Source row M64-T06; event E256; actor host metrics producer. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E256_actor_6_43

### M64_T06_E260_actor_7_44

Source row M64-T06; event E260; actor probe worker. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E260_actor_7_44

### M64_T06_E080_actor_7_45

Source row M64-T06; event E080; actor probe worker. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E080_actor_7_45

### M64_T06_E254_actor_7_46

Source row M64-T06; event E254; actor probe worker. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E254_actor_7_46

### M64_T06_E256_actor_7_47

Source row M64-T06; event E256; actor probe worker. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E256_actor_7_47

### M64_T06_E260_actor_8_48

Source row M64-T06; event E260; actor cache publisher. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E260_actor_8_48

### M64_T06_E080_actor_8_49

Source row M64-T06; event E080; actor cache publisher. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E080_actor_8_49

### M64_T06_E254_actor_8_50

Source row M64-T06; event E254; actor cache publisher. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E254_actor_8_50

### M64_T06_E256_actor_8_51

Source row M64-T06; event E256; actor cache publisher. Full guard: G64-4 unknown (no usable timestamp). Effects: Do not append; record a coverage gap. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T06_E256_actor_8_51

### M64_T07_E482_actor_9_52

Source row M64-T07; event E482; actor Measurement producer. Full guard: G64-5 true. Effects: Seal the sample set. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T07_E482_actor_9_52

### M64_T07_E083_actor_9_53

Source row M64-T07; event E083; actor Measurement producer. Full guard: G64-5 true. Effects: Seal the sample set. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T07_E083_actor_9_53

### M64_T07_E482_actor_10_54

Source row M64-T07; event E482; actor capacity controller. Full guard: G64-5 true. Effects: Seal the sample set. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T07_E482_actor_10_54

### M64_T07_E083_actor_10_55

Source row M64-T07; event E083; actor capacity controller. Full guard: G64-5 true. Effects: Seal the sample set. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T07_E083_actor_10_55

### M64_T08_E482_actor_9_56

Source row M64-T08; event E482; actor Measurement producer. Full guard: G64-5 false. Effects: Seal the sample set with its named gaps. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T08_E482_actor_9_56

### M64_T08_E083_actor_9_57

Source row M64-T08; event E083; actor Measurement producer. Full guard: G64-5 false. Effects: Seal the sample set with its named gaps. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T08_E083_actor_9_57

### M64_T08_E482_actor_10_58

Source row M64-T08; event E482; actor capacity controller. Full guard: G64-5 false. Effects: Seal the sample set with its named gaps. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T08_E482_actor_10_58

### M64_T08_E083_actor_10_59

Source row M64-T08; event E083; actor capacity controller. Full guard: G64-5 false. Effects: Seal the sample set with its named gaps. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T08_E083_actor_10_59

### M64_T09_E247_actor_3_60

Source row M64-T09; event E247; actor Scheduled worker. Full guard: none. Effects: Keep any samples as evidence, not as a result. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T09_E247_actor_3_60

### M64_T10_E247_actor_3_61

Source row M64-T10; event E247; actor Scheduled worker. Full guard: G64-5 evaluated now. Effects: Seal as T07 or T08. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T10_E247_actor_3_61

### M64_T10_E247_actor_3_62

Source row M64-T10; event E247; actor Scheduled worker. Full guard: G64-5 evaluated now. Effects: Seal as T07 or T08. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T10_E247_actor_3_62

### M64_T10_E482_actor_3_63

Source row M64-T10; event E482; actor Scheduled worker. Full guard: G64-5 evaluated now. Effects: Seal as T07 or T08. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T10_E482_actor_3_63

### M64_T10_E482_actor_3_64

Source row M64-T10; event E482; actor Scheduled worker. Full guard: G64-5 evaluated now. Effects: Seal as T07 or T08. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T10_E482_actor_3_64

### M64_T11_E248_actor_11_65

Source row M64-T11; event E248; actor Scheduler. Full guard: none. Effects: No move. M14 opens the intervention for the series owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T11_E248_actor_11_65

### M64_T11_E248_actor_11_66

Source row M64-T11; event E248; actor Scheduler. Full guard: none. Effects: No move. M14 opens the intervention for the series owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T11_E248_actor_11_66

### M64_T12_E483_actor_12_67

Source row M64-T12; event E483; actor Publisher. Full guard: G64-6. Effects: Persist immutable publication_attempt binding series, period, sealed sample_set_revision, evidence cut, original collected_at/expires_at, exact target and target ordering/CAS revision. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T12_E483_actor_12_67

### M64_T13_E483_actor_12_68

Source row M64-T13; event E483; actor Publisher. Full guard: G64-6, G64-7. Effects: Same exact attempt binding as T12; preserve Partial status and named gaps. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T13_E483_actor_12_68

### M64_T14_E261_actor_12_69

Source row M64-T14; event E261; actor Publisher. Full guard: G64-8 exact readback matches attempt/sealed revision/cut/target and original data age. Effects: Record target receipt for this immutable attempt; historical publication cannot replace a newer current period or refresh collected_at/expires_at; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T14_E261_actor_12_69

### M64_T15_E484_actor_12_70

Source row M64-T15; event E484; actor Publisher. Full guard: none. Effects: Record the cause; the sealed samples stay available for a new attempt identity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T15_E484_actor_12_70

### M64_T16_E484_actor_12_71

Source row M64-T16; event E484; actor Publisher. Full guard: none. Effects: Read the exact attempt target/version/sealed payload back; only exact G64-8 can complete. Unknown/conflict stays Publishing and prohibits a second write. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T16_E484_actor_12_71

### M64_T17_E262_actor_13_72

Source row M64-T17; event E262; actor Measurement clock. Full guard: none. Effects: Mark the period no longer current; the data stays readable as history. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T17_E262_actor_13_72

### M64_T18_E262_actor_13_73

Source row M64-T18; event E262; actor Measurement clock. Full guard: none. Effects: Record that the period was never published. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T18_E262_actor_13_73

### M64_T18_E262_actor_13_74

Source row M64-T18; event E262; actor Measurement clock. Full guard: none. Effects: Record that the period was never published. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T18_E262_actor_13_74

### M64_T18_E262_actor_13_75

Source row M64-T18; event E262; actor Measurement clock. Full guard: none. Effects: Record that the period was never published. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T18_E262_actor_13_75

### M64_T19_E262_actor_13_76

Source row M64-T19; event E262; actor Measurement clock. Full guard: none. Effects: No move; the run still owns the period. The reading shows as stale to consumers (M65). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T19_E262_actor_13_76

### M64_T19_E262_actor_13_77

Source row M64-T19; event E262; actor Measurement clock. Full guard: none. Effects: No move; the run still owns the period. The reading shows as stale to consumers (M65). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T19_E262_actor_13_77

### M64_T20_E081_actor_14_78

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_78

### M64_T20_E081_actor_14_79

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_79

### M64_T20_E081_actor_14_80

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_80

### M64_T20_E081_actor_14_81

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_81

### M64_T20_E081_actor_14_82

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_82

### M64_T20_E081_actor_14_83

Source row M64-T20; event E081; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E081_actor_14_83

### M64_T20_E082_actor_14_84

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_84

### M64_T20_E082_actor_14_85

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_85

### M64_T20_E082_actor_14_86

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_86

### M64_T20_E082_actor_14_87

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_87

### M64_T20_E082_actor_14_88

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_88

### M64_T20_E082_actor_14_89

Source row M64-T20; event E082; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E082_actor_14_89

### M64_T20_E253_actor_14_90

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_90

### M64_T20_E253_actor_14_91

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_91

### M64_T20_E253_actor_14_92

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_92

### M64_T20_E253_actor_14_93

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_93

### M64_T20_E253_actor_14_94

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_94

### M64_T20_E253_actor_14_95

Source row M64-T20; event E253; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E253_actor_14_95

### M64_T20_E255_actor_14_96

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_96

### M64_T20_E255_actor_14_97

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_97

### M64_T20_E255_actor_14_98

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_98

### M64_T20_E255_actor_14_99

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_99

### M64_T20_E255_actor_14_100

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_100

### M64_T20_E255_actor_14_101

Source row M64-T20; event E255; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E255_actor_14_101

### M64_T20_E244_actor_14_102

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_102

### M64_T20_E244_actor_14_103

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_103

### M64_T20_E244_actor_14_104

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_104

### M64_T20_E244_actor_14_105

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_105

### M64_T20_E244_actor_14_106

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_106

### M64_T20_E244_actor_14_107

Source row M64-T20; event E244; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E244_actor_14_107

### M64_T20_E245_actor_14_108

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_108

### M64_T20_E245_actor_14_109

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_109

### M64_T20_E245_actor_14_110

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_110

### M64_T20_E245_actor_14_111

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_111

### M64_T20_E245_actor_14_112

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_112

### M64_T20_E245_actor_14_113

Source row M64-T20; event E245; actor their producers. Full guard: none. Effects: Annotate the series; no state change. E244 and E245 move M57, not this machine. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T20_E245_actor_14_113

### M64_T21_E246_actor_3_114

Source row M64-T21; event E246; actor Scheduled worker. Full guard: G64-2. Effects: Resume the same sample set. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T21_E246_actor_3_114

### M64_T22_E246_actor_3_115

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_115

### M64_T22_E246_actor_3_116

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_116

### M64_T22_E246_actor_3_117

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_117

### M64_T22_E246_actor_3_118

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_118

### M64_T22_E246_actor_3_119

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_119

### M64_T22_E246_actor_3_120

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_120

### M64_T22_E246_actor_3_121

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_121

### M64_T22_E246_actor_3_122

Source row M64-T22; event E246; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E246_actor_3_122

### M64_T22_E245_actor_3_123

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_123

### M64_T22_E245_actor_3_124

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_124

### M64_T22_E245_actor_3_125

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_125

### M64_T22_E245_actor_3_126

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_126

### M64_T22_E245_actor_3_127

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_127

### M64_T22_E245_actor_3_128

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_128

### M64_T22_E245_actor_3_129

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_129

### M64_T22_E245_actor_3_130

Source row M64-T22; event E245; actor Scheduled worker. Full guard: none. Effects: Refuse; M57's claim is exclusive. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T22_E245_actor_3_130

### M64_T23_M64_internal_actor_15_131

Source row M64-T23; event M64-internal; actor any. Full guard: none. Effects: Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T23_M64_internal_actor_15_131

### M64_T23_M64_internal_actor_15_132

Source row M64-T23; event M64-internal; actor any. Full guard: none. Effects: Refuse; keep as late evidence. A retry is a new attempt with a new run id, linked to this period. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T23_M64_internal_actor_15_132

### M64_T24_M64_internal_actor_15_133

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_133

### M64_T24_M64_internal_actor_15_134

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_134

### M64_T24_M64_internal_actor_15_135

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_135

### M64_T24_M64_internal_actor_15_136

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_136

### M64_T24_M64_internal_actor_15_137

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_137

### M64_T24_M64_internal_actor_15_138

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_138

### M64_T24_M64_internal_actor_15_139

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_139

### M64_T24_M64_internal_actor_15_140

Source row M64-T24; event M64-internal; actor any. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T24_M64_internal_actor_15_140

### M64_T25_E247_actor_3_141

Source row M64-T25; event E247; actor Scheduled worker. Full guard: exact run claim; explicit cancellation. Effects: Preserve samples as evidence; record cancelled cause; new attempt needs new run identity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T25_E247_actor_3_141

### M64_T25_E247_actor_3_142

Source row M64-T25; event E247; actor Scheduled worker. Full guard: exact run claim; explicit cancellation. Effects: Preserve samples as evidence; record cancelled cause; new attempt needs new run identity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T25_E247_actor_3_142

### M64_T25_E247_actor_3_143

Source row M64-T25; event E247; actor Scheduled worker. Full guard: exact run claim; explicit cancellation. Effects: Preserve samples as evidence; record cancelled cause; new attempt needs new run identity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T25_E247_actor_3_143

### M64_T25_E247_actor_3_144

Source row M64-T25; event E247; actor Scheduled worker. Full guard: exact run claim; explicit cancellation. Effects: Preserve samples as evidence; record cancelled cause; new attempt needs new run identity. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T25_E247_actor_3_144

### M64_T26_E247_actor_16_145

Source row M64-T26; event E247; actor Scheduled worker recovery. Full guard: publication outcome unknown. Effects: Read target by publication identity before any rewrite; never infer absent from timeout. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M64_T26_E247_actor_16_145

## States

| State | Description |
|---|---|
| Scheduled | Initial. Meaning and obligations defined by Transition decisions. |
| Collecting | Meaning and obligations defined by Transition decisions. |
| Complete | Meaning and obligations defined by Transition decisions. |
| Partial | Meaning and obligations defined by Transition decisions. |
| Failed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Publishing | Meaning and obligations defined by Transition decisions. |
| Published | Meaning and obligations defined by Transition decisions. |
| Expired | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Scheduled | Scheduled | M64_T01_E243_actor_1_0 | Qualified_M64_T01_E243_actor_1_0 | |
| Scheduled | Scheduled | M64_T01_E243_actor_2_1 | Qualified_M64_T01_E243_actor_2_1 | |
| Scheduled | Collecting | M64_T02_E246_actor_3_2 | Qualified_M64_T02_E246_actor_3_2 | |
| Scheduled | Collecting | M64_T03_E079_actor_4_3 | Qualified_M64_T03_E079_actor_4_3 | |
| Collecting | Collecting | M64_T04_E260_actor_5_4 | Qualified_M64_T04_E260_actor_5_4 | |
| Collecting | Collecting | M64_T04_E080_actor_5_5 | Qualified_M64_T04_E080_actor_5_5 | |
| Collecting | Collecting | M64_T04_E254_actor_5_6 | Qualified_M64_T04_E254_actor_5_6 | |
| Collecting | Collecting | M64_T04_E256_actor_5_7 | Qualified_M64_T04_E256_actor_5_7 | |
| Collecting | Collecting | M64_T04_E260_actor_6_8 | Qualified_M64_T04_E260_actor_6_8 | |
| Collecting | Collecting | M64_T04_E080_actor_6_9 | Qualified_M64_T04_E080_actor_6_9 | |
| Collecting | Collecting | M64_T04_E254_actor_6_10 | Qualified_M64_T04_E254_actor_6_10 | |
| Collecting | Collecting | M64_T04_E256_actor_6_11 | Qualified_M64_T04_E256_actor_6_11 | |
| Collecting | Collecting | M64_T04_E260_actor_7_12 | Qualified_M64_T04_E260_actor_7_12 | |
| Collecting | Collecting | M64_T04_E080_actor_7_13 | Qualified_M64_T04_E080_actor_7_13 | |
| Collecting | Collecting | M64_T04_E254_actor_7_14 | Qualified_M64_T04_E254_actor_7_14 | |
| Collecting | Collecting | M64_T04_E256_actor_7_15 | Qualified_M64_T04_E256_actor_7_15 | |
| Collecting | Collecting | M64_T04_E260_actor_8_16 | Qualified_M64_T04_E260_actor_8_16 | |
| Collecting | Collecting | M64_T04_E080_actor_8_17 | Qualified_M64_T04_E080_actor_8_17 | |
| Collecting | Collecting | M64_T04_E254_actor_8_18 | Qualified_M64_T04_E254_actor_8_18 | |
| Collecting | Collecting | M64_T04_E256_actor_8_19 | Qualified_M64_T04_E256_actor_8_19 | |
| Collecting | Collecting | M64_T05_E260_actor_5_20 | Qualified_M64_T05_E260_actor_5_20 | |
| Collecting | Collecting | M64_T05_E080_actor_5_21 | Qualified_M64_T05_E080_actor_5_21 | |
| Collecting | Collecting | M64_T05_E254_actor_5_22 | Qualified_M64_T05_E254_actor_5_22 | |
| Collecting | Collecting | M64_T05_E256_actor_5_23 | Qualified_M64_T05_E256_actor_5_23 | |
| Collecting | Collecting | M64_T05_E260_actor_6_24 | Qualified_M64_T05_E260_actor_6_24 | |
| Collecting | Collecting | M64_T05_E080_actor_6_25 | Qualified_M64_T05_E080_actor_6_25 | |
| Collecting | Collecting | M64_T05_E254_actor_6_26 | Qualified_M64_T05_E254_actor_6_26 | |
| Collecting | Collecting | M64_T05_E256_actor_6_27 | Qualified_M64_T05_E256_actor_6_27 | |
| Collecting | Collecting | M64_T05_E260_actor_7_28 | Qualified_M64_T05_E260_actor_7_28 | |
| Collecting | Collecting | M64_T05_E080_actor_7_29 | Qualified_M64_T05_E080_actor_7_29 | |
| Collecting | Collecting | M64_T05_E254_actor_7_30 | Qualified_M64_T05_E254_actor_7_30 | |
| Collecting | Collecting | M64_T05_E256_actor_7_31 | Qualified_M64_T05_E256_actor_7_31 | |
| Collecting | Collecting | M64_T05_E260_actor_8_32 | Qualified_M64_T05_E260_actor_8_32 | |
| Collecting | Collecting | M64_T05_E080_actor_8_33 | Qualified_M64_T05_E080_actor_8_33 | |
| Collecting | Collecting | M64_T05_E254_actor_8_34 | Qualified_M64_T05_E254_actor_8_34 | |
| Collecting | Collecting | M64_T05_E256_actor_8_35 | Qualified_M64_T05_E256_actor_8_35 | |
| Collecting | Collecting | M64_T06_E260_actor_5_36 | Qualified_M64_T06_E260_actor_5_36 | |
| Collecting | Collecting | M64_T06_E080_actor_5_37 | Qualified_M64_T06_E080_actor_5_37 | |
| Collecting | Collecting | M64_T06_E254_actor_5_38 | Qualified_M64_T06_E254_actor_5_38 | |
| Collecting | Collecting | M64_T06_E256_actor_5_39 | Qualified_M64_T06_E256_actor_5_39 | |
| Collecting | Collecting | M64_T06_E260_actor_6_40 | Qualified_M64_T06_E260_actor_6_40 | |
| Collecting | Collecting | M64_T06_E080_actor_6_41 | Qualified_M64_T06_E080_actor_6_41 | |
| Collecting | Collecting | M64_T06_E254_actor_6_42 | Qualified_M64_T06_E254_actor_6_42 | |
| Collecting | Collecting | M64_T06_E256_actor_6_43 | Qualified_M64_T06_E256_actor_6_43 | |
| Collecting | Collecting | M64_T06_E260_actor_7_44 | Qualified_M64_T06_E260_actor_7_44 | |
| Collecting | Collecting | M64_T06_E080_actor_7_45 | Qualified_M64_T06_E080_actor_7_45 | |
| Collecting | Collecting | M64_T06_E254_actor_7_46 | Qualified_M64_T06_E254_actor_7_46 | |
| Collecting | Collecting | M64_T06_E256_actor_7_47 | Qualified_M64_T06_E256_actor_7_47 | |
| Collecting | Collecting | M64_T06_E260_actor_8_48 | Qualified_M64_T06_E260_actor_8_48 | |
| Collecting | Collecting | M64_T06_E080_actor_8_49 | Qualified_M64_T06_E080_actor_8_49 | |
| Collecting | Collecting | M64_T06_E254_actor_8_50 | Qualified_M64_T06_E254_actor_8_50 | |
| Collecting | Collecting | M64_T06_E256_actor_8_51 | Qualified_M64_T06_E256_actor_8_51 | |
| Collecting | Complete | M64_T07_E482_actor_9_52 | Qualified_M64_T07_E482_actor_9_52 | |
| Collecting | Complete | M64_T07_E083_actor_9_53 | Qualified_M64_T07_E083_actor_9_53 | |
| Collecting | Complete | M64_T07_E482_actor_10_54 | Qualified_M64_T07_E482_actor_10_54 | |
| Collecting | Complete | M64_T07_E083_actor_10_55 | Qualified_M64_T07_E083_actor_10_55 | |
| Collecting | Partial | M64_T08_E482_actor_9_56 | Qualified_M64_T08_E482_actor_9_56 | |
| Collecting | Partial | M64_T08_E083_actor_9_57 | Qualified_M64_T08_E083_actor_9_57 | |
| Collecting | Partial | M64_T08_E482_actor_10_58 | Qualified_M64_T08_E482_actor_10_58 | |
| Collecting | Partial | M64_T08_E083_actor_10_59 | Qualified_M64_T08_E083_actor_10_59 | |
| Collecting | Failed | M64_T09_E247_actor_3_60 | Qualified_M64_T09_E247_actor_3_60 | |
| Collecting | Complete | M64_T10_E247_actor_3_61 | Qualified_M64_T10_E247_actor_3_61 | |
| Collecting | Partial | M64_T10_E247_actor_3_62 | Qualified_M64_T10_E247_actor_3_62 | |
| Collecting | Complete | M64_T10_E482_actor_3_63 | Qualified_M64_T10_E482_actor_3_63 | |
| Collecting | Partial | M64_T10_E482_actor_3_64 | Qualified_M64_T10_E482_actor_3_64 | |
| Scheduled | Scheduled | M64_T11_E248_actor_11_65 | Qualified_M64_T11_E248_actor_11_65 | |
| Collecting | Collecting | M64_T11_E248_actor_11_66 | Qualified_M64_T11_E248_actor_11_66 | |
| Complete | Publishing | M64_T12_E483_actor_12_67 | Qualified_M64_T12_E483_actor_12_67 | |
| Partial | Publishing | M64_T13_E483_actor_12_68 | Qualified_M64_T13_E483_actor_12_68 | |
| Publishing | Published | M64_T14_E261_actor_12_69 | Qualified_M64_T14_E261_actor_12_69 | |
| Publishing | Failed | M64_T15_E484_actor_12_70 | Qualified_M64_T15_E484_actor_12_70 | |
| Publishing | Publishing | M64_T16_E484_actor_12_71 | Qualified_M64_T16_E484_actor_12_71 | |
| Published | Expired | M64_T17_E262_actor_13_72 | Qualified_M64_T17_E262_actor_13_72 | |
| Scheduled | Expired | M64_T18_E262_actor_13_73 | Qualified_M64_T18_E262_actor_13_73 | |
| Complete | Expired | M64_T18_E262_actor_13_74 | Qualified_M64_T18_E262_actor_13_74 | |
| Partial | Expired | M64_T18_E262_actor_13_75 | Qualified_M64_T18_E262_actor_13_75 | |
| Collecting | Collecting | M64_T19_E262_actor_13_76 | Qualified_M64_T19_E262_actor_13_76 | |
| Publishing | Publishing | M64_T19_E262_actor_13_77 | Qualified_M64_T19_E262_actor_13_77 | |
| Scheduled | Scheduled | M64_T20_E081_actor_14_78 | Qualified_M64_T20_E081_actor_14_78 | |
| Collecting | Collecting | M64_T20_E081_actor_14_79 | Qualified_M64_T20_E081_actor_14_79 | |
| Complete | Complete | M64_T20_E081_actor_14_80 | Qualified_M64_T20_E081_actor_14_80 | |
| Partial | Partial | M64_T20_E081_actor_14_81 | Qualified_M64_T20_E081_actor_14_81 | |
| Publishing | Publishing | M64_T20_E081_actor_14_82 | Qualified_M64_T20_E081_actor_14_82 | |
| Published | Published | M64_T20_E081_actor_14_83 | Qualified_M64_T20_E081_actor_14_83 | |
| Scheduled | Scheduled | M64_T20_E082_actor_14_84 | Qualified_M64_T20_E082_actor_14_84 | |
| Collecting | Collecting | M64_T20_E082_actor_14_85 | Qualified_M64_T20_E082_actor_14_85 | |
| Complete | Complete | M64_T20_E082_actor_14_86 | Qualified_M64_T20_E082_actor_14_86 | |
| Partial | Partial | M64_T20_E082_actor_14_87 | Qualified_M64_T20_E082_actor_14_87 | |
| Publishing | Publishing | M64_T20_E082_actor_14_88 | Qualified_M64_T20_E082_actor_14_88 | |
| Published | Published | M64_T20_E082_actor_14_89 | Qualified_M64_T20_E082_actor_14_89 | |
| Scheduled | Scheduled | M64_T20_E253_actor_14_90 | Qualified_M64_T20_E253_actor_14_90 | |
| Collecting | Collecting | M64_T20_E253_actor_14_91 | Qualified_M64_T20_E253_actor_14_91 | |
| Complete | Complete | M64_T20_E253_actor_14_92 | Qualified_M64_T20_E253_actor_14_92 | |
| Partial | Partial | M64_T20_E253_actor_14_93 | Qualified_M64_T20_E253_actor_14_93 | |
| Publishing | Publishing | M64_T20_E253_actor_14_94 | Qualified_M64_T20_E253_actor_14_94 | |
| Published | Published | M64_T20_E253_actor_14_95 | Qualified_M64_T20_E253_actor_14_95 | |
| Scheduled | Scheduled | M64_T20_E255_actor_14_96 | Qualified_M64_T20_E255_actor_14_96 | |
| Collecting | Collecting | M64_T20_E255_actor_14_97 | Qualified_M64_T20_E255_actor_14_97 | |
| Complete | Complete | M64_T20_E255_actor_14_98 | Qualified_M64_T20_E255_actor_14_98 | |
| Partial | Partial | M64_T20_E255_actor_14_99 | Qualified_M64_T20_E255_actor_14_99 | |
| Publishing | Publishing | M64_T20_E255_actor_14_100 | Qualified_M64_T20_E255_actor_14_100 | |
| Published | Published | M64_T20_E255_actor_14_101 | Qualified_M64_T20_E255_actor_14_101 | |
| Scheduled | Scheduled | M64_T20_E244_actor_14_102 | Qualified_M64_T20_E244_actor_14_102 | |
| Collecting | Collecting | M64_T20_E244_actor_14_103 | Qualified_M64_T20_E244_actor_14_103 | |
| Complete | Complete | M64_T20_E244_actor_14_104 | Qualified_M64_T20_E244_actor_14_104 | |
| Partial | Partial | M64_T20_E244_actor_14_105 | Qualified_M64_T20_E244_actor_14_105 | |
| Publishing | Publishing | M64_T20_E244_actor_14_106 | Qualified_M64_T20_E244_actor_14_106 | |
| Published | Published | M64_T20_E244_actor_14_107 | Qualified_M64_T20_E244_actor_14_107 | |
| Scheduled | Scheduled | M64_T20_E245_actor_14_108 | Qualified_M64_T20_E245_actor_14_108 | |
| Collecting | Collecting | M64_T20_E245_actor_14_109 | Qualified_M64_T20_E245_actor_14_109 | |
| Complete | Complete | M64_T20_E245_actor_14_110 | Qualified_M64_T20_E245_actor_14_110 | |
| Partial | Partial | M64_T20_E245_actor_14_111 | Qualified_M64_T20_E245_actor_14_111 | |
| Publishing | Publishing | M64_T20_E245_actor_14_112 | Qualified_M64_T20_E245_actor_14_112 | |
| Published | Published | M64_T20_E245_actor_14_113 | Qualified_M64_T20_E245_actor_14_113 | |
| Collecting | Collecting | M64_T21_E246_actor_3_114 | Qualified_M64_T21_E246_actor_3_114 | |
| Scheduled | Scheduled | M64_T22_E246_actor_3_115 | Qualified_M64_T22_E246_actor_3_115 | |
| Collecting | Collecting | M64_T22_E246_actor_3_116 | Qualified_M64_T22_E246_actor_3_116 | |
| Complete | Complete | M64_T22_E246_actor_3_117 | Qualified_M64_T22_E246_actor_3_117 | |
| Partial | Partial | M64_T22_E246_actor_3_118 | Qualified_M64_T22_E246_actor_3_118 | |
| Failed | Failed | M64_T22_E246_actor_3_119 | Qualified_M64_T22_E246_actor_3_119 | |
| Publishing | Publishing | M64_T22_E246_actor_3_120 | Qualified_M64_T22_E246_actor_3_120 | |
| Published | Published | M64_T22_E246_actor_3_121 | Qualified_M64_T22_E246_actor_3_121 | |
| Expired | Expired | M64_T22_E246_actor_3_122 | Qualified_M64_T22_E246_actor_3_122 | |
| Scheduled | Scheduled | M64_T22_E245_actor_3_123 | Qualified_M64_T22_E245_actor_3_123 | |
| Collecting | Collecting | M64_T22_E245_actor_3_124 | Qualified_M64_T22_E245_actor_3_124 | |
| Complete | Complete | M64_T22_E245_actor_3_125 | Qualified_M64_T22_E245_actor_3_125 | |
| Partial | Partial | M64_T22_E245_actor_3_126 | Qualified_M64_T22_E245_actor_3_126 | |
| Failed | Failed | M64_T22_E245_actor_3_127 | Qualified_M64_T22_E245_actor_3_127 | |
| Publishing | Publishing | M64_T22_E245_actor_3_128 | Qualified_M64_T22_E245_actor_3_128 | |
| Published | Published | M64_T22_E245_actor_3_129 | Qualified_M64_T22_E245_actor_3_129 | |
| Expired | Expired | M64_T22_E245_actor_3_130 | Qualified_M64_T22_E245_actor_3_130 | |
| Failed | Failed | M64_T23_M64_internal_actor_15_131 | Qualified_M64_T23_M64_internal_actor_15_131 | |
| Expired | Expired | M64_T23_M64_internal_actor_15_132 | Qualified_M64_T23_M64_internal_actor_15_132 | |
| Scheduled | Scheduled | M64_T24_M64_internal_actor_15_133 | Qualified_M64_T24_M64_internal_actor_15_133 | |
| Collecting | Collecting | M64_T24_M64_internal_actor_15_134 | Qualified_M64_T24_M64_internal_actor_15_134 | |
| Complete | Complete | M64_T24_M64_internal_actor_15_135 | Qualified_M64_T24_M64_internal_actor_15_135 | |
| Partial | Partial | M64_T24_M64_internal_actor_15_136 | Qualified_M64_T24_M64_internal_actor_15_136 | |
| Failed | Failed | M64_T24_M64_internal_actor_15_137 | Qualified_M64_T24_M64_internal_actor_15_137 | |
| Publishing | Publishing | M64_T24_M64_internal_actor_15_138 | Qualified_M64_T24_M64_internal_actor_15_138 | |
| Published | Published | M64_T24_M64_internal_actor_15_139 | Qualified_M64_T24_M64_internal_actor_15_139 | |
| Expired | Expired | M64_T24_M64_internal_actor_15_140 | Qualified_M64_T24_M64_internal_actor_15_140 | |
| Scheduled | Failed | M64_T25_E247_actor_3_141 | Qualified_M64_T25_E247_actor_3_141 | |
| Collecting | Failed | M64_T25_E247_actor_3_142 | Qualified_M64_T25_E247_actor_3_142 | |
| Complete | Failed | M64_T25_E247_actor_3_143 | Qualified_M64_T25_E247_actor_3_143 | |
| Partial | Failed | M64_T25_E247_actor_3_144 | Qualified_M64_T25_E247_actor_3_144 | |
| Publishing | Publishing | M64_T26_E247_actor_16_145 | Qualified_M64_T26_E247_actor_16_145 | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision remains pending approval; actual ix-build E### references resolve to authored build contracts; only undeclared provisional dev-team/E### neighbor references remain unqualified pending catalogue publication. Shape validation is not runtime authority or guarded liveness.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and approved shared-reference resolution named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. The exact parsed variant/port/caller/scope/ceiling join is authored in EVIDENCE-OPERATIONS; undeclared joins refuse admission.

## Did I fully develop this?

Authored 26 source decision rows, 8 states and 146 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Immutable publication attempt and current ordering

The attempt is allocated before write and pins the immutable sealed sample set and original collection/expiry clock. Readback of another attempt for the same period is not success. Target current slot is ordered by (period end, sealed evidence cut, attempt identity deterministic tie-break), under a revision-checked CAS; a late older attempt writes history only and has current=false. Publication time never resets collection time or freshness. A readback arriving after expiry may prove historical publication but immediately reports stale/arms the already-due E262; it cannot supply current evidence. A newer current owner is never rolled back by recovery. Target schema/readback must carry this binding; unsupported target is refused at publication admission.

## Journal receipt ownership

E240 is consumed by the exact pending append continuation (not recursively appended or independently replayed as a new process move); it confirms the original fact/sequence and original proposed row before its expected-revision commit.

Rows request append as a local effect using the original domain fact identity. The subject stays at its prior committed revision while append outcome is unresolved; exact M55 receipt permits an idempotent expected-revision commit. Only M55 stage A issues E240, binding original fact and sequence. This machine neither raises E240 nor recursively appends it. Unknown/conflicting receipt requires reconciliation, never a completed transition.

## Actor names and authority resolution

- actor_1: Service; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_2: program owner; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_3: Scheduled worker; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_4: Capacity controller; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_5: Exporter; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_6: host metrics producer; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_7: probe worker; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_8: cache publisher; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_9: Measurement producer; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_10: capacity controller; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_11: Scheduler; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_12: Publisher; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_13: Measurement clock; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_14: their producers; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_15: any; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
- actor_16: Scheduled worker recovery; scope and source authority come from the original decision row and captured EVIDENCE-AUTHORITY record.
