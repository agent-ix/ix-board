---
id: M68
title: "Scheduled program obligation"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/M68-m70-method-scope
  - type: consumes
    target: ix://agent-ix/ix-runtime/E066
  - type: consumes
    target: ix://agent-ix/ix-relay/E116
  - type: consumes
    target: ix://agent-ix/dev-team/E243
  - type: consumes
    target: ix://agent-ix/dev-team/E244
  - type: consumes
    target: ix://agent-ix/dev-team/E246
  - type: consumes
    target: ix://agent-ix/dev-team/E247
  - type: consumes
    target: ix://agent-ix/dev-team/E248
  - type: consumes
    target: ix://agent-ix/dev-team/E271
  - type: consumes
    target: ix://agent-ix/dev-team/E272
  - type: consumes
    target: ix://agent-ix/dev-team/E273
  - type: consumes
    target: ix://agent-ix/ix-board/E274
  - type: consumes
    target: ix://agent-ix/ix-board/E275
  - type: consumes
    target: ix://agent-ix/ix-board/E276
  - type: consumes
    target: ix://agent-ix/ix-board/E492
  - type: consumes
    target: ix://agent-ix/ix-runtime/E493
  - type: consumes
    target: ix://agent-ix/ix-board/E494
  - type: consumes
    target: ix://agent-ix/ix-board/E495
  - type: consumes
    target: ix://agent-ix/ix-board/M68-internal
  - type: consumes
    target: ix://agent-ix/ix-board/M68-one-shot-input
  - type: consumes
    target: ix://agent-ix/ix-board/M68-one-shot-cancel-settled
  - type: raises
    target: ix://agent-ix/ix-board/M68-one-shot-cancel-settled
  - type: raises
    target: ix://agent-ix/ix-board/E274
  - type: raises
    target: ix://agent-ix/ix-board/E494
  - type: raises
    target: ix://agent-ix/ix-board/E495
operating_contract: {
  "owner": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
  "subject": "ix://agent-ix/ix-board/M68-subject",
  "common_contract": "ix://agent-ix/dev-team/FR-020",
  "common_revision": "aba3ce767b18eb268c1bbbb18876d9297d0da7a9",
  "initial_state": "Scheduled",
  "terminal_states": [
    "Closed",
    "Waived"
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
    }
  ],
  "transitions": [
    {
      "id": "M68_T01_E243_actor_1_0",
      "operation": "M68_T01_E243_actor_1_0",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T01_E243_actor_2_1",
      "operation": "M68_T01_E243_actor_2_1",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T02_E243_actor_1_2",
      "operation": "M68_T02_E243_actor_1_2",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_1",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T02_E243_actor_2_3",
      "operation": "M68_T02_E243_actor_2_3",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T03_E244_actor_3_4",
      "operation": "M68_T03_E244_actor_3_4",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E244",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T04_E274_actor_4_5",
      "operation": "M68_T04_E274_actor_4_5",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E274",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E274"
      ]
    },
    {
      "id": "M68_T05_E274_actor_4_6",
      "operation": "M68_T05_E274_actor_4_6",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E274",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T06_E246_actor_5_7",
      "operation": "M68_T06_E246_actor_5_7",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E246",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T06_E271_actor_5_8",
      "operation": "M68_T06_E271_actor_5_8",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E271",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T07_E493_actor_6_9",
      "operation": "M68_T07_E493_actor_6_9",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E493",
      "actor": "actor_6",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T08_E493_actor_7_10",
      "operation": "M68_T08_E493_actor_7_10",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E493",
      "actor": "actor_7",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T09_E493_actor_5_11",
      "operation": "M68_T09_E493_actor_5_11",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E493",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T10_E247_actor_5_12",
      "operation": "M68_T10_E247_actor_5_12",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T10_E272_actor_5_13",
      "operation": "M68_T10_E272_actor_5_13",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T11_E247_actor_5_14",
      "operation": "M68_T11_E247_actor_5_14",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T11_E272_actor_5_15",
      "operation": "M68_T11_E272_actor_5_15",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T12_E247_actor_5_16",
      "operation": "M68_T12_E247_actor_5_16",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T12_E247_actor_5_17",
      "operation": "M68_T12_E247_actor_5_17",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T12_E272_actor_5_18",
      "operation": "M68_T12_E272_actor_5_18",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T12_E272_actor_5_19",
      "operation": "M68_T12_E272_actor_5_19",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T13_E247_actor_5_20",
      "operation": "M68_T13_E247_actor_5_20",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T13_E247_actor_5_21",
      "operation": "M68_T13_E247_actor_5_21",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T13_E272_actor_5_22",
      "operation": "M68_T13_E272_actor_5_22",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T13_E272_actor_5_23",
      "operation": "M68_T13_E272_actor_5_23",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T14_E247_actor_5_24",
      "operation": "M68_T14_E247_actor_5_24",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T15_E275_actor_8_25",
      "operation": "M68_T15_E275_actor_8_25",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E275",
      "actor": "actor_8",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T16_E492_actor_9_26",
      "operation": "M68_T16_E492_actor_9_26",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E492",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T17_E275_actor_9_27",
      "operation": "M68_T17_E275_actor_9_27",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E275",
      "actor": "actor_9",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T18_E494_actor_4_28",
      "operation": "M68_T18_E494_actor_4_28",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E494",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E494"
      ]
    },
    {
      "id": "M68_T19_E248_actor_3_29",
      "operation": "M68_T19_E248_actor_3_29",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T19_E248_actor_3_30",
      "operation": "M68_T19_E248_actor_3_30",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T19_E248_actor_3_31",
      "operation": "M68_T19_E248_actor_3_31",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T19_E248_actor_3_32",
      "operation": "M68_T19_E248_actor_3_32",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T20_E247_actor_5_33",
      "operation": "M68_T20_E247_actor_5_33",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T20_E272_actor_5_34",
      "operation": "M68_T20_E272_actor_5_34",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E272",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T21_E274_actor_4_35",
      "operation": "M68_T21_E274_actor_4_35",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E274",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E274"
      ]
    },
    {
      "id": "M68_T22_E495_actor_4_36",
      "operation": "M68_T22_E495_actor_4_36",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E495",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/E495",
        "ix://agent-ix/ix-board/E494"
      ]
    },
    {
      "id": "M68_T23_E276_actor_10_37",
      "operation": "M68_T23_E276_actor_10_37",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T23_E276_actor_10_38",
      "operation": "M68_T23_E276_actor_10_38",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T23_E276_actor_10_39",
      "operation": "M68_T23_E276_actor_10_39",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T23_E276_actor_10_40",
      "operation": "M68_T23_E276_actor_10_40",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T23_E276_actor_10_41",
      "operation": "M68_T23_E276_actor_10_41",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T23_E276_actor_10_42",
      "operation": "M68_T23_E276_actor_10_42",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T24_E276_actor_10_43",
      "operation": "M68_T24_E276_actor_10_43",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T24_E276_actor_10_44",
      "operation": "M68_T24_E276_actor_10_44",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/E276",
      "actor": "actor_10",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T25_E248_actor_3_45",
      "operation": "M68_T25_E248_actor_3_45",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T25_E248_actor_3_46",
      "operation": "M68_T25_E248_actor_3_46",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E248",
      "actor": "actor_3",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_47",
      "operation": "M68_T26_E273_actor_11_47",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_48",
      "operation": "M68_T26_E273_actor_11_48",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_49",
      "operation": "M68_T26_E273_actor_11_49",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_50",
      "operation": "M68_T26_E273_actor_11_50",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_51",
      "operation": "M68_T26_E273_actor_11_51",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_52",
      "operation": "M68_T26_E273_actor_11_52",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_53",
      "operation": "M68_T26_E273_actor_11_53",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_54",
      "operation": "M68_T26_E273_actor_11_54",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_55",
      "operation": "M68_T26_E273_actor_11_55",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T26_E273_actor_11_56",
      "operation": "M68_T26_E273_actor_11_56",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E273",
      "actor": "actor_11",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_57",
      "operation": "M68_T27_M68_internal_actor_12_57",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_58",
      "operation": "M68_T27_M68_internal_actor_12_58",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_59",
      "operation": "M68_T27_M68_internal_actor_12_59",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_60",
      "operation": "M68_T27_M68_internal_actor_12_60",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_61",
      "operation": "M68_T27_M68_internal_actor_12_61",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_62",
      "operation": "M68_T27_M68_internal_actor_12_62",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_63",
      "operation": "M68_T27_M68_internal_actor_12_63",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_64",
      "operation": "M68_T27_M68_internal_actor_12_64",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_65",
      "operation": "M68_T27_M68_internal_actor_12_65",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T27_M68_internal_actor_12_66",
      "operation": "M68_T27_M68_internal_actor_12_66",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T28_M68_internal_actor_12_67",
      "operation": "M68_T28_M68_internal_actor_12_67",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T28_M68_internal_actor_12_68",
      "operation": "M68_T28_M68_internal_actor_12_68",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_12",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E066_actor_4_69",
      "operation": "M68_T29_E066_actor_4_69",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E066",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E066_actor_4_70",
      "operation": "M68_T29_E066_actor_4_70",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E066",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E066_actor_4_71",
      "operation": "M68_T29_E066_actor_4_71",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-runtime/E066",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E116_actor_4_72",
      "operation": "M68_T29_E116_actor_4_72",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-relay/E116",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E116_actor_4_73",
      "operation": "M68_T29_E116_actor_4_73",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-relay/E116",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_E116_actor_4_74",
      "operation": "M68_T29_E116_actor_4_74",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-relay/E116",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T30_E243_actor_2_75",
      "operation": "M68_T30_E243_actor_2_75",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_2",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_76",
      "operation": "M68_T31_E243_actor_4_76",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_77",
      "operation": "M68_T31_E243_actor_4_77",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_78",
      "operation": "M68_T31_E243_actor_4_78",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_79",
      "operation": "M68_T31_E243_actor_4_79",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_80",
      "operation": "M68_T31_E243_actor_4_80",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_81",
      "operation": "M68_T31_E243_actor_4_81",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_82",
      "operation": "M68_T31_E243_actor_4_82",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_83",
      "operation": "M68_T31_E243_actor_4_83",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_84",
      "operation": "M68_T31_E243_actor_4_84",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T31_E243_actor_4_85",
      "operation": "M68_T31_E243_actor_4_85",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T32_E243_actor_4_86",
      "operation": "M68_T32_E243_actor_4_86",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E243",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T33_E247_actor_5_87",
      "operation": "M68_T33_E247_actor_5_87",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T33_E247_actor_5_88",
      "operation": "M68_T33_E247_actor_5_88",
      "guard_mode": "clause",
      "event": "ix://agent-ix/dev-team/E247",
      "actor": "actor_5",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_M68_internal_actor_4_89",
      "operation": "M68_T29_M68_internal_actor_4_89",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_M68_internal_actor_4_90",
      "operation": "M68_T29_M68_internal_actor_4_90",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T29_M68_internal_actor_4_91",
      "operation": "M68_T29_M68_internal_actor_4_91",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-internal",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T34_one_shot_Scheduled",
      "operation": "M68_T34_one_shot_Scheduled",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Scheduled",
      "operation": "M68_T35_one_shot_Scheduled",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Due",
      "operation": "M68_T35_one_shot_Due",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Assigned",
      "operation": "M68_T35_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_InProgress",
      "operation": "M68_T35_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Waiting",
      "operation": "M68_T35_one_shot_Waiting",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Submitted",
      "operation": "M68_T35_one_shot_Submitted",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Accepted",
      "operation": "M68_T35_one_shot_Accepted",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Closed",
      "operation": "M68_T35_one_shot_Closed",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Overdue",
      "operation": "M68_T35_one_shot_Overdue",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T35_one_shot_Waived",
      "operation": "M68_T35_one_shot_Waived",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Scheduled",
      "operation": "M68_T36_one_shot_Scheduled",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Due",
      "operation": "M68_T36_one_shot_Due",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Assigned",
      "operation": "M68_T36_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_InProgress",
      "operation": "M68_T36_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Waiting",
      "operation": "M68_T36_one_shot_Waiting",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Submitted",
      "operation": "M68_T36_one_shot_Submitted",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Accepted",
      "operation": "M68_T36_one_shot_Accepted",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Closed",
      "operation": "M68_T36_one_shot_Closed",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Overdue",
      "operation": "M68_T36_one_shot_Overdue",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T36_one_shot_Waived",
      "operation": "M68_T36_one_shot_Waived",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [],
      "emitted_events": []
    },
    {
      "id": "M68_T37_one_shot_Assigned",
      "operation": "M68_T37_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T37_one_shot_InProgress",
      "operation": "M68_T37_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T37_one_shot_Overdue",
      "operation": "M68_T37_one_shot_Overdue",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T38_one_shot_Due",
      "operation": "M68_T38_one_shot_Due",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    },
    {
      "id": "M68_T38_one_shot_Assigned",
      "operation": "M68_T38_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    },
    {
      "id": "M68_T38_one_shot_InProgress",
      "operation": "M68_T38_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    },
    {
      "id": "M68_T38_one_shot_Waiting",
      "operation": "M68_T38_one_shot_Waiting",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    },
    {
      "id": "M68_T38_one_shot_Overdue",
      "operation": "M68_T38_one_shot_Overdue",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": [
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    },
    {
      "id": "M68_T39_one_shot_Due",
      "operation": "M68_T39_one_shot_Due",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T39_one_shot_Assigned",
      "operation": "M68_T39_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T39_one_shot_InProgress",
      "operation": "M68_T39_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T39_one_shot_Waiting",
      "operation": "M68_T39_one_shot_Waiting",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T40_one_shot_Assigned",
      "operation": "M68_T40_one_shot_Assigned",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    },
    {
      "id": "M68_T41_one_shot_InProgress",
      "operation": "M68_T41_one_shot_InProgress",
      "guard_mode": "clause",
      "event": "ix://agent-ix/ix-board/M68-one-shot-input",
      "actor": "actor_4",
      "permitted_effects": [
        "ix://agent-ix/ix-board/M68-effects"
      ],
      "emitted_events": []
    }
  ],
  "guards": [
    {
      "clause": "Qualified_M68_T01_E243_actor_1_0",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T01_E243_actor_2_1",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T02_E243_actor_1_2",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T02_E243_actor_2_3",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T03_E244_actor_3_4",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T04_E274_actor_4_5",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T05_E274_actor_4_6",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T06_E246_actor_5_7",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T06_E271_actor_5_8",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T07_E493_actor_6_9",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T08_E493_actor_7_10",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T09_E493_actor_5_11",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T10_E247_actor_5_12",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T10_E272_actor_5_13",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T11_E247_actor_5_14",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T11_E272_actor_5_15",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T12_E247_actor_5_16",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T12_E247_actor_5_17",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T12_E272_actor_5_18",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T12_E272_actor_5_19",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T13_E247_actor_5_20",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T13_E247_actor_5_21",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T13_E272_actor_5_22",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T13_E272_actor_5_23",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T14_E247_actor_5_24",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T15_E275_actor_8_25",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T16_E492_actor_9_26",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T17_E275_actor_9_27",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T18_E494_actor_4_28",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T19_E248_actor_3_29",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T19_E248_actor_3_30",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T19_E248_actor_3_31",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T19_E248_actor_3_32",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T20_E247_actor_5_33",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T20_E272_actor_5_34",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T21_E274_actor_4_35",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T22_E495_actor_4_36",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_37",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_38",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_39",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_40",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_41",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T23_E276_actor_10_42",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T24_E276_actor_10_43",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T24_E276_actor_10_44",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T25_E248_actor_3_45",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T25_E248_actor_3_46",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_47",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_48",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_49",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_50",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_51",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_52",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_53",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_54",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_55",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T26_E273_actor_11_56",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_57",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_58",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_59",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_60",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_61",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_62",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_63",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_64",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_65",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T27_M68_internal_actor_12_66",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T28_M68_internal_actor_12_67",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T28_M68_internal_actor_12_68",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E066_actor_4_69",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E066_actor_4_70",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E066_actor_4_71",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E116_actor_4_72",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E116_actor_4_73",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_E116_actor_4_74",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T30_E243_actor_2_75",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_76",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_77",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_78",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_79",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_80",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_81",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_82",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_83",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_84",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T31_E243_actor_4_85",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T32_E243_actor_4_86",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T33_E247_actor_5_87",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T33_E247_actor_5_88",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_M68_internal_actor_4_89",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_M68_internal_actor_4_90",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T29_M68_internal_actor_4_91",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T34_one_shot_Scheduled",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Scheduled",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Due",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Waiting",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Submitted",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Accepted",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Closed",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Overdue",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T35_one_shot_Waived",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Scheduled",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Due",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Waiting",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Submitted",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Accepted",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Closed",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Overdue",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T36_one_shot_Waived",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T37_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T37_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T37_one_shot_Overdue",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T38_one_shot_Due",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T38_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T38_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T38_one_shot_Waiting",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T38_one_shot_Overdue",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T39_one_shot_Due",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T39_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T39_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T39_one_shot_Waiting",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T40_one_shot_Assigned",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    },
    {
      "clause": "Qualified_M68_T41_one_shot_InProgress",
      "evidence": [
        {
          "fact": "ix://agent-ix/ix-board/M68-one-shot-duty",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/EVIDENCE-OPERATIONS"
        },
        {
          "fact": "ix://agent-ix/ix-board/M68-subject",
          "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
          "freshness_rule": "ix://agent-ix/ix-board/M68-m70-method-scope"
        }
      ],
      "on_unknown": "refuse"
    }
  ],
  "clocks": [
    {
      "id": "due",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/dev-team/E243",
      "expires_as": "ix://agent-ix/dev-team/E244",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E494",
        "ix://agent-ix/ix-board/E276"
      ]
    },
    {
      "id": "deadline",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/dev-team/E244",
      "expires_as": "ix://agent-ix/dev-team/E248",
      "duration_rule": "ix://agent-ix/ix-board/EVIDENCE-CLOCKS",
      "cancel_on": [
        "ix://agent-ix/ix-board/E494",
        "ix://agent-ix/ix-board/E276"
      ]
    },
    {
      "id": "one_shot_deadline",
      "authority": "ix://agent-ix/ix-board/EVIDENCE-AUTHORITY",
      "starts_on": "ix://agent-ix/ix-board/M68-one-shot-input",
      "expires_as": "ix://agent-ix/ix-board/M68-one-shot-input",
      "duration_rule": "ix://agent-ix/ix-board/M68-one-shot-duty",
      "cancel_on": [
        "ix://agent-ix/ix-board/E494",
        "ix://agent-ix/ix-board/E276",
        "ix://agent-ix/ix-board/M68-one-shot-cancel-settled"
      ]
    }
  ]
}
---
# M68. Scheduled program obligation

New SPEC for SWM-1623. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), approved common-contract main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Runtime must verify this exact approved revision and each local approved model/deployment binding before enabling dependent transitions; absent or mismatched binding leaves the guard unknown. KB material is high-level background.

## Header

- Owner: Board schedule controller.
- Subject: one instance of one declared recurring duty (a review, report, audit or other recurring responsibility) for one program, role and period. Identity: duty id from the declaration, plus program, plus period or deadline.
- Spec home: `ix-board/spec/machines/scheduled-obligation/`. The list of duties and their times is a declared table the controller reads; it is the Board duty table below.
- Initial state: Scheduled.
- Terminal states: Closed, Waived.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Scheduled: E243 schedule.declared
    Scheduled --> Due: E244 schedule.due
    Due --> Assigned: E274 obligation.assigned
    Assigned --> InProgress: E246 or E271 started
    InProgress --> Waiting: E493 wait entered
    Waiting --> InProgress: E493 wait left
    InProgress --> Submitted: E247 or E272 submitted
    Submitted --> Accepted: E275 obligation.accepted
    Submitted --> InProgress: E492 returned
    Accepted --> Closed: E494 obligation.closed
    Due --> Overdue: E248
    Assigned --> Overdue: E248
    InProgress --> Overdue: E248
    Waiting --> Overdue: E248
    Overdue --> Submitted: E247 or E272, late
    Overdue --> Closed: E495 lapsed
    Overdue --> Waived: E276
    Scheduled --> Waived: E276
    Due --> Waived: E276
    Assigned --> Waived: E276
    InProgress --> Waived: E276
    Waiting --> Waived: E276
    Closed --> [*]
    Waived --> [*]
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted events |
|---|---|---|---|---|---|---|---|
| M68-T01 | (none) | E243 `schedule.declared` | Service owner or program owner | G68-1 | Scheduled | Create the next instance of the duty | none |
| M68-T02 | (none) | E243 | same | G68-1 false | (none) | Refuse the declaration (unqualified role/task-kind/case binding, both an interval and clock times, no artifact named) | none |
| M68-T03 | Scheduled | E244 `schedule.due` | Scheduler | G68-2 | Due | Mark the instance due with its deadline | none |
| M68-T04 | Due | E274 `obligation.assigned` | Board schedule controller | G68-3 | Assigned | Bind the instance to the qualified current role/task-kind/case principal under its exact governing declaration and applicable assignment; show it in that declared role's obligations (M11, M07) | E274 |
| M68-T05 | Due | E274 | Board schedule controller | G68-3 false or unknown (no qualified live principal under the declared owner profile) | Due | No move; record that the role is unstaffed. The clock continues | none |
| M68-T06 | Assigned | E246 `schedule.started`, or E271 `assessment.opened` for an assessment duty | Duty owner | G68-4 | InProgress | Record the start | none |
| M68-T07 | InProgress | E493 `obligation.wait_changed`, entered | Duty owner through Runtime | G68-5 | Waiting | Record the wait id | none |
| M68-T08 | Waiting | E493, left | Runtime | G68-5 | InProgress | Clear the wait | none |
| M68-T09 | InProgress | E493, entered | Duty owner | G68-5 false (no registered wait behind it) | InProgress | Refuse | none |
| M68-T10 | InProgress | E247 `schedule.finished` success, or E272 `assessment.submitted` | Duty owner | G68-6, G68-7 | Submitted | Store the artifact reference and the time done | none |
| M68-T11 | Assigned | E247 success or E272 | Duty owner | G68-6, G68-7 | Submitted | Same (the start was not recorded separately; the submission stands for both) | none |
| M68-T12 | InProgress, Assigned | E247 success or E272 | Duty owner | G68-6 false (the duty id is not declared, or the artifact is missing) | same | Refuse | none |
| M68-T13 | InProgress, Assigned | E247 success or E272 | Duty owner | G68-7 false (outside the window of a clock-time duty) | same | Refuse for this deadline; the record may match another instance | none |
| M68-T14 | InProgress | E247, failed | Duty owner | none | Assigned | Record the failed attempt; the duty is still owed | none |
| M68-T15 | Submitted | E275 `obligation.accepted` | Authorized receiver (see section "Who accepts") | G68-8 | Accepted | Record acceptance and its evidence | none |
| M68-T16 | Submitted | E492 `obligation.returned` | Authorized receiver | G68-9 | InProgress | Record the reason; the duty is owed again under the same instance | none |
| M68-T17 | Submitted | E275 | Authorized receiver | G68-8 false or unknown | Submitted | Refuse; name the missing evidence | none |
| M68-T18 | Accepted | E494 `obligation.closed` | Board schedule controller | G68-10 | Closed | Atomically close with exact independent acceptance/custody and source terminal evidence. Recurring mode ensures its successor; one-shot mode stores the stable original-key M68 settlement acknowledgement and creates no successor | E494 |
| M68-T19 | Due, Assigned, InProgress, Waiting | E248 `schedule.overdue` | Scheduler | recurring mode; exact original instance/deadline fence | Overdue | Mark overdue. M14 opens one intervention for the duty owner | none |
| M68-T20 | Overdue | E247 success or E272 | Duty owner | G68-6 | Submitted | Store the artifact, marked late | none |
| M68-T21 | Overdue | E274 | Board schedule controller | G68-3 | Overdue | Bind the role holder; stays Overdue | E274 |
| M68-T22 | Overdue | E495 `obligation.lapsed` | Board schedule controller | G68-11 | Closed | Close lapsed with miss retained; reuse/ensure the already newer due instance by exact recurrence key, never create a duplicate or reset its deadline | E495, E494 |
| M68-T23 | Scheduled, Due, Assigned, InProgress, Waiting, Overdue | E276 `obligation.waived` | Authorized owner | G68-12 | Waived | Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor | none |
| M68-T24 | Submitted, Accepted | E276 | Authorized owner | none | same | Refuse: the work is done; accept or return it | none |
| M68-T25 | Submitted, Accepted | E248 | Scheduler | none | same | No move: nothing more is owed by the duty owner | none |
| M68-T26 | any | E273 `assessment.completed` for an assessment duty | Assessment owner | exact original completed assessment and admitted duty scope; candidate only | same | Retain original candidate evidence; G68-8/T15 requires separate independent M68 receiver acceptance. Incomplete is not settlement | none |
| M68-T27 | any | any event already processed | Authenticated original event producer | duplicate | same | None | none |
| M68-T28 | Closed, Waived | any | Authenticated original event producer | none | same | Refuse; keep as late evidence | none |
| M68-T29 | Assigned, InProgress, Waiting | the exact bound principal ended or was replaced: E066/E116 for Runtime profiles; M68-internal owner lifecycle readback for service profiles | Board schedule controller | G68-13 | Due | Unbind; the duty is assigned again to the successor by T04 | none |
| M68-T30 | Scheduled | E243 changed (interval, time, role) | Program owner | G68-1 | Scheduled | Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms | none |

| M68-T31 | any | E243 stale declaration | Board schedule controller | expected declaration revision differs | same | Refuse; due instances keep their captured terms | none |
| M68-T32 | Scheduled | E243 wake or triage | Board schedule controller | current missed-policy binding absent, unresolved or mismatched | Scheduled | Refuse only the unbound declaration; require current provisional D110 or explicit superseding owner policy; never guess lapse/carry | none |
| M68-T33 | InProgress, Waiting | E247 cancelled | Duty owner | G68-4; exact profile-qualified principal/lifecycle generation and cancelled attempt receipt | Assigned | Preserve outstanding duty and resume coverage; cancellation is not a waiver | none |
| M68-T34 | (none) | M68-one-shot-input admission | Board schedule controller | G68-14; compare original owner/key/terms, current requester grant, actual deadline/profile and the protected source admission fence for M70; no existing admission | Due | Atomically record one admission and Due instance; no E243, recurring clock or successor | none |
| M68-T35 | Scheduled, Due, Assigned, InProgress, Waiting, Submitted, Accepted, Closed, Overdue, Waived | M68-one-shot-input exact read/repeat | Board schedule controller | G68-15; exact scoped original-key read or recorded command repeat, selected before new action eligibility | same | Return original admission/claim/settlement or recorded refusal when found, or qualified pre-creation no-admission/M70 frozen-cut scope readback; both final paths require final_nonadmission, pending/unknown stays unresolved; no new duty effect | none |
| M68-T36 | Scheduled, Due, Assigned, InProgress, Waiting, Submitted, Accepted, Closed, Overdue, Waived | M68-one-shot-input invalid/conflict/unknown | Board schedule controller | G68-16; Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline | same | Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline | none |
| M68-T37 | Assigned, InProgress, Overdue | M68-one-shot-input owner_outcome | Board schedule controller | G68-17; Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement | Submitted | Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement | none |
| M68-T38 | Due, Assigned, InProgress, Waiting, Overdue | M68-one-shot-input cancel | Board schedule controller | G68-18; Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor | Waived | Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor | M68-one-shot-cancel-settled |
| M68-T39 | Due, Assigned, InProgress, Waiting | M68-one-shot-input deadline | Board schedule controller | G68-19; Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm | Overdue | Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm | none |
| M68-T40 | Assigned | M68-one-shot-input start | Board schedule controller | G68-20; Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation | InProgress | Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation | none |
| M68-T41 | InProgress | M68-one-shot-input attempt_ended | Board schedule controller | G68-21; Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission | Assigned | Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission | none |

## Guards

| Guard | True when | Evidence and authority | When unknown |
|---|---|---|---|
| G68-1 valid declaration | The immutable mode is recurring. The duty declaration pins its immutable role definition/revision, task-kind definition/revision, owning case/revision and principal_profile_ref/revision with a compatible duty capability/evidence profile; its owner-authenticated profile selects the principal/lifecycle authority and conditional session, epoch, seat and Runtime-wait requirements, never a caller-selected service mode; it has an id, exactly one of an interval or clock times with a zone and window, a named artifact or receipt, and a missed-instance policy (`carry` or `lapse`). Assigned duties resolve the real M12 Assignment/AssignmentCaseBinding; autonomous duties require positive owning no-assignment proof | The declared duty table | Refuse |
| G68-2 due | The immutable mode is recurring and the interval since the last closed instance has passed, or the window of the next clock time has opened | Schedule clock, last instance | No move |
| G68-3 role held | principal_profile_current and principal_binding_current are true: the exact authenticated live principal holds the declared role/task-kind/case grant for this duty. Runtime-session profiles require their actual Runtime session/generation and owner-required epoch/seat evidence; service-instance profiles require the actual service principal, instance and owner lifecycle generation, with positive no-assignment proof where autonomous. Compare the immutable owning profile before choosing either proof path | Profile-pinned Runtime/Relay or service-owner lifecycle readback and original grant; actual M12 binding where required | No move |
| G68-4 owner is the role holder | principal_profile_current and principal_binding_current are true for the exact bound principal, profile and lifecycle generation at the applicable phase cut; the actor matches that binding. Require Runtime session/epoch/seat evidence only where the actual governing profile demands it; service principals use genuine instance/generation evidence, never a synthetic session | Actual profile-pinned principal/lifecycle owner; Runtime only for its declared profile requirements | Refuse |
| G68-5 registered wait | runtime_wait_binding_current is true: the actual immutable principal profile and real Runtime peer contract support this wait, and Runtime owns a registered M24 wait covering this exact duty/principal/generation with any profile-required real session evidence. A service-mode label or local timer cannot create a Runtime wait | Runtime resume authority | Refuse |
| G68-6 declared and evidenced | Recurring mode resolves its declared program duty; one-shot mode resolves the exact captured duty/purpose/case definition and original admission. The named artifact/receipt exists under its actual owner and exact scope | Declared table; the artifact's own record | Refuse |
| G68-7 inside the window | For a recurring clock-time duty: the original action is no earlier than its captured window; for a recurring interval duty: true. For one-shot, compare any actual owner-declared completion window through its original admission/policy; no recurring window is invented. Original deadline evidence classifies lateness and never supplies acceptance | Action time | Refuse |
| G68-8 acceptance evidence | The evidence named for this duty in "Who accepts" is verified under the exact declared receiver capability/owner and current role/task-kind/case pins; neither a role title nor self-submission proves acceptance | See that table | Refuse |
| G68-9 return reason | The receiver has the exact independently declared acceptance/return capability for this duty and names what is missing | Payload | Refuse |
| G68-10 accepted | The instance is Accepted; one-shot mode also requires one_shot_settlement_ready: exact original request/admission/instance/source terminal outcome, independent acceptance and verified custody with the stable acknowledgement reserved atomically | Instance | n/a |
| G68-11 lapse allowed | The immutable mode is recurring and the duty's policy is `lapse` and a newer instance of the same duty is Due or later | Declared table; instances | Refuse |
| G68-12 waiver authority | The actor is the owner, or holds the owner's decision (M23), and gives a reason; one-shot mode requires one_shot_settlement_ready with exact original request/admission/instance/source outcome/waiver and verified custody; a late waiver retains the original deadline miss | Decision receipt | Refuse |
| G68-13 principal retired | principal_profile_current and principal_retirement_current are true: the actual lifecycle owner proves the exact bound principal/instance/generation ended or was replaced, with profile-required original binding session/epoch/seat proofs and current wait/custody disposition; those original identity proofs need not remain live. An event alone never proves retirement. E066/E116 apply only to compatible Runtime profiles; service profiles use authentic owner readback through M68-internal, never a fake Runtime session event. Absence/silence is not proof | Pinned lifecycle owner and immutable original binding, current native handler, actual custody/Runtime owner where required | Keep binding/fences and record the missing owner evidence |
| G68-14 admission | Compare original owner/key/terms, current requester grant and actual deadline/profile; no existing admission. For M70 compare the original protected plan version, current phase and absent retirement fence as part of the same admission write. | M68-one-shot-duty original owner records, governing source fence, captured clock and current native controller | Refuse/hold this operation under original key |
| G68-15 exact read/repeat | Independently qualify the exact protected owner/key, request/revision, terms and authorized scope; validate any supplied admission against the found record. Return the original receipt or recorded refusal when found. On the pre-creation projection verify complete absence at the index cut. For M70, either no-instance carrier requires original agreement/member scope and complete request-key/method-scope indexes; final_nonadmission additionally requires no-later-application and the same-boundary retirement fence at the frozen original cut. | Original owner request and read authority, authoritative request/scope indexes, protected retirement compare, and captured receipts when present | Refuse scope or conflict; hold on unresolved readback |
| G68-16 invalid/conflict/unknown | Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |
| G68-17 owner_outcome | Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |
| G68-18 cancel | Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |
| G68-19 deadline | Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |
| G68-20 start | Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |
| G68-21 attempt_ended | Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission; exact command partition before eligibility | M68-one-shot-duty original owner records, captured clock and current native controller; current action grant for admission/cancellation | Refuse/hold this operation under original key |

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Interval since the last closed instance | Board schedule controller | E244 |
| Daily clock time less window | Board schedule controller | E244 |
| Deadline (clock time, or interval end) | Board schedule controller | E248 |

## Behavioral invariants

1. A duty reads done only from a recorded, evidenced submission. Activity without a record is not done; a record without its artifact is not done.
2. The duties, intervals and times live in one declared table. No tool or skill holds its own copy.
3. One open instance per duty and period.
4. An overdue duty has exactly one operational intervention (M14) and it is withdrawn when the instance leaves Overdue.
5. A scheduled receipt records cadence only. It does not settle a coordinator pass (M07), which needs its own verified results.

## The coordinator's declared duties

Sourced duty terms adopted as Board declarations, subject to the policy restrictions below. Each row is one duty the controller instantiates per program.

| Duty id | Role | When due | Artifact or receipt required (G68-6) | Who accepts (G68-8) | Missed policy |
|---|---|---|---|---|---|
| `wake` | coordinator | every 30 minutes | A coordinator observation (M08, E059) and a fleet tick run in the interval, and the actions they emitted executed or their refusal recorded | Board schedule controller, on the M07 pass record for the interval being Settled or Waiting with a registered resume | lapse (provisional D110) |
| `triage` | coordinator | every 2 hours | The check-in record for the triage with rate, cause and change (or "no change") | Board schedule controller, on the record existing with all three fields | lapse (provisional D110; explicit triage declaration may carry) |
| `morning-report` | coordinator | 07:00, zone -08:00, window 30 minutes | The status report page for that due time | Board schedule controller, on reading the page back and its due time matching | carry |
| `evening-report` | coordinator | 17:00, zone -08:00, window 30 minutes | Same | Same | carry |
| `improvement-round` | coordinator | every 7 days | A stored `flow round` record; for each change made, an M66 proposal (E267); each proposed rule change put to the owner with its figures (M23) | Board schedule controller, on the round record and on every proposal having either an M66 id or a decision id | carry |

Who accepts, in general:

| Duty kind | Authorized receiver |
|---|---|
| A duty whose artifact can be verified mechanically (the five above) | Board schedule controller, as the declared receiver |
| An assessment (retro, department health, program review, audit) | The M67 machine: E273 completed is the acceptance |
| A report or review addressed to a person | That person, or the owner |

## Existing code

| Existing | Disposition |
|---|---|
| `ix-board schedule obligations --declared`, `schedule record` and the `obligations/<program>.jsonl` actions file (audit 02 row 37: `Outcome` enum only) | Kept as storage and command surface. `schedule record` becomes the submission (T10, T11, T20). Rewritten around instances with the states above (T3 9.3) |
| `schedule record` refusing an id the note does not declare | Kept: T12 |
| Clock-time rule "done only if recorded no earlier than the window before the deadline" | Kept: G68-7, T13 |
| Recorded cases in `rules/coordinator-obligations/cases/` | Kept as replay inputs for this table |
| Board `cadence` `DueState` NotDue, Due, Overdue (audit 02 row 43) | That is M57. This machine consumes its E244 and E248 |
| Coordinator skill steps that call `schedule record` | Kept; generated from this table |
| dev-team status-report skill duplicating the report duty (audit 01 row 14) | Changed: the duty exists once, here; the skill renders |
| Today: a duty is "done" on the coordinator's own word that it did it | Changed: acceptance needs the artifact (G68-6, G68-8) |

## Checks

- Reachable: Scheduled (T01); Due (T03); Assigned (T04); InProgress (T06); Waiting (T07); Submitted (T10, T11, T20); Accepted (T15); Overdue (T19); Waived (T23); Closed (T18, T22).
- Exits: Scheduled T03, T23; Due T04, T19, T23; Assigned T06, T11, T19, T23; InProgress T07, T10, T19, T23; Waiting T08, T19, T23; Submitted T15, T16; Accepted T18; Overdue T20, T22, T23.
- T3 events: E243, E244, E246, E247, E248, E271, E272, E273, E274, E275, E276 used. E245 `schedule.claimed` moves M57 and is not consumed here.
- Missing from the catalogue: returned (E492), wait changed (E493), closed (E494), lapsed (E495).

## Changes to T3's register

None to states. Closed carries an outcome (`done`, `done late`, `lapsed`) so a missed interval duty can end without a waiver and without being hidden.



## Authority dispositions

D109: wake is a cadence receipt accepted only from an M07 Settled or Waiting record with verified registered resume; manually typed done is refused. D110 provisionally adopts lapse for the30-minute wake and2-hour triage duties; a revisioned triage declaration may explicitly carry. The owner may override. Capture the exact declaration policy per instance; no implicit carry, guessed lapse or backlog deletion is allowed. D111: report schedule is fixed -08:00; DST does not alter it. Normative duty terms are in this repository, not the KB.

## Input and output closure

Catalogue events named in rows: E066, E116, E243, E244, E246, E247, E248, E271, E272, E273, E274, E275, E276, E492, E493, E494, E495. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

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
| duty_mode | String | 0..1 | |
| one_shot_request | JsonObject | 0..1 | |
| one_shot_admission | JsonObject | 0..1 | |
| one_shot_settlement | JsonObject | 0..1 | |
| governing_scope_definition | JsonObject | 0..1 | |
| one_shot_scope_profile_current | Boolean | 1..1 | |
| m70_method_scope | JsonObject | 0..1 | |
| m70_method_scope_required | Boolean | 1..1 | |
| m70_method_scope_current | Boolean | 1..1 | |
| one_shot_request_key | String | 0..1 | |
| one_shot_command_class | String | 0..1 | |
| one_shot_admission_current | Boolean | 1..1 | |
| one_shot_read_current | Boolean | 1..1 | |
| one_shot_refusal_current | Boolean | 1..1 | |
| one_shot_outcome_current | Boolean | 1..1 | |
| one_shot_cancel_current | Boolean | 1..1 | |
| one_shot_deadline_current | Boolean | 1..1 | |
| one_shot_attempt_current | Boolean | 1..1 | |
| one_shot_dispatch_current | Boolean | 1..1 | |
| one_shot_settlement_ready | Boolean | 1..1 | |
| duty | String | 0..1 |  |
| program | String | 0..1 |  |
| period | String | 0..1 |  |
| declaration_revision | Integer | 0..1 | min: 0 |
| role | String | 0..1 |  |
| duty_declaration | JsonObject | 0..1 | |
| duty_assignment | JsonObject | 0..1 | |
| duty_case_binding | JsonObject | 0..1 | |
| duty_binding_current | Boolean | 1..1 | |
| bound_principal | JsonObject | 0..1 | |
| principal_profile_ref | JsonObject | 0..1 | |
| principal_profile_revision | JsonObject | 0..1 | |
| principal_profile_kind | String | 0..1 | |
| principal_generation | JsonObject | 0..1 | |
| principal_lifecycle_evidence | JsonObject | 0..1 | |
| service_instance | JsonObject | 0..1 | |
| principal_profile_current | Boolean | 1..1 | |
| principal_binding_current | Boolean | 1..1 | |
| runtime_wait_binding_current | Boolean | 1..1 | |
| principal_retirement_current | Boolean | 1..1 | |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |
| missed_policy | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| artifact_reference | String | 0..1 |  |
| acceptance_reference | String | 0..1 |  |
| registered_wait | String | 0..1 |  |
| eligible_M68_T01 | Boolean | 1..1 | |
| eligible_M68_T02 | Boolean | 1..1 | |
| eligible_M68_T03 | Boolean | 1..1 | |
| eligible_M68_T04 | Boolean | 1..1 | |
| eligible_M68_T05 | Boolean | 1..1 | |
| eligible_M68_T06 | Boolean | 1..1 | |
| eligible_M68_T07 | Boolean | 1..1 | |
| eligible_M68_T08 | Boolean | 1..1 | |
| eligible_M68_T09 | Boolean | 1..1 | |
| eligible_M68_T10 | Boolean | 1..1 | |
| eligible_M68_T11 | Boolean | 1..1 | |
| eligible_M68_T12 | Boolean | 1..1 | |
| eligible_M68_T13 | Boolean | 1..1 | |
| eligible_M68_T14 | Boolean | 1..1 | |
| eligible_M68_T15 | Boolean | 1..1 | |
| eligible_M68_T16 | Boolean | 1..1 | |
| eligible_M68_T17 | Boolean | 1..1 | |
| eligible_M68_T18 | Boolean | 1..1 | |
| eligible_M68_T19 | Boolean | 1..1 | |
| eligible_M68_T20 | Boolean | 1..1 | |
| eligible_M68_T21 | Boolean | 1..1 | |
| eligible_M68_T22 | Boolean | 1..1 | |
| eligible_M68_T23 | Boolean | 1..1 | |
| eligible_M68_T24 | Boolean | 1..1 | |
| eligible_M68_T25 | Boolean | 1..1 | |
| eligible_M68_T26 | Boolean | 1..1 | |
| eligible_M68_T27 | Boolean | 1..1 | |
| eligible_M68_T28 | Boolean | 1..1 | |
| eligible_M68_T29 | Boolean | 1..1 | |
| eligible_M68_T30 | Boolean | 1..1 | |
| eligible_M68_T31 | Boolean | 1..1 | |
| eligible_M68_T32 | Boolean | 1..1 | |
| eligible_M68_T33 | Boolean | 1..1 | |
| eligible_M68_T34 | Boolean | 1..1 | |
| eligible_M68_T35 | Boolean | 1..1 | |
| eligible_M68_T36 | Boolean | 1..1 | |
| eligible_M68_T37 | Boolean | 1..1 | |
| eligible_M68_T38 | Boolean | 1..1 | |
| eligible_M68_T39 | Boolean | 1..1 | |
| eligible_M68_T40 | Boolean | 1..1 | |
| eligible_M68_T41 | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut. authority_binding is the captured EVIDENCE-AUTHORITY value, not a loose permission token. selected_authority_slot compares the existing local actor slot, while the role definition is open data. The current/assignment/autonomous projections are true only after that contract's exact independent authority, declaration/grant, scope and case comparisons. The qualified context arms are exclusive; unrecognized or unsupported context and missing no-assignment proof remain unknown. These fields cannot be set from a caller Boolean or a later grant during replay. authority_phase separates new_action current acting authority from recorded_fact original issuer/decision pins plus current native handling authority; authentic old facts survive later workflow revocation without authorizing new effects.

## Invariants

### Qualified_M68_T01_E243_actor_1_0

Binding M68_T01_E243_actor_1_0 additionally requires the exact authenticated actor/event and source row M68_T01. eligible_M68_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.principal_profile_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T01 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T01_E243_actor_2_1

Binding M68_T01_E243_actor_2_1 additionally requires the exact authenticated actor/event and source row M68_T01. eligible_M68_T01 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.principal_profile_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T01 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T02_E243_actor_1_2

Binding M68_T02_E243_actor_1_2 additionally requires the exact authenticated actor/event and source row M68_T02. eligible_M68_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.selected_authority_slot = "actor_1" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T02 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T02_E243_actor_2_3

Binding M68_T02_E243_actor_2_3 additionally requires the exact authenticated actor/event and source row M68_T02. eligible_M68_T02 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T02 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T03_E244_actor_3_4

Binding M68_T03_E244_actor_3_4 additionally requires the exact authenticated actor/event and source row M68_T03. eligible_M68_T03 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T03 = true and self.current_state = "Scheduled" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T04_E274_actor_4_5

Binding M68_T04_E274_actor_4_5 additionally requires the exact authenticated actor/event and source row M68_T04. eligible_M68_T04 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or self.one_shot_dispatch_current = true) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T04 = true and self.current_state = "Due" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T05_E274_actor_4_6

Binding M68_T05_E274_actor_4_6 additionally requires the exact authenticated actor/event and source row M68_T05. eligible_M68_T05 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T05 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T06_E246_actor_5_7

Binding M68_T06_E246_actor_5_7 additionally requires the exact authenticated actor/event and source row M68_T06. eligible_M68_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T06 = true and self.current_state = "Assigned" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T06_E271_actor_5_8

Binding M68_T06_E271_actor_5_8 additionally requires the exact authenticated actor/event and source row M68_T06. eligible_M68_T06 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T06 = true and self.current_state = "Assigned" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T07_E493_actor_6_9

Binding M68_T07_E493_actor_6_9 additionally requires the exact authenticated actor/event and source row M68_T07. eligible_M68_T07 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.runtime_wait_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_6" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T07 = true and self.current_state = "InProgress" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T08_E493_actor_7_10

Binding M68_T08_E493_actor_7_10 additionally requires the exact authenticated actor/event and source row M68_T08. eligible_M68_T08 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.runtime_wait_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_7" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T08 = true and self.current_state = "Waiting" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T09_E493_actor_5_11

Binding M68_T09_E493_actor_5_11 additionally requires the exact authenticated actor/event and source row M68_T09. eligible_M68_T09 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T09 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T10_E247_actor_5_12

Binding M68_T10_E247_actor_5_12 additionally requires the exact authenticated actor/event and source row M68_T10. eligible_M68_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T10 = true and self.current_state = "InProgress" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T10_E272_actor_5_13

Binding M68_T10_E272_actor_5_13 additionally requires the exact authenticated actor/event and source row M68_T10. eligible_M68_T10 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T10 = true and self.current_state = "InProgress" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T11_E247_actor_5_14

Binding M68_T11_E247_actor_5_14 additionally requires the exact authenticated actor/event and source row M68_T11. eligible_M68_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T11 = true and self.current_state = "Assigned" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T11_E272_actor_5_15

Binding M68_T11_E272_actor_5_15 additionally requires the exact authenticated actor/event and source row M68_T11. eligible_M68_T11 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T11 = true and self.current_state = "Assigned" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T12_E247_actor_5_16

Binding M68_T12_E247_actor_5_16 additionally requires the exact authenticated actor/event and source row M68_T12. eligible_M68_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T12 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T12_E247_actor_5_17

Binding M68_T12_E247_actor_5_17 additionally requires the exact authenticated actor/event and source row M68_T12. eligible_M68_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T12 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T12_E272_actor_5_18

Binding M68_T12_E272_actor_5_18 additionally requires the exact authenticated actor/event and source row M68_T12. eligible_M68_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T12 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T12_E272_actor_5_19

Binding M68_T12_E272_actor_5_19 additionally requires the exact authenticated actor/event and source row M68_T12. eligible_M68_T12 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T12 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T13_E247_actor_5_20

Binding M68_T13_E247_actor_5_20 additionally requires the exact authenticated actor/event and source row M68_T13. eligible_M68_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T13 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T13_E247_actor_5_21

Binding M68_T13_E247_actor_5_21 additionally requires the exact authenticated actor/event and source row M68_T13. eligible_M68_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T13 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T13_E272_actor_5_22

Binding M68_T13_E272_actor_5_22 additionally requires the exact authenticated actor/event and source row M68_T13. eligible_M68_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T13 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T13_E272_actor_5_23

Binding M68_T13_E272_actor_5_23 additionally requires the exact authenticated actor/event and source row M68_T13. eligible_M68_T13 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T13 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T14_E247_actor_5_24

Binding M68_T14_E247_actor_5_24 additionally requires the exact authenticated actor/event and source row M68_T14. eligible_M68_T14 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T14 = true and self.current_state = "InProgress" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T15_E275_actor_8_25

Binding M68_T15_E275_actor_8_25 additionally requires the exact authenticated actor/event and source row M68_T15. eligible_M68_T15 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_8" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T15 = true and self.current_state = "Submitted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T16_E492_actor_9_26

Binding M68_T16_E492_actor_9_26 additionally requires the exact authenticated actor/event and source row M68_T16. eligible_M68_T16 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T16 = true and self.current_state = "Submitted" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T17_E275_actor_9_27

Binding M68_T17_E275_actor_9_27 additionally requires the exact authenticated actor/event and source row M68_T17. eligible_M68_T17 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_9" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T17 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T18_E494_actor_4_28

Binding M68_T18_E494_actor_4_28 additionally requires the exact authenticated actor/event and source row M68_T18. eligible_M68_T18 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T18 = true and self.current_state = "Accepted" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T19_E248_actor_3_29

Binding M68_T19_E248_actor_3_29 additionally requires the exact authenticated actor/event and source row M68_T19. eligible_M68_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T19 = true and self.current_state = "Due" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T19_E248_actor_3_30

Binding M68_T19_E248_actor_3_30 additionally requires the exact authenticated actor/event and source row M68_T19. eligible_M68_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T19 = true and self.current_state = "Assigned" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T19_E248_actor_3_31

Binding M68_T19_E248_actor_3_31 additionally requires the exact authenticated actor/event and source row M68_T19. eligible_M68_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T19 = true and self.current_state = "InProgress" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T19_E248_actor_3_32

Binding M68_T19_E248_actor_3_32 additionally requires the exact authenticated actor/event and source row M68_T19. eligible_M68_T19 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T19 = true and self.current_state = "Waiting" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T20_E247_actor_5_33

Binding M68_T20_E247_actor_5_33 additionally requires the exact authenticated actor/event and source row M68_T20. eligible_M68_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T20 = true and self.current_state = "Overdue" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T20_E272_actor_5_34

Binding M68_T20_E272_actor_5_34 additionally requires the exact authenticated actor/event and source row M68_T20. eligible_M68_T20 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T20 = true and self.current_state = "Overdue" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T21_E274_actor_4_35

Binding M68_T21_E274_actor_4_35 additionally requires the exact authenticated actor/event and source row M68_T21. eligible_M68_T21 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or self.one_shot_dispatch_current = true) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T21 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T22_E495_actor_4_36

Binding M68_T22_E495_actor_4_36 additionally requires the exact authenticated actor/event and source row M68_T22. eligible_M68_T22 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T22 = true and self.current_state = "Overdue" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_37

Binding M68_T23_E276_actor_10_37 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "Scheduled" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_38

Binding M68_T23_E276_actor_10_38 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "Due" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_39

Binding M68_T23_E276_actor_10_39 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "Assigned" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_40

Binding M68_T23_E276_actor_10_40 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "InProgress" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_41

Binding M68_T23_E276_actor_10_41 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "Waiting" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T23_E276_actor_10_42

Binding M68_T23_E276_actor_10_42 additionally requires the exact authenticated actor/event and source row M68_T23. eligible_M68_T23 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)))) and (self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and (self.duty_mode = "recurring" or self.one_shot_settlement_ready = true) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T23 = true and self.current_state = "Overdue" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T24_E276_actor_10_43

Binding M68_T24_E276_actor_10_43 additionally requires the exact authenticated actor/event and source row M68_T24. eligible_M68_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T24 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T24_E276_actor_10_44

Binding M68_T24_E276_actor_10_44 additionally requires the exact authenticated actor/event and source row M68_T24. eligible_M68_T24 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_10" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T24 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T25_E248_actor_3_45

Binding M68_T25_E248_actor_3_45 additionally requires the exact authenticated actor/event and source row M68_T25. eligible_M68_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T25 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T25_E248_actor_3_46

Binding M68_T25_E248_actor_3_46 additionally requires the exact authenticated actor/event and source row M68_T25. eligible_M68_T25 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_3" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T25 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_47

Binding M68_T26_E273_actor_11_47 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_48

Binding M68_T26_E273_actor_11_48 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_49

Binding M68_T26_E273_actor_11_49 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_50

Binding M68_T26_E273_actor_11_50 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_51

Binding M68_T26_E273_actor_11_51 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Waiting" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_52

Binding M68_T26_E273_actor_11_52 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_53

Binding M68_T26_E273_actor_11_53 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_54

Binding M68_T26_E273_actor_11_54 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_55

Binding M68_T26_E273_actor_11_55 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T26_E273_actor_11_56

Binding M68_T26_E273_actor_11_56 additionally requires the exact authenticated actor/event and source row M68_T26. eligible_M68_T26 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.duty_binding_current = true and self.selected_authority_slot = "actor_11" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T26 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_57

Binding M68_T27_M68_internal_actor_12_57 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_58

Binding M68_T27_M68_internal_actor_12_58 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_59

Binding M68_T27_M68_internal_actor_12_59 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_60

Binding M68_T27_M68_internal_actor_12_60 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_61

Binding M68_T27_M68_internal_actor_12_61 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Waiting" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_62

Binding M68_T27_M68_internal_actor_12_62 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_63

Binding M68_T27_M68_internal_actor_12_63 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_64

Binding M68_T27_M68_internal_actor_12_64 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_65

Binding M68_T27_M68_internal_actor_12_65 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T27_M68_internal_actor_12_66

Binding M68_T27_M68_internal_actor_12_66 additionally requires the exact authenticated actor/event and source row M68_T27. eligible_M68_T27 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T27 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T28_M68_internal_actor_12_67

Binding M68_T28_M68_internal_actor_12_67 additionally requires the exact authenticated actor/event and source row M68_T28. eligible_M68_T28 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T28 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T28_M68_internal_actor_12_68

Binding M68_T28_M68_internal_actor_12_68 additionally requires the exact authenticated actor/event and source row M68_T28. eligible_M68_T28 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.selected_authority_slot = "actor_12" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T28 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E066_actor_4_69

Binding M68_T29_E066_actor_4_69 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Assigned" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E066_actor_4_70

Binding M68_T29_E066_actor_4_70 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "InProgress" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E066_actor_4_71

Binding M68_T29_E066_actor_4_71 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Waiting" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E116_actor_4_72

Binding M68_T29_E116_actor_4_72 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Assigned" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E116_actor_4_73

Binding M68_T29_E116_actor_4_73 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "InProgress" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_E116_actor_4_74

Binding M68_T29_E116_actor_4_74 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "runtime_session" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Waiting" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T30_E243_actor_2_75

Binding M68_T30_E243_actor_2_75 additionally requires the exact authenticated actor/event and source row M68_T30. eligible_M68_T30 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.principal_profile_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_2" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T30 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_76

Binding M68_T31_E243_actor_4_76 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_77

Binding M68_T31_E243_actor_4_77 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_78

Binding M68_T31_E243_actor_4_78 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_79

Binding M68_T31_E243_actor_4_79 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_80

Binding M68_T31_E243_actor_4_80 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Waiting" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_81

Binding M68_T31_E243_actor_4_81 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_82

Binding M68_T31_E243_actor_4_82 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_83

Binding M68_T31_E243_actor_4_83 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_84

Binding M68_T31_E243_actor_4_84 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T31_E243_actor_4_85

Binding M68_T31_E243_actor_4_85 additionally requires the exact authenticated actor/event and source row M68_T31. eligible_M68_T31 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T31 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T32_E243_actor_4_86

Binding M68_T32_E243_actor_4_86 additionally requires the exact authenticated actor/event and source row M68_T32. eligible_M68_T32 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
self.duty_mode = "recurring" and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T32 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T33_E247_actor_5_87

Binding M68_T33_E247_actor_5_87 additionally requires the exact authenticated actor/event and source row M68_T33. eligible_M68_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T33 = true and self.current_state = "InProgress" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T33_E247_actor_5_88

Binding M68_T33_E247_actor_5_88 additionally requires the exact authenticated actor/event and source row M68_T33. eligible_M68_T33 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_current = true and self.principal_binding_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_5" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T33 = true and self.current_state = "Waiting" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_M68_internal_actor_4_89

Binding M68_T29_M68_internal_actor_4_89 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "service_instance" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Assigned" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_M68_internal_actor_4_90

Binding M68_T29_M68_internal_actor_4_90 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "service_instance" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "InProgress" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T29_M68_internal_actor_4_91

Binding M68_T29_M68_internal_actor_4_91 additionally requires the exact authenticated actor/event and source row M68_T29. eligible_M68_T29 is derived only from its complete original-cut guard/authority/evidence; resolved_target is the unique target derived from the row's conditional evidence before transition selection, never a caller-chosen permission. Unknown/ambiguous target has no qualified value and cannot fire either alternative.

```filament
(self.duty_mode = "recurring" or (self.duty_mode = "one_shot" and self.one_shot_admission_current = true)) and self.principal_profile_kind = "service_instance" and self.principal_profile_current = true and self.principal_retirement_current = true and self.duty_binding_current = true and self.selected_authority_slot = "actor_4" and (self.authority_phase = "new_action" or self.authority_phase = "recorded_fact") and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.eligible_M68_T29 = true and self.current_state = "Waiting" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T34_one_shot_Scheduled

G68-14, exact admission binding for M68-T34. Compare original owner/key/terms, current requester grant and actual deadline/profile; no existing admission. For M70, compare the actual original plan version, active phase and absent retirement fence within the protected allocation. A stale or unavailable fence cannot qualify. Atomically store one admission and Due instance; no E243, recurring clock or successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "new_admission" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_admission_current = true and self.eligible_M68_T34 = true and self.current_state = "Scheduled" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Scheduled

G68-15, exact read/repeat binding for M68-T35. In the Scheduled pre-creation projection the revision comparison binds the protected request and authoritative index cut. If no instance exists, return the qualified [no-admission proof](ix://agent-ix/ix-board/M68-one-shot-absence) or [M70 frozen-cut scope readback](ix://agent-ix/ix-board/M68-m70-scope-readback) without fabricating a duty revision, clock or custody. Both M70 final paths require final_nonadmission with original agreement/member scope, complete dual-index coverage and no-admission/no-later-application under the same-boundary retirement fence. Pending/unknown remains unresolved. If admission already won, resolve its original result and apply the standard receipt, clock and custody comparisons. Validate a supplied admission against that found record; an exact repeat may instead resolve its original recorded refusal. The command partition is independently derived. The read grants no new duty effect.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Due

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Assigned

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_InProgress

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Waiting

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Waiting" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Submitted

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Accepted

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Closed

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Overdue

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T35_one_shot_Waived

G68-15, exact exact read/repeat binding for M68-T35. Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "original_key_read" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_read_current = true and self.eligible_M68_T35 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Scheduled

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Scheduled" and self.resolved_target = "Scheduled" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Due

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Due" and self.resolved_target = "Due" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Assigned

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Assigned" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_InProgress

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "InProgress" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Waiting

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Waiting" and self.resolved_target = "Waiting" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Submitted

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Submitted" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Accepted

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Accepted" and self.resolved_target = "Accepted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Closed

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Closed" and self.resolved_target = "Closed" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Overdue

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Overdue" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T36_one_shot_Waived

G68-16, exact invalid/conflict/unknown binding for M68-T36. Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
self.one_shot_command_class = "refusal" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_refusal_current = true and self.eligible_M68_T36 = true and self.current_state = "Waived" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T37_one_shot_Assigned

G68-17, exact owner_outcome binding for M68-T37. Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "owner_outcome" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_outcome_current = true and self.eligible_M68_T37 = true and self.current_state = "Assigned" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T37_one_shot_InProgress

G68-17, exact owner_outcome binding for M68-T37. Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "owner_outcome" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_outcome_current = true and self.eligible_M68_T37 = true and self.current_state = "InProgress" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T37_one_shot_Overdue

G68-17, exact owner_outcome binding for M68-T37. Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "owner_outcome" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_outcome_current = true and self.eligible_M68_T37 = true and self.current_state = "Overdue" and self.resolved_target = "Submitted" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T38_one_shot_Due

G68-18, exact cancel binding for M68-T38. Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "cancel" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_cancel_current = true and self.eligible_M68_T38 = true and self.current_state = "Due" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T38_one_shot_Assigned

G68-18, exact cancel binding for M68-T38. Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "cancel" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_cancel_current = true and self.eligible_M68_T38 = true and self.current_state = "Assigned" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T38_one_shot_InProgress

G68-18, exact cancel binding for M68-T38. Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "cancel" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_cancel_current = true and self.eligible_M68_T38 = true and self.current_state = "InProgress" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T38_one_shot_Waiting

G68-18, exact cancel binding for M68-T38. Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "cancel" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_cancel_current = true and self.eligible_M68_T38 = true and self.current_state = "Waiting" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T38_one_shot_Overdue

G68-18, exact cancel binding for M68-T38. Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "cancel" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "new_action" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_cancel_current = true and self.eligible_M68_T38 = true and self.current_state = "Overdue" and self.resolved_target = "Waived" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T39_one_shot_Due

G68-19, exact deadline binding for M68-T39. Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "deadline" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_deadline_current = true and self.eligible_M68_T39 = true and self.current_state = "Due" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T39_one_shot_Assigned

G68-19, exact deadline binding for M68-T39. Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "deadline" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_deadline_current = true and self.eligible_M68_T39 = true and self.current_state = "Assigned" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T39_one_shot_InProgress

G68-19, exact deadline binding for M68-T39. Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "deadline" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_deadline_current = true and self.eligible_M68_T39 = true and self.current_state = "InProgress" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T39_one_shot_Waiting

G68-19, exact deadline binding for M68-T39. Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "deadline" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_deadline_current = true and self.eligible_M68_T39 = true and self.current_state = "Waiting" and self.resolved_target = "Overdue" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T40_one_shot_Assigned

G68-20, exact start binding for M68-T40. Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "start" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_attempt_current = true and self.eligible_M68_T40 = true and self.current_state = "Assigned" and self.resolved_target = "InProgress" and self.expected_revision = self.subject_revision
```

### Qualified_M68_T41_one_shot_InProgress

G68-21, exact attempt_ended binding for M68-T41. Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission. Complete M68-one-shot-duty original-key/source/authority/clock/custody joins and independently derived disjoint command eligibility are mandatory; these are never caller flags.

```filament
present(self.governing_scope_definition) and self.one_shot_scope_profile_current = true and (self.m70_method_scope_required = false or (self.m70_method_scope_required = true and present(self.m70_method_scope) and self.m70_method_scope_current = true)) and self.one_shot_command_class = "attempt_ended" and self.duty_mode = "one_shot" and self.selected_authority_slot = "actor_4" and self.authority_phase = "recorded_fact" and self.authority_binding_current = true and ((self.authority_context = "assignment" and self.assignment_binding_current = true) or (self.authority_context = "autonomous" and self.autonomous_authority_current = true)) and self.one_shot_attempt_current = true and self.eligible_M68_T41 = true and self.current_state = "InProgress" and self.resolved_target = "Assigned" and self.expected_revision = self.subject_revision
```

## Operations

### M68_T01_E243_actor_1_0

Source row M68-T01; event E243; actor Service owner. Full guard: G68-1. Effects: Create the next instance of the duty. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T01_E243_actor_1_0

### M68_T01_E243_actor_2_1

Source row M68-T01; event E243; actor Program owner. Full guard: G68-1. Effects: Create the next instance of the duty. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T01_E243_actor_2_1

### M68_T02_E243_actor_1_2

Source row M68-T02; event E243; actor Service owner. Full guard: G68-1 false. Effects: Refuse the declaration (unqualified role/task-kind/case binding, both an interval and clock times, no artifact named). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T02_E243_actor_1_2

### M68_T02_E243_actor_2_3

Source row M68-T02; event E243; actor Program owner. Full guard: G68-1 false. Effects: Refuse the declaration (unqualified role/task-kind/case binding, both an interval and clock times, no artifact named). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T02_E243_actor_2_3

### M68_T03_E244_actor_3_4

Source row M68-T03; event E244; actor Scheduler. Full guard: G68-2. Effects: Mark the instance due with its deadline. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T03_E244_actor_3_4

### M68_T04_E274_actor_4_5

Source row M68-T04; event E274; actor Board schedule controller. Full guard: G68-3. Effects: Bind the instance to the qualified current role/task-kind/case principal under its exact governing declaration and applicable assignment; show it in that declared role's obligations (M11, M07). Emission: E274. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T04_E274_actor_4_5

### M68_T05_E274_actor_4_6

Source row M68-T05; event E274; actor Board schedule controller. Full guard: G68-3 false or unknown (no qualified live principal under the declared owner profile). Effects: No move; record that the role is unstaffed. The clock continues. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T05_E274_actor_4_6

### M68_T06_E246_actor_5_7

Source row M68-T06; event E246; actor Duty owner. Full guard: G68-4. Effects: Record the start. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T06_E246_actor_5_7

### M68_T06_E271_actor_5_8

Source row M68-T06; event E271; actor Duty owner. Full guard: G68-4. Effects: Record the start. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T06_E271_actor_5_8

### M68_T07_E493_actor_6_9

Source row M68-T07; event E493; actor Duty owner through Runtime. Full guard: G68-5. Effects: Record the wait id. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T07_E493_actor_6_9

### M68_T08_E493_actor_7_10

Source row M68-T08; event E493; actor Runtime. Full guard: G68-5. Effects: Clear the wait. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T08_E493_actor_7_10

### M68_T09_E493_actor_5_11

Source row M68-T09; event E493; actor Duty owner. Full guard: G68-5 false (no registered wait behind it). Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T09_E493_actor_5_11

### M68_T10_E247_actor_5_12

Source row M68-T10; event E247; actor Duty owner. Full guard: G68-6, G68-7. Effects: Store the artifact reference and the time done. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T10_E247_actor_5_12

### M68_T10_E272_actor_5_13

Source row M68-T10; event E272; actor Duty owner. Full guard: G68-6, G68-7. Effects: Store the artifact reference and the time done. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T10_E272_actor_5_13

### M68_T11_E247_actor_5_14

Source row M68-T11; event E247; actor Duty owner. Full guard: G68-6, G68-7. Effects: Same (the start was not recorded separately; the submission stands for both). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T11_E247_actor_5_14

### M68_T11_E272_actor_5_15

Source row M68-T11; event E272; actor Duty owner. Full guard: G68-6, G68-7. Effects: Same (the start was not recorded separately; the submission stands for both). Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T11_E272_actor_5_15

### M68_T12_E247_actor_5_16

Source row M68-T12; event E247; actor Duty owner. Full guard: G68-6 false (the duty id is not declared, or the artifact is missing). Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T12_E247_actor_5_16

### M68_T12_E247_actor_5_17

Source row M68-T12; event E247; actor Duty owner. Full guard: G68-6 false (the duty id is not declared, or the artifact is missing). Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T12_E247_actor_5_17

### M68_T12_E272_actor_5_18

Source row M68-T12; event E272; actor Duty owner. Full guard: G68-6 false (the duty id is not declared, or the artifact is missing). Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T12_E272_actor_5_18

### M68_T12_E272_actor_5_19

Source row M68-T12; event E272; actor Duty owner. Full guard: G68-6 false (the duty id is not declared, or the artifact is missing). Effects: Refuse. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T12_E272_actor_5_19

### M68_T13_E247_actor_5_20

Source row M68-T13; event E247; actor Duty owner. Full guard: G68-7 false (outside the window of a clock-time duty). Effects: Refuse for this deadline; the record may match another instance. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T13_E247_actor_5_20

### M68_T13_E247_actor_5_21

Source row M68-T13; event E247; actor Duty owner. Full guard: G68-7 false (outside the window of a clock-time duty). Effects: Refuse for this deadline; the record may match another instance. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T13_E247_actor_5_21

### M68_T13_E272_actor_5_22

Source row M68-T13; event E272; actor Duty owner. Full guard: G68-7 false (outside the window of a clock-time duty). Effects: Refuse for this deadline; the record may match another instance. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T13_E272_actor_5_22

### M68_T13_E272_actor_5_23

Source row M68-T13; event E272; actor Duty owner. Full guard: G68-7 false (outside the window of a clock-time duty). Effects: Refuse for this deadline; the record may match another instance. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T13_E272_actor_5_23

### M68_T14_E247_actor_5_24

Source row M68-T14; event E247; actor Duty owner. Full guard: none. Effects: Record the failed attempt; the duty is still owed. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T14_E247_actor_5_24

### M68_T15_E275_actor_8_25

Source row M68-T15; event E275; actor Authorized receiver (see section "Who accepts"). Full guard: G68-8. Effects: Record acceptance and its evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T15_E275_actor_8_25

### M68_T16_E492_actor_9_26

Source row M68-T16; event E492; actor Authorized receiver. Full guard: G68-9. Effects: Record the reason; the duty is owed again under the same instance. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T16_E492_actor_9_26

### M68_T17_E275_actor_9_27

Source row M68-T17; event E275; actor Authorized receiver. Full guard: G68-8 false or unknown. Effects: Refuse; name the missing evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T17_E275_actor_9_27

### M68_T18_E494_actor_4_28

Source row M68-T18; event E494; actor Board schedule controller. Full guard: G68-10. Effects: Atomically close with exact independent acceptance/custody and source terminal evidence. Recurring mode ensures its successor; one-shot mode stores the stable original-key M68 settlement acknowledgement and creates no successor. Emission: E494. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T18_E494_actor_4_28

### M68_T19_E248_actor_3_29

Source row M68-T19; event E248; actor Scheduler. Full guard: recurring mode; exact original instance/deadline fence. Effects: Mark overdue. M14 opens one intervention for the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T19_E248_actor_3_29

### M68_T19_E248_actor_3_30

Source row M68-T19; event E248; actor Scheduler. Full guard: recurring mode; exact original instance/deadline fence. Effects: Mark overdue. M14 opens one intervention for the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T19_E248_actor_3_30

### M68_T19_E248_actor_3_31

Source row M68-T19; event E248; actor Scheduler. Full guard: recurring mode; exact original instance/deadline fence. Effects: Mark overdue. M14 opens one intervention for the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T19_E248_actor_3_31

### M68_T19_E248_actor_3_32

Source row M68-T19; event E248; actor Scheduler. Full guard: recurring mode; exact original instance/deadline fence. Effects: Mark overdue. M14 opens one intervention for the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T19_E248_actor_3_32

### M68_T20_E247_actor_5_33

Source row M68-T20; event E247; actor Duty owner. Full guard: G68-6. Effects: Store the artifact, marked late. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T20_E247_actor_5_33

### M68_T20_E272_actor_5_34

Source row M68-T20; event E272; actor Duty owner. Full guard: G68-6. Effects: Store the artifact, marked late. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T20_E272_actor_5_34

### M68_T21_E274_actor_4_35

Source row M68-T21; event E274; actor Board schedule controller. Full guard: G68-3. Effects: Bind the role holder; stays Overdue. Emission: E274. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T21_E274_actor_4_35

### M68_T22_E495_actor_4_36

Source row M68-T22; event E495; actor Board schedule controller. Full guard: G68-11. Effects: Close lapsed with miss retained; reuse/ensure the already newer due instance by exact recurrence key, never create a duplicate or reset its deadline. Emission: E495, E494. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T22_E495_actor_4_36

### M68_T23_E276_actor_10_37

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_37

### M68_T23_E276_actor_10_38

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_38

### M68_T23_E276_actor_10_39

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_39

### M68_T23_E276_actor_10_40

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_40

### M68_T23_E276_actor_10_41

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_41

### M68_T23_E276_actor_10_42

Source row M68-T23; event E276; actor Authorized owner. Full guard: G68-12. Effects: Atomically record authorized waiver and withdraw this instance's M14 intervention. Recurring mode ensures its still-enabled successor; one-shot mode retains original source outcome/waiver and stores its stable original-key settlement acknowledgement without a successor. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T23_E276_actor_10_42

### M68_T24_E276_actor_10_43

Source row M68-T24; event E276; actor Authorized owner. Full guard: none. Effects: Refuse: the work is done; accept or return it. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T24_E276_actor_10_43

### M68_T24_E276_actor_10_44

Source row M68-T24; event E276; actor Authorized owner. Full guard: none. Effects: Refuse: the work is done; accept or return it. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T24_E276_actor_10_44

### M68_T25_E248_actor_3_45

Source row M68-T25; event E248; actor Scheduler. Full guard: none. Effects: No move: nothing more is owed by the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T25_E248_actor_3_45

### M68_T25_E248_actor_3_46

Source row M68-T25; event E248; actor Scheduler. Full guard: none. Effects: No move: nothing more is owed by the duty owner. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T25_E248_actor_3_46

### M68_T26_E273_actor_11_47

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_47

### M68_T26_E273_actor_11_48

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_48

### M68_T26_E273_actor_11_49

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_49

### M68_T26_E273_actor_11_50

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_50

### M68_T26_E273_actor_11_51

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_51

### M68_T26_E273_actor_11_52

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_52

### M68_T26_E273_actor_11_53

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_53

### M68_T26_E273_actor_11_54

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_54

### M68_T26_E273_actor_11_55

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_55

### M68_T26_E273_actor_11_56

Source row M68-T26; event E273; actor Assessment owner. Full guard: exact original completed assessment and admitted duty scope; candidate only. Effects: Retain original candidate evidence; independent G68-8/T15 still governs acceptance and Incomplete supplies no settlement. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T26_E273_actor_11_56

### M68_T27_M68_internal_actor_12_57

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_57

### M68_T27_M68_internal_actor_12_58

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_58

### M68_T27_M68_internal_actor_12_59

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_59

### M68_T27_M68_internal_actor_12_60

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_60

### M68_T27_M68_internal_actor_12_61

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_61

### M68_T27_M68_internal_actor_12_62

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_62

### M68_T27_M68_internal_actor_12_63

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_63

### M68_T27_M68_internal_actor_12_64

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_64

### M68_T27_M68_internal_actor_12_65

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_65

### M68_T27_M68_internal_actor_12_66

Source row M68-T27; event M68-internal; actor Authenticated original event producer. Full guard: duplicate. Effects: None. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T27_M68_internal_actor_12_66

### M68_T28_M68_internal_actor_12_67

Source row M68-T28; event M68-internal; actor Authenticated original event producer. Full guard: none. Effects: Refuse; keep as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T28_M68_internal_actor_12_67

### M68_T28_M68_internal_actor_12_68

Source row M68-T28; event M68-internal; actor Authenticated original event producer. Full guard: none. Effects: Refuse; keep as late evidence. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T28_M68_internal_actor_12_68

### M68_T29_E066_actor_4_69

Source row M68-T29; event E066; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E066_actor_4_69

### M68_T29_E066_actor_4_70

Source row M68-T29; event E066; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E066_actor_4_70

### M68_T29_E066_actor_4_71

Source row M68-T29; event E066; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E066_actor_4_71

### M68_T29_E116_actor_4_72

Source row M68-T29; event E116; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E116_actor_4_72

### M68_T29_E116_actor_4_73

Source row M68-T29; event E116; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E116_actor_4_73

### M68_T29_E116_actor_4_74

Source row M68-T29; event E116; actor Board schedule controller. Full guard: G68-13 and actual Runtime-profile lifecycle identity/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T29_E116_actor_4_74

### M68_T30_E243_actor_2_75

Source row M68-T30; event E243; actor Program owner. Full guard: G68-1. Effects: Replace the not-yet-due instance with one under the new declaration. Instances already Due or later keep their terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T30_E243_actor_2_75

### M68_T31_E243_actor_4_76

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_76

### M68_T31_E243_actor_4_77

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_77

### M68_T31_E243_actor_4_78

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_78

### M68_T31_E243_actor_4_79

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_79

### M68_T31_E243_actor_4_80

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_80

### M68_T31_E243_actor_4_81

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_81

### M68_T31_E243_actor_4_82

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_82

### M68_T31_E243_actor_4_83

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_83

### M68_T31_E243_actor_4_84

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_84

### M68_T31_E243_actor_4_85

Source row M68-T31; event E243; actor Board schedule controller. Full guard: expected declaration revision differs. Effects: Refuse; due instances keep their captured terms. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T31_E243_actor_4_85

### M68_T32_E243_actor_4_86

Source row M68-T32; event E243; actor Board schedule controller. Full guard: current missed-policy binding absent, unresolved or mismatched. Effects: Refuse only the unbound declaration; require current provisional D110 or explicit superseding owner policy; never guess lapse/carry. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T32_E243_actor_4_86

### M68_T33_E247_actor_5_87

Source row M68-T33; event E247; actor Duty owner. Full guard: G68-4; exact profile-qualified principal/lifecycle generation and cancelled attempt receipt. Effects: Preserve outstanding duty and resume coverage; cancellation is not a waiver. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T33_E247_actor_5_87

### M68_T33_E247_actor_5_88

Source row M68-T33; event E247; actor Duty owner. Full guard: G68-4; exact profile-qualified principal/lifecycle generation and cancelled attempt receipt. Effects: Preserve outstanding duty and resume coverage; cancellation is not a waiver. Emission: none. Unknown evidence refuses and records its supplying authority; this binding never weakens the original row.

Pre: Qualified_M68_T33_E247_actor_5_88

### M68_T29_M68_internal_actor_4_89

Source row M68-T29; event M68-internal; actor Board schedule controller. Full guard: G68-13; completion_row M68-T29; authentic service-owner lifecycle readback for the exact bound principal/instance/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. This consumes owner evidence through the existing local controller input; it does not synthesize a Runtime event or settle M12 custody.

Pre: Qualified_M68_T29_M68_internal_actor_4_89

### M68_T29_M68_internal_actor_4_90

Source row M68-T29; event M68-internal; actor Board schedule controller. Full guard: G68-13; completion_row M68-T29; authentic service-owner lifecycle readback for the exact bound principal/instance/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. This consumes owner evidence through the existing local controller input; it does not synthesize a Runtime event or settle M12 custody.

Pre: Qualified_M68_T29_M68_internal_actor_4_90

### M68_T29_M68_internal_actor_4_91

Source row M68-T29; event M68-internal; actor Board schedule controller. Full guard: G68-13; completion_row M68-T29; authentic service-owner lifecycle readback for the exact bound principal/instance/generation. Effects: Unbind; the duty is assigned again to the successor by T04. Emission: none. This consumes owner evidence through the existing local controller input; it does not synthesize a Runtime event or settle M12 custody.

Pre: Qualified_M68_T29_M68_internal_actor_4_91

### M68_T34_one_shot_Scheduled

Source row M68-T34; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Compare original owner/key/terms, current requester grant and actual deadline/profile; no existing admission. Atomically store one admission and Due instance; no E243, recurring clock or successor. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T34_one_shot_Scheduled

### M68_T35_one_shot_Scheduled

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. An exact scoped read or repeat returns the original result or recorded refusal when present. A complete pre-creation index cut permits a scoped no-admission result or M70 frozen-cut scope readback; both final paths require the same final_nonadmission comparison, and pending/unknown remains unresolved. The controller records no new duty effect or event.

Pre: Qualified_M68_T35_one_shot_Scheduled

### M68_T35_one_shot_Due

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Due

### M68_T35_one_shot_Assigned

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Assigned

### M68_T35_one_shot_InProgress

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_InProgress

### M68_T35_one_shot_Waiting

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Waiting

### M68_T35_one_shot_Submitted

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Submitted

### M68_T35_one_shot_Accepted

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Accepted

### M68_T35_one_shot_Closed

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Closed

### M68_T35_one_shot_Overdue

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Overdue

### M68_T35_one_shot_Waived

Source row M68-T35; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact scoped original-key read or recorded command repeat, selected before new action eligibility. Return original admission/claim/settlement; no new effect. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T35_one_shot_Waived

### M68_T36_one_shot_Scheduled

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Scheduled

### M68_T36_one_shot_Due

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Due

### M68_T36_one_shot_Assigned

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Assigned

### M68_T36_one_shot_InProgress

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_InProgress

### M68_T36_one_shot_Waiting

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Waiting

### M68_T36_one_shot_Submitted

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Submitted

### M68_T36_one_shot_Accepted

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Accepted

### M68_T36_one_shot_Closed

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Closed

### M68_T36_one_shot_Overdue

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Overdue

### M68_T36_one_shot_Waived

Source row M68-T36; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Conflicting terms, stale revision, unavailable proof or invalid/ineligible command; no other one-shot branch qualifies. Refuse/hold exact operation, retain original key/custody/deadline. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T36_one_shot_Waived

### M68_T37_one_shot_Assigned

Source row M68-T37; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T37_one_shot_Assigned

### M68_T37_one_shot_InProgress

Source row M68-T37; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T37_one_shot_InProgress

### M68_T37_one_shot_Overdue

Source row M68-T37; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original request/admission/instance and qualified owner terminal outcome/custody. Store completion artifact with late history; independent acceptance still pending, no settlement. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T37_one_shot_Overdue

### M68_T38_one_shot_Due

Source row M68-T38; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Emission: M68-one-shot-cancel-settled from the same protected terminal record. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T38_one_shot_Due

### M68_T38_one_shot_Assigned

Source row M68-T38; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Emission: M68-one-shot-cancel-settled from the same protected terminal record. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T38_one_shot_Assigned

### M68_T38_one_shot_InProgress

Source row M68-T38; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Emission: M68-one-shot-cancel-settled from the same protected terminal record. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T38_one_shot_InProgress

### M68_T38_one_shot_Waiting

Source row M68-T38; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Emission: M68-one-shot-cancel-settled from the same protected terminal record. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T38_one_shot_Waiting

### M68_T38_one_shot_Overdue

Source row M68-T38; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact protected cancellation wins original deadline/terminal order, with independent current cancellation grant and settled custody. Commit stable original-key M68 waiver/settlement acknowledgement with exact original source outcome, the exact original clock retirement fence and one M68-one-shot-cancel-settled fact/outbox reference; no successor. Emission: M68-one-shot-cancel-settled from the same protected terminal record. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T38_one_shot_Overdue

### M68_T39_one_shot_Due

Source row M68-T39; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T39_one_shot_Due

### M68_T39_one_shot_Assigned

Source row M68-T39; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T39_one_shot_Assigned

### M68_T39_one_shot_InProgress

Source row M68-T39; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T39_one_shot_InProgress

### M68_T39_one_shot_Waiting

Source row M68-T39; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original deadline instance/domain/arming cause and protected expiry fence; no earlier terminal winner. Record original miss and one M14 intervention; no settlement or rearm. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T39_one_shot_Waiting

### M68_T40_one_shot_Assigned

Source row M68-T40; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original sole start/dispatch claim and duty/principal/profile/generation, G68-4 at original action cut. Record original start with no new invocation. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T40_one_shot_Assigned

### M68_T41_one_shot_InProgress

Source row M68-T41; event M68-one-shot-input; actor Board schedule controller. Guard/effects: Exact original failed/cancelled attempt, G68-4 at original action cut and verified settled custody. Duty stays owed under same key/deadline; new attempt requires fresh ordinary admission. Emission: none. Original source authority is independent of current native handling. No fresh action can select historical permission.

Pre: Qualified_M68_T41_one_shot_InProgress

## States

| State | Description |
|---|---|
| Scheduled | Initial. Meaning and obligations defined by Transition decisions. |
| Due | Meaning and obligations defined by Transition decisions. |
| Assigned | Meaning and obligations defined by Transition decisions. |
| InProgress | Meaning and obligations defined by Transition decisions. |
| Waiting | Meaning and obligations defined by Transition decisions. |
| Submitted | Meaning and obligations defined by Transition decisions. |
| Accepted | Meaning and obligations defined by Transition decisions. |
| Closed | Terminal for this subject. Meaning and obligations defined by Transition decisions. |
| Overdue | Meaning and obligations defined by Transition decisions. |
| Waived | Terminal for this subject. Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Scheduled | Scheduled | M68_T01_E243_actor_1_0 | Qualified_M68_T01_E243_actor_1_0 | |
| Scheduled | Scheduled | M68_T01_E243_actor_2_1 | Qualified_M68_T01_E243_actor_2_1 | |
| Scheduled | Scheduled | M68_T02_E243_actor_1_2 | Qualified_M68_T02_E243_actor_1_2 | |
| Scheduled | Scheduled | M68_T02_E243_actor_2_3 | Qualified_M68_T02_E243_actor_2_3 | |
| Scheduled | Due | M68_T03_E244_actor_3_4 | Qualified_M68_T03_E244_actor_3_4 | |
| Due | Assigned | M68_T04_E274_actor_4_5 | Qualified_M68_T04_E274_actor_4_5 | |
| Due | Due | M68_T05_E274_actor_4_6 | Qualified_M68_T05_E274_actor_4_6 | |
| Assigned | InProgress | M68_T06_E246_actor_5_7 | Qualified_M68_T06_E246_actor_5_7 | |
| Assigned | InProgress | M68_T06_E271_actor_5_8 | Qualified_M68_T06_E271_actor_5_8 | |
| InProgress | Waiting | M68_T07_E493_actor_6_9 | Qualified_M68_T07_E493_actor_6_9 | |
| Waiting | InProgress | M68_T08_E493_actor_7_10 | Qualified_M68_T08_E493_actor_7_10 | |
| InProgress | InProgress | M68_T09_E493_actor_5_11 | Qualified_M68_T09_E493_actor_5_11 | |
| InProgress | Submitted | M68_T10_E247_actor_5_12 | Qualified_M68_T10_E247_actor_5_12 | |
| InProgress | Submitted | M68_T10_E272_actor_5_13 | Qualified_M68_T10_E272_actor_5_13 | |
| Assigned | Submitted | M68_T11_E247_actor_5_14 | Qualified_M68_T11_E247_actor_5_14 | |
| Assigned | Submitted | M68_T11_E272_actor_5_15 | Qualified_M68_T11_E272_actor_5_15 | |
| Assigned | Assigned | M68_T12_E247_actor_5_16 | Qualified_M68_T12_E247_actor_5_16 | |
| InProgress | InProgress | M68_T12_E247_actor_5_17 | Qualified_M68_T12_E247_actor_5_17 | |
| Assigned | Assigned | M68_T12_E272_actor_5_18 | Qualified_M68_T12_E272_actor_5_18 | |
| InProgress | InProgress | M68_T12_E272_actor_5_19 | Qualified_M68_T12_E272_actor_5_19 | |
| Assigned | Assigned | M68_T13_E247_actor_5_20 | Qualified_M68_T13_E247_actor_5_20 | |
| InProgress | InProgress | M68_T13_E247_actor_5_21 | Qualified_M68_T13_E247_actor_5_21 | |
| Assigned | Assigned | M68_T13_E272_actor_5_22 | Qualified_M68_T13_E272_actor_5_22 | |
| InProgress | InProgress | M68_T13_E272_actor_5_23 | Qualified_M68_T13_E272_actor_5_23 | |
| InProgress | Assigned | M68_T14_E247_actor_5_24 | Qualified_M68_T14_E247_actor_5_24 | |
| Submitted | Accepted | M68_T15_E275_actor_8_25 | Qualified_M68_T15_E275_actor_8_25 | |
| Submitted | InProgress | M68_T16_E492_actor_9_26 | Qualified_M68_T16_E492_actor_9_26 | |
| Submitted | Submitted | M68_T17_E275_actor_9_27 | Qualified_M68_T17_E275_actor_9_27 | |
| Accepted | Closed | M68_T18_E494_actor_4_28 | Qualified_M68_T18_E494_actor_4_28 | |
| Due | Overdue | M68_T19_E248_actor_3_29 | Qualified_M68_T19_E248_actor_3_29 | |
| Assigned | Overdue | M68_T19_E248_actor_3_30 | Qualified_M68_T19_E248_actor_3_30 | |
| InProgress | Overdue | M68_T19_E248_actor_3_31 | Qualified_M68_T19_E248_actor_3_31 | |
| Waiting | Overdue | M68_T19_E248_actor_3_32 | Qualified_M68_T19_E248_actor_3_32 | |
| Overdue | Submitted | M68_T20_E247_actor_5_33 | Qualified_M68_T20_E247_actor_5_33 | |
| Overdue | Submitted | M68_T20_E272_actor_5_34 | Qualified_M68_T20_E272_actor_5_34 | |
| Overdue | Overdue | M68_T21_E274_actor_4_35 | Qualified_M68_T21_E274_actor_4_35 | |
| Overdue | Closed | M68_T22_E495_actor_4_36 | Qualified_M68_T22_E495_actor_4_36 | |
| Scheduled | Waived | M68_T23_E276_actor_10_37 | Qualified_M68_T23_E276_actor_10_37 | |
| Due | Waived | M68_T23_E276_actor_10_38 | Qualified_M68_T23_E276_actor_10_38 | |
| Assigned | Waived | M68_T23_E276_actor_10_39 | Qualified_M68_T23_E276_actor_10_39 | |
| InProgress | Waived | M68_T23_E276_actor_10_40 | Qualified_M68_T23_E276_actor_10_40 | |
| Waiting | Waived | M68_T23_E276_actor_10_41 | Qualified_M68_T23_E276_actor_10_41 | |
| Overdue | Waived | M68_T23_E276_actor_10_42 | Qualified_M68_T23_E276_actor_10_42 | |
| Submitted | Submitted | M68_T24_E276_actor_10_43 | Qualified_M68_T24_E276_actor_10_43 | |
| Accepted | Accepted | M68_T24_E276_actor_10_44 | Qualified_M68_T24_E276_actor_10_44 | |
| Submitted | Submitted | M68_T25_E248_actor_3_45 | Qualified_M68_T25_E248_actor_3_45 | |
| Accepted | Accepted | M68_T25_E248_actor_3_46 | Qualified_M68_T25_E248_actor_3_46 | |
| Scheduled | Scheduled | M68_T26_E273_actor_11_47 | Qualified_M68_T26_E273_actor_11_47 | |
| Due | Due | M68_T26_E273_actor_11_48 | Qualified_M68_T26_E273_actor_11_48 | |
| Assigned | Assigned | M68_T26_E273_actor_11_49 | Qualified_M68_T26_E273_actor_11_49 | |
| InProgress | InProgress | M68_T26_E273_actor_11_50 | Qualified_M68_T26_E273_actor_11_50 | |
| Waiting | Waiting | M68_T26_E273_actor_11_51 | Qualified_M68_T26_E273_actor_11_51 | |
| Submitted | Submitted | M68_T26_E273_actor_11_52 | Qualified_M68_T26_E273_actor_11_52 | |
| Accepted | Accepted | M68_T26_E273_actor_11_53 | Qualified_M68_T26_E273_actor_11_53 | |
| Closed | Closed | M68_T26_E273_actor_11_54 | Qualified_M68_T26_E273_actor_11_54 | |
| Overdue | Overdue | M68_T26_E273_actor_11_55 | Qualified_M68_T26_E273_actor_11_55 | |
| Waived | Waived | M68_T26_E273_actor_11_56 | Qualified_M68_T26_E273_actor_11_56 | |
| Scheduled | Scheduled | M68_T27_M68_internal_actor_12_57 | Qualified_M68_T27_M68_internal_actor_12_57 | |
| Due | Due | M68_T27_M68_internal_actor_12_58 | Qualified_M68_T27_M68_internal_actor_12_58 | |
| Assigned | Assigned | M68_T27_M68_internal_actor_12_59 | Qualified_M68_T27_M68_internal_actor_12_59 | |
| InProgress | InProgress | M68_T27_M68_internal_actor_12_60 | Qualified_M68_T27_M68_internal_actor_12_60 | |
| Waiting | Waiting | M68_T27_M68_internal_actor_12_61 | Qualified_M68_T27_M68_internal_actor_12_61 | |
| Submitted | Submitted | M68_T27_M68_internal_actor_12_62 | Qualified_M68_T27_M68_internal_actor_12_62 | |
| Accepted | Accepted | M68_T27_M68_internal_actor_12_63 | Qualified_M68_T27_M68_internal_actor_12_63 | |
| Closed | Closed | M68_T27_M68_internal_actor_12_64 | Qualified_M68_T27_M68_internal_actor_12_64 | |
| Overdue | Overdue | M68_T27_M68_internal_actor_12_65 | Qualified_M68_T27_M68_internal_actor_12_65 | |
| Waived | Waived | M68_T27_M68_internal_actor_12_66 | Qualified_M68_T27_M68_internal_actor_12_66 | |
| Closed | Closed | M68_T28_M68_internal_actor_12_67 | Qualified_M68_T28_M68_internal_actor_12_67 | |
| Waived | Waived | M68_T28_M68_internal_actor_12_68 | Qualified_M68_T28_M68_internal_actor_12_68 | |
| Assigned | Due | M68_T29_E066_actor_4_69 | Qualified_M68_T29_E066_actor_4_69 | |
| InProgress | Due | M68_T29_E066_actor_4_70 | Qualified_M68_T29_E066_actor_4_70 | |
| Waiting | Due | M68_T29_E066_actor_4_71 | Qualified_M68_T29_E066_actor_4_71 | |
| Assigned | Due | M68_T29_E116_actor_4_72 | Qualified_M68_T29_E116_actor_4_72 | |
| InProgress | Due | M68_T29_E116_actor_4_73 | Qualified_M68_T29_E116_actor_4_73 | |
| Waiting | Due | M68_T29_E116_actor_4_74 | Qualified_M68_T29_E116_actor_4_74 | |
| Scheduled | Scheduled | M68_T30_E243_actor_2_75 | Qualified_M68_T30_E243_actor_2_75 | |
| Scheduled | Scheduled | M68_T31_E243_actor_4_76 | Qualified_M68_T31_E243_actor_4_76 | |
| Due | Due | M68_T31_E243_actor_4_77 | Qualified_M68_T31_E243_actor_4_77 | |
| Assigned | Assigned | M68_T31_E243_actor_4_78 | Qualified_M68_T31_E243_actor_4_78 | |
| InProgress | InProgress | M68_T31_E243_actor_4_79 | Qualified_M68_T31_E243_actor_4_79 | |
| Waiting | Waiting | M68_T31_E243_actor_4_80 | Qualified_M68_T31_E243_actor_4_80 | |
| Submitted | Submitted | M68_T31_E243_actor_4_81 | Qualified_M68_T31_E243_actor_4_81 | |
| Accepted | Accepted | M68_T31_E243_actor_4_82 | Qualified_M68_T31_E243_actor_4_82 | |
| Closed | Closed | M68_T31_E243_actor_4_83 | Qualified_M68_T31_E243_actor_4_83 | |
| Overdue | Overdue | M68_T31_E243_actor_4_84 | Qualified_M68_T31_E243_actor_4_84 | |
| Waived | Waived | M68_T31_E243_actor_4_85 | Qualified_M68_T31_E243_actor_4_85 | |
| Scheduled | Scheduled | M68_T32_E243_actor_4_86 | Qualified_M68_T32_E243_actor_4_86 | |
| InProgress | Assigned | M68_T33_E247_actor_5_87 | Qualified_M68_T33_E247_actor_5_87 | |
| Waiting | Assigned | M68_T33_E247_actor_5_88 | Qualified_M68_T33_E247_actor_5_88 | |
| Assigned | Due | M68_T29_M68_internal_actor_4_89 | Qualified_M68_T29_M68_internal_actor_4_89 | |
| InProgress | Due | M68_T29_M68_internal_actor_4_90 | Qualified_M68_T29_M68_internal_actor_4_90 | |
| Waiting | Due | M68_T29_M68_internal_actor_4_91 | Qualified_M68_T29_M68_internal_actor_4_91 | |
| Scheduled | Due | M68_T34_one_shot_Scheduled | Qualified_M68_T34_one_shot_Scheduled | |
| Scheduled | Scheduled | M68_T35_one_shot_Scheduled | Qualified_M68_T35_one_shot_Scheduled | |
| Due | Due | M68_T35_one_shot_Due | Qualified_M68_T35_one_shot_Due | |
| Assigned | Assigned | M68_T35_one_shot_Assigned | Qualified_M68_T35_one_shot_Assigned | |
| InProgress | InProgress | M68_T35_one_shot_InProgress | Qualified_M68_T35_one_shot_InProgress | |
| Waiting | Waiting | M68_T35_one_shot_Waiting | Qualified_M68_T35_one_shot_Waiting | |
| Submitted | Submitted | M68_T35_one_shot_Submitted | Qualified_M68_T35_one_shot_Submitted | |
| Accepted | Accepted | M68_T35_one_shot_Accepted | Qualified_M68_T35_one_shot_Accepted | |
| Closed | Closed | M68_T35_one_shot_Closed | Qualified_M68_T35_one_shot_Closed | |
| Overdue | Overdue | M68_T35_one_shot_Overdue | Qualified_M68_T35_one_shot_Overdue | |
| Waived | Waived | M68_T35_one_shot_Waived | Qualified_M68_T35_one_shot_Waived | |
| Scheduled | Scheduled | M68_T36_one_shot_Scheduled | Qualified_M68_T36_one_shot_Scheduled | |
| Due | Due | M68_T36_one_shot_Due | Qualified_M68_T36_one_shot_Due | |
| Assigned | Assigned | M68_T36_one_shot_Assigned | Qualified_M68_T36_one_shot_Assigned | |
| InProgress | InProgress | M68_T36_one_shot_InProgress | Qualified_M68_T36_one_shot_InProgress | |
| Waiting | Waiting | M68_T36_one_shot_Waiting | Qualified_M68_T36_one_shot_Waiting | |
| Submitted | Submitted | M68_T36_one_shot_Submitted | Qualified_M68_T36_one_shot_Submitted | |
| Accepted | Accepted | M68_T36_one_shot_Accepted | Qualified_M68_T36_one_shot_Accepted | |
| Closed | Closed | M68_T36_one_shot_Closed | Qualified_M68_T36_one_shot_Closed | |
| Overdue | Overdue | M68_T36_one_shot_Overdue | Qualified_M68_T36_one_shot_Overdue | |
| Waived | Waived | M68_T36_one_shot_Waived | Qualified_M68_T36_one_shot_Waived | |
| Assigned | Submitted | M68_T37_one_shot_Assigned | Qualified_M68_T37_one_shot_Assigned | |
| InProgress | Submitted | M68_T37_one_shot_InProgress | Qualified_M68_T37_one_shot_InProgress | |
| Overdue | Submitted | M68_T37_one_shot_Overdue | Qualified_M68_T37_one_shot_Overdue | |
| Due | Waived | M68_T38_one_shot_Due | Qualified_M68_T38_one_shot_Due | |
| Assigned | Waived | M68_T38_one_shot_Assigned | Qualified_M68_T38_one_shot_Assigned | |
| InProgress | Waived | M68_T38_one_shot_InProgress | Qualified_M68_T38_one_shot_InProgress | |
| Waiting | Waived | M68_T38_one_shot_Waiting | Qualified_M68_T38_one_shot_Waiting | |
| Overdue | Waived | M68_T38_one_shot_Overdue | Qualified_M68_T38_one_shot_Overdue | |
| Due | Overdue | M68_T39_one_shot_Due | Qualified_M68_T39_one_shot_Due | |
| Assigned | Overdue | M68_T39_one_shot_Assigned | Qualified_M68_T39_one_shot_Assigned | |
| InProgress | Overdue | M68_T39_one_shot_InProgress | Qualified_M68_T39_one_shot_InProgress | |
| Waiting | Overdue | M68_T39_one_shot_Waiting | Qualified_M68_T39_one_shot_Waiting | |
| Assigned | InProgress | M68_T40_one_shot_Assigned | Qualified_M68_T40_one_shot_Assigned | |
| InProgress | Assigned | M68_T41_one_shot_InProgress | Qualified_M68_T41_one_shot_InProgress | |

## Representation and assessment limits

Published spec-objects-business0.12.0 operating_contract binds every per-event/actor/source/target alternative to a unique operation. consumes/raises and emitted_events are explicit, while detailed row IDs preserve exact guarded semantics. Common revision is pinned to approved dev-team main aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Event SemanticIds follow the merged FR-1546 index at d17b591747af216e08640e344bb2626105a05607; actual per-kind declarations resolve where published. Peer issuer/consumer joins and inner owner codecs remain separately qualified. Shape validation is not runtime authority or guarded liveness.

## Open points

The approved common pin and canonical event namespaces are resolved. Exact logical declarations and qualified local decoding are in EVIDENCE-INTERFACES. D082/D083/D110 provisional rulings are adopted; D102/D105 parameter values are deliberately unset until before the code ticket and do not hold SPEC acceptance. Unsupported actual codec/authority/clock evidence holds only the dependent runtime interpretation. Source/provider conformance checks belong to later implementation qualification, not a circular SPEC wait. EVIDENCE-OPERATIONS contains the closed parsed command/port/caller/scope/ceiling registry; undeclared joins refuse.

## Did I fully develop this?

Authored 41 source decision rows, 10 states and 127 exact event/actor operating rows. Existing-contract design is complete enough for review; unresolved authority/source points above, approved shared references and independent fix verification remain shortfalls. No approval or implementation is claimed.

## Recurrence survives instance settlement

Recurrence belongs only to an immutable recurring declaration, independently of its instance outcome. A one-shot request has no recurrence or successor after any terminal result. Creation uses unique (program, duty, schedule revision, canonical period/deadline) keys. In recurring mode every Accepted→Closed, lapse and waiver commit idempotently ensures the successor; startup/cadence also ensures due successors from the same declaration so a lost acknowledgement cannot stop or duplicate recurrence. Clock-time duties derive the next fixed-offset deadline; interval duties use the declared completion anchor and exact terminal settlement time (waiver is an instance settlement), unless an already materialized newer period exists, which is reused. Lapse never manufactures another successor of that newer period. Carry keeps older unresolved instances owed while newer periods remain independently keyed. Disabling/removing a declaration requires separate owner authority; a waiver is not disable. D110 provisional lapse now supplies the missed-policy binding for wake/triage; explicitly declared triage carry or a superseding owner decision is captured by revision. Missing/mismatched binding still blocks that declaration and no successor bypasses it.

## Actor names and authority resolution

- actor_1: slot profile Service owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_2: slot profile Program owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_3: slot profile Scheduler; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_4: slot profile Board schedule controller; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_5: slot profile Duty owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_6: slot profile Duty owner through Runtime; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_7: slot profile Runtime; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_8: slot profile Authorized receiver (see section "Who accepts"); the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_9: slot profile Authorized receiver; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_10: slot profile Authorized owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_11: slot profile Assessment owner; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.
- actor_12: slot profile Authenticated original event producer; the label is descriptive. Require the exact current capability/issuer binding for this local slot from EVIDENCE-AUTHORITY and the row/event profile in EVIDENCE-ACTORS.

These are stable capability/issuer slots, not an enumeration of workflow role definitions. Resolve the actual current [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) binding at the original cut. A new independently approved role/task-kind definition and compatible grant can satisfy the existing slot without editing this machine. Workflow labels are declared profiles; native journal/provider/clock/Runtime producers retain their exact independent issuer and custody proof. For assignment context resolve the actual [Assignment](ix://agent-ix/ix-board/Assignment) and [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), compare all six definition/case pins, applicable epoch/adoption and current scope/generation. Autonomous context requires positive owning declaration and no-assignment proof; a missing assignment never selects that arm. No title, alias, caller Boolean or grant self-assertion authorizes a move. Unknown/stale/revoked/wrong-case/kind/scope evidence cannot qualify a new action. Recorded facts retain their exact original authority pins under current native handler permission; no renewed old workflow grant is required for retention/idempotent receipt/reconciliation. Original event producer applies only to the documented duplicate/late/refusal rows and grants no new effect authority.

## Canonical event and local predicate boundary

Machine event inventories and operating bindings target canonical event declarations. Every eligible_Mxx_Tnn fact additionally requires the named versioned decoder to validate the canonical logical required fields, issuer/subject/coordinates and conditional/enum arms before constructing this machine's expanded evidence view. Local E###-board-codec IDs never substitute for canonical event kinds. The exact canonical→expanded interface is [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). Unknown, unsupported or incomplete decoding prevents qualified eligibility and is recorded at its original evidence cut; no caller Boolean bypasses it.

## Declared duty binding

duty_declaration resolves the actual immutable duty/task-kind definition and revision, eligible role definition/revision, owning obligation case/revision, lifecycle/evidence/acceptance profile and scoped grant. role is only an optional display alias. For assigned work duty_assignment and duty_case_binding resolve the real M12 Assignment and AssignmentCaseBinding: compare all six role/task-kind/case coordinates, applicable Board epoch/adoption and live generation under that actual owner profile. An autonomous duty needs the owning program/service declaration and positive no-assignment proof; it does not fabricate an M12 assignment, tracker ticket, epoch or native-seat receipt. The actual receiver/Runtime/clock/waiver-owner authorities remain independently required. A new approved role/task kind with a compatible duty profile follows these same rows. The coordinator duties above are initial declarations, not an exhaustive role or task-kind list.

duty_binding_current is a qualified projection of those exact reference/owner comparisons. Positive duty-changing clauses compare it explicitly, using current authority for new actions and original captured pins for recorded-fact handling. A later role grant cannot reinterpret an old submission; revocation of the old workflow grant cannot erase its original fact or block an independently authorized native idempotent readback. Unknown/mismatched/revoked current declaration/grant blocks new duty work, not authentic retained facts.

## Owner-conditioned principal lifecycle

G68-1 pins the actual owner profile identity/revision and required principal proof protocol; its kind is a qualified local projection (runtime_session or service_instance), not a caller option or a new role/task-kind enum. The owner profile, original duty, Role and six case coordinates must agree. principal_profile_current proves that immutable match and current or original-cut phase basis. A service principal cannot downgrade a Runtime profile, nor can an agent claim no-assignment/service mode to avoid its actual session, Board epoch, native-seat or custody requirements.

The instance retains bound_principal, principal_profile_ref/revision, principal_generation, principal_lifecycle_evidence and actual service_instance or bound_session as the owner profile requires. Runtime generation is read from its actual owner; a service instance and lifecycle generation are read from the actual service owner. These JsonObject references retain owner-qualified codecs; no new generation layout or clock is invented. G68-3 validates a candidate before binding; G68-4 validates the retained identity/generation for continued action. No numeric epoch or display role substitutes for either. principal_binding_current is not folded into duty_binding_current: an ended principal may fail live binding while its unchanged duty/case declaration remains valid for G68-13 retirement.

For a genuinely autonomous service profile, a real service principal/instance/generation with current scoped owner grant and positive no-assignment proof can take T04 from Due to Assigned without a Runtime session, native seat or fabricated Board epoch. Agent profiles retain every actual Runtime/M12/seat requirement selected by their owning profile. T29 reuses the same existing unbind effect: Runtime E066/E116 proofs apply only to Runtime profiles; three existing-state service bindings consume M68-internal completion_row M68-T29 with authenticated original owner lifecycle readback. Only exact ended/replaced identity/generation and applicable custody/wait disposition can retire a binding. Native handling records the original fact under the established phase rule, never erases it after workflow revocation, and grants no new workflow effect. Service termination does not settle or release an independent M12 assignment/resource.

G68-5/T07/T08 remain Runtime-specific: runtime_wait_binding_current requires both the owner-declared compatible profile and the actual Runtime peer's registered wait identity/duty/principal/generation. A non-compatible service continues without a Runtime Waiting transition; it does not invent a wait or session. Cancellation T33 checks the same actual profile-qualified principal/generation and original attempt. Submission/acceptance, waiver, recurrence, native issuer and clock/custody ownership are unchanged.

## One-shot protocol and phase bindings

[M68-one-shot-duty](ix://agent-ix/ix-board/M68-one-shot-duty) and [M68-one-shot-input](ix://agent-ix/ix-board/M68-one-shot-input) bind T34–T41. duty_mode is derived from the immutable original request/declaration, never selected by a caller. Resolve the exact original key, source, and the admission, clock, custody and settlement references applicable to the selected command. T34 verifies the captured deadline and original request before allocating an admission. A pre-creation T35 lookup reads its protected request and admission index cut; it has no duty, clock or settlement reference to compare. T34 admission and T38 cancellation are fresh actions. Original-key reads, original owner outcome/start/end/expiry and refusal use original issuer/cut plus current native handling authority, never renew the original workflow grant. A fresh request cannot masquerade as recorded_fact. Exact repeats select T35 first; conflict/stale/unknown or ineligible commands select only inert T36. New admission enters Due directly. No one-shot consumes E243/E244, recurring replacement/lapse, successor or rearm. Its exact original captured absolute deadline expires only through T39.

T04/T21 one-shot dispatch also compares/persists the sole original-key duty dispatch claim before routing declared work under the exact current principal/task/case grant. Duplicate claims read the original; uncertainty retains custody pending original readback. Binding a role is not invocation proof. T40 reads the original start and spent claim; T41 records a settled failed/cancelled attempt. Fresh retry requires verified prior settlement and current ordinary grant/principal admission on the same request/deadline. T37 turns an exact owner terminal outcome into submission only. M67 E273 and M76 E319 are candidate source evidence: independent G68-8/T15 still governs acceptance. For the M74 profile, admission AND durable settlement acknowledgement join the original E508/request_key, exact admitted instance and original Confirmed/Withdrawn disposition. Withdrawal alone grants no waiver, and E248/E275/E276 alone proves no settlement. Every one-shot terminal commit stores one stable original-key M68 acknowledgement and source outcome, independent acceptance/cancellation/waiver authority and settled custody, without successor.

All new From/To pairs already exist in the collapsed graph; states and original graph witnesses remain unchanged. New focused formal cases check this changed guard/authority/idempotence/winner protocol only. Runtime/wait retirement still requires actual compatible owner evidence; one-shot terminal receipt cannot invent session/wait/custody release.

## T38 exact one-shot clock retirement

Successful T38 atomically stores its exact original clock retirement fence and stable [M68-one-shot-cancel-settled](ix://agent-ix/ix-board/M68-one-shot-cancel-settled) fact/outbox with the Waived settlement acknowledgement. This local post-commit fact, not the mixed M68-one-shot-input kind, is the added one_shot_deadline.cancel_on target. The actual native clock owner verifies original request/admission/instance, terminal revision, clock identity/owner/domain/arming cause/deadline and original protected winner against the committed record before qualification. The original fence prevents a later queued expiry from moving the duty or creating a miss; delivery loss recovers the same record/fact, never another clock or event identity. Exact repeats are inert and cannot rearm. Read/start/deadline/attempt/refusal or uncommitted/foreign cancel input supplies no cancellation. T18/E494 and guard-qualified T23/E276 retain their exact terminal scope, and rejected E276 does not retire. No state, actor, grant, accepted source join or From/To pair changes.

## Original M70 agreed-method scope qualification

[M68-m70-method-scope](ix://agent-ix/ix-board/M68-m70-method-scope) qualifies the governing_scope_definition derived from the actual authenticated source/purpose and duty/task definition. one_shot_scope_profile_current proves that source/definition binding before m70_method_scope_required is derived; a caller cannot select generic admission or false required to evade an actual M70 source. Unknown profile supplies no qualified alternative. When M70 is required, the typed scope clauses require presence of m70_method_scope and m70_method_scope_current, independently proved from the original plan/revision, E281/owning agreement record/revision/outbox, approved original required-method membership and subject pins.

T34 atomically compares/persists ordinary request-key uniqueness AND the sole agreed-method scope tuple (issuer-qualified original plan/revision, original agreement record/revision, method definition/revision) with one admission/duty/clock and original source-plan/current-retirement-fence compare. Alias key/requester/deadline/wrapper/subject additions cannot widen it. Exact reads and outcomes retain the same canonical reservation. Existing one_shot_admission_current and duty_binding_current additionally verify this captured original governing scope for an admitted M70 duty; they never substitute a later registry/agreement/grant. T18/T23 explicitly compare it at terminal settlement as well. The reservation survives terminal history/detail pruning: a native retired-scope marker and original admission reference can prove occupied scope, while missing detail/coverage can never prove unused scope or authorize another duty. Actual M70/E281 agreement grants no M68 action/acceptance/waiver; current fresh grants and native original-history handling remain independent. No recurrence/rearm, graph pair, E274/E276 producer or clock binding changes.
